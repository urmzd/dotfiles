use std::collections::BTreeSet;
use std::fmt;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, bail};
use inquire::{Confirm, InquireError, MultiSelect};
use serde_json::json;

use crate::catalog::{Bundle, Catalog, PackOffer, Package};
use crate::config::{self, Config, Paths, tilde};
use crate::engine::state::{State, Update};
use crate::engine::{self, Action, Engine};
use crate::migrate;
use crate::state::{self, Inventory, Managed, Plan};
use crate::{Format, Outcome, UpdateTarget, adopt, init, ui};

pub struct Ctx {
    pub format: Format,
    pub dry_run: bool,
}

/// Release binaries (dotfiles-<target> + .sha256) are attached to dotfiles releases.
const REPO: &str = "urmzd/dotfiles";

pub fn is_interrupt(err: &anyhow::Error) -> bool {
    matches!(
        err.downcast_ref::<InquireError>(),
        Some(InquireError::OperationCanceled | InquireError::OperationInterrupted)
    )
}

fn load() -> Result<(Paths, Catalog, Config)> {
    let (paths, config) = adopt::open()?;
    let packs = config.packs(&paths.home);
    let catalog = Catalog::load(&paths.source, &packs, &paths.home)?;
    for pack in &catalog.packs {
        if let Some(error) = &pack.error {
            ui::warn(&format!("{}: catalog ignored: {error}", pack.spec));
        }
    }
    Ok((paths, catalog, config))
}

pub fn require_tty(what: &str) -> Result<()> {
    if !std::io::stdin().is_terminal() {
        bail!("{what} needs a terminal");
    }
    Ok(())
}

fn confirm(question: &str, default: bool) -> Result<bool> {
    require_tty("confirmation (pass --yes to skip it)")?;
    Ok(Confirm::new(question).with_default(default).prompt()?)
}

fn home() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .context("HOME is not set")
}

/// Run a shell command with inherited stdio, reporting the outcome.
fn sh(label: &str, cmd: &str) -> Result<bool> {
    ui::step(label);
    let status = Command::new("sh")
        .args(["-c", cmd])
        .status()
        .with_context(|| format!("running `{cmd}`"))?;
    if status.success() {
        ui::ok(label);
    } else {
        ui::fail(&format!("{label} (exit {})", status.code().unwrap_or(1)));
    }
    Ok(status.success())
}

/// Shell test that succeeds quietly, e.g. a package's `check`.
fn passes(check: &str) -> bool {
    Command::new("sh")
        .args(["-c", check])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Write the managed files and run the hooks. Every step runs; failures
/// are listed at the end, and a failed run-once or on-change hook is not
/// recorded, so the next apply retries it.
pub fn apply_files(paths: &Paths, config: &Config) -> Result<()> {
    apply_engine(paths, config, &engine::Options::everything(false, true))
}

fn apply_engine(paths: &Paths, config: &Config, options: &engine::Options) -> Result<()> {
    ui::section("Applying");
    let engine = Engine::load(paths.clone(), config)?;
    let report = engine.apply(options)?;
    if let Some(dir) = &report.backup {
        ui::skip(&format!(
            "the previous version of each replaced file is in {}",
            tilde(dir, &paths.home)
        ));
    }
    if !report.failed.is_empty() {
        bail!(
            "some steps failed ({}); everything else was applied. Retry with: dotfiles apply --hooks",
            report.failed.join(", ")
        );
    }
    Ok(())
}

/// Write only these files under $HOME (paths relative to it); no hooks.
pub fn apply_targets(paths: &Paths, config: &Config, targets: &[&str]) -> Result<()> {
    let engine = Engine::load(paths.clone(), config)?;
    let report = engine.apply(&engine::Options {
        hooks: false,
        only: targets.iter().map(|t| t.to_string()).collect(),
        ..engine::Options::everything(false, true)
    })?;
    if !report.failed.is_empty() || !report.kept.is_empty() {
        bail!(
            "could not write {}; see: dotfiles diff",
            report
                .failed
                .iter()
                .chain(&report.kept)
                .map(|t| format!("~/{t}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    Ok(())
}

/// A path the user typed (`~/.zshrc`, `/home/me/.zshrc`, `.zshrc`) as a
/// target under $HOME.
fn target_of(paths: &Paths, arg: &str) -> String {
    let path = crate::config::expand_home(arg, &paths.home);
    path.strip_prefix(&paths.home)
        .unwrap_or(&path)
        .to_string_lossy()
        .into_owned()
}

// ---- Package selection --------------------------------------------------------

/// One picker row. The Display text is what the search matches against.
struct Choice<'a> {
    pkg: &'a Package,
    width: usize,
    /// Room left for the description so rows never wrap.
    room: usize,
}

impl fmt::Display for Choice<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = format!("{} ({})", self.pkg.name, self.pkg.id);
        let setup = if self.pkg.setup.is_empty() {
            ""
        } else {
            "  [setup]"
        };
        let pack = self
            .pkg
            .pack
            .as_ref()
            .map(|p| format!("  [pack: {p}]"))
            .unwrap_or_default();
        let text = format!("{}{setup}{pack}", self.pkg.description);
        let text = if text.chars().count() > self.room {
            let cut: String = text.chars().take(self.room.saturating_sub(1)).collect();
            format!("{cut}…")
        } else {
            text
        };
        write!(
            f,
            "{label:<width$}  {:<9}  {text}",
            self.pkg.category,
            width = self.width
        )
    }
}

/// Search-as-you-type multi-select over `pool`, with `checked` pre-selected.
fn pick(prompt: &str, pool: &[&Package], checked: &BTreeSet<String>) -> Result<Vec<String>> {
    require_tty("the package picker (or pass ids: dotfiles package add <id>...)")?;
    if pool.is_empty() {
        return Ok(Vec::new());
    }
    let width = pool
        .iter()
        .map(|p| p.name.len() + p.id.len() + 3)
        .max()
        .unwrap_or(0);
    // Row prefix: "> [x] " (6) + label + 2 + category (9) + 2.
    let cols = crossterm::terminal::size().map_or(100, |(c, _)| usize::from(c));
    let room = cols.saturating_sub(6 + width + 2 + 9 + 2 + 1).max(12);
    let choices: Vec<Choice> = pool
        .iter()
        .map(|&pkg| Choice { pkg, width, room })
        .collect();
    let defaults: Vec<usize> = pool
        .iter()
        .enumerate()
        .filter(|(_, p)| checked.contains(&p.id))
        .map(|(i, _)| i)
        .collect();
    let picked = MultiSelect::new(prompt, choices)
        .with_default(&defaults)
        .with_page_size(15)
        .with_formatter(&|picked| format!("{} selected", picked.len()))
        .with_help_message(
            "type to search, space to toggle, → all, ← none, enter to save, esc to cancel",
        )
        .prompt()?;
    Ok(picked.into_iter().map(|c| c.pkg.id.clone()).collect())
}

/// One bundle row: checked when every member is selected.
struct BundleChoice<'a> {
    bundle: &'a Bundle,
    width: usize,
}

impl fmt::Display for BundleChoice<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = format!("{} ({})", self.bundle.name, self.bundle.id);
        write!(
            f,
            "{label:<width$}  {}",
            self.bundle.description,
            width = self.width
        )
    }
}

/// Toggle whole bundles: a bundle turned on adds its packages, one turned
/// off removes them; untouched bundles change nothing.
fn pick_bundles(catalog: &Catalog, current: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    let mut next = current.clone();
    if catalog.bundles.is_empty() {
        return Ok(next);
    }
    let width = catalog
        .bundles
        .iter()
        .map(|b| b.name.len() + b.id.len() + 3)
        .max()
        .unwrap_or(0);
    let choices: Vec<BundleChoice> = catalog
        .bundles
        .iter()
        .map(|bundle| BundleChoice { bundle, width })
        .collect();
    let was: Vec<usize> = catalog
        .bundles
        .iter()
        .enumerate()
        .filter(|(_, b)| b.is_selected(current))
        .map(|(i, _)| i)
        .collect();
    let picked: BTreeSet<String> = MultiSelect::new("Bundles", choices)
        .with_default(&was)
        .with_formatter(&|picked| format!("{} selected", picked.len()))
        .with_help_message(
            "space to toggle, enter for the package list (refine there), esc to cancel",
        )
        .prompt()?
        .into_iter()
        .map(|c| c.bundle.id.clone())
        .collect();
    for (i, b) in catalog.bundles.iter().enumerate() {
        match (was.contains(&i), picked.contains(&b.id)) {
            (false, true) => next.extend(b.packages.iter().cloned()),
            (true, false) => b.packages.iter().for_each(|id| {
                next.remove(id);
            }),
            _ => {}
        }
    }
    Ok(next)
}

pub fn packages(ctx: &Ctx, no_apply: bool) -> Result<Outcome> {
    let (paths, catalog, mut config) = load()?;
    let current: BTreeSet<String> = config.packages().into_iter().collect();
    require_tty("the package picker (or pass ids: dotfiles package add <id>...)")?;
    let bundled = pick_bundles(&catalog, &current)?;
    // Required pack entries always install; they are not a choice.
    let pool: Vec<&Package> = catalog.packages.iter().filter(|p| !p.required).collect();
    let next: BTreeSet<String> = pick("Optional packages", &pool, &bundled)?
        .into_iter()
        .collect();
    commit(
        ctx,
        &paths,
        &catalog,
        &mut config,
        &current,
        &next,
        false,
        no_apply,
    )
}

pub fn add(ctx: &Ctx, ids: Vec<String>, no_apply: bool) -> Result<Outcome> {
    let (paths, catalog, mut config) = load()?;
    let current: BTreeSet<String> = config.packages().into_iter().collect();
    let ids = if ids.is_empty() {
        let pool: Vec<&Package> = catalog
            .packages
            .iter()
            .filter(|p| !p.required && !current.contains(&p.id))
            .collect();
        pick("Add packages", &pool, &BTreeSet::new())?
    } else {
        not_required(
            catalog.resolve(&ids)?,
            "already installs (required by its pack)",
        )
    };
    let next = current.iter().cloned().chain(ids).collect();
    commit(
        ctx,
        &paths,
        &catalog,
        &mut config,
        &current,
        &next,
        false,
        no_apply,
    )
}

pub fn remove(ctx: &Ctx, ids: Vec<String>, uninstall: bool, no_apply: bool) -> Result<Outcome> {
    let (paths, catalog, mut config) = load()?;
    let current: BTreeSet<String> = config.packages().into_iter().collect();
    let ids: BTreeSet<String> = if ids.is_empty() {
        let pool: Vec<&Package> = catalog
            .packages
            .iter()
            .filter(|p| !p.required && current.contains(&p.id))
            .collect();
        pick("Remove packages", &pool, &BTreeSet::new())?
            .into_iter()
            .collect()
    } else {
        not_required(
            catalog.resolve(&ids)?,
            "is required by its pack; change the pack or remove the pack",
        )
        .into_iter()
        .collect()
    };
    let next = current.difference(&ids).cloned().collect();
    commit(
        ctx,
        &paths,
        &catalog,
        &mut config,
        &current,
        &next,
        uninstall,
        no_apply,
    )
}

/// Ids of `pkgs`, skipping (with a note) packs' required entries.
fn not_required(pkgs: Vec<&Package>, why: &str) -> Vec<String> {
    pkgs.into_iter()
        .filter(|p| {
            if p.required {
                ui::skip(&format!("{} {why}", p.name));
            }
            !p.required
        })
        .map(|p| p.id.clone())
        .collect()
}

/// Save a new selection, apply it, and offer setup for what was added.
#[allow(clippy::too_many_arguments)]
fn commit(
    ctx: &Ctx,
    paths: &Paths,
    catalog: &Catalog,
    config: &mut Config,
    current: &BTreeSet<String>,
    next: &BTreeSet<String>,
    uninstall: bool,
    no_apply: bool,
) -> Result<Outcome> {
    let added: Vec<&Package> = next
        .difference(current)
        .filter_map(|id| catalog.get(id))
        .collect();
    let removed: Vec<&Package> = current
        .difference(next)
        .filter_map(|id| catalog.get(id))
        .collect();
    if added.is_empty() && removed.is_empty() {
        ui::skip("selection unchanged");
        return Ok(Outcome::NoChange);
    }

    ui::section("Packages");
    for p in &added {
        let installs = p.installs();
        let what = if installs.is_empty() {
            "setup only".to_string()
        } else {
            installs.join(", ")
        };
        ui::ok(&format!("+ {} ({what})", p.name));
    }
    for p in &removed {
        ui::ok(&format!("- {}", p.name));
    }
    if ctx.dry_run {
        ui::skip("dry run; nothing saved");
        return Ok(Outcome::Done);
    }

    config.set_packages(&next.iter().cloned().collect::<Vec<_>>())?;
    config.save()?;
    ui::ok(&format!("saved to {}", paths.config.display()));

    // brew bundle never uninstalls, so deselecting alone leaves software behind.
    let leftovers: Vec<String> = removed.iter().flat_map(|p| p.brew_names()).collect();
    if !leftovers.is_empty() {
        if uninstall {
            sh(
                "brew uninstall",
                &format!("brew uninstall {}", leftovers.join(" ")),
            )?;
        } else {
            ui::hint(&format!(
                "still installed; to remove: brew uninstall {}",
                leftovers.join(" ")
            ));
        }
    }

    if no_apply {
        ui::hint("apply later: dotfiles apply");
    } else {
        let files = apply_files(paths, config);
        converge(paths, catalog, config, false).and(files)?;
    }

    let needs_setup: Vec<&Package> = added.into_iter().filter(|p| !p.setup.is_empty()).collect();
    if !needs_setup.is_empty() {
        let ids: Vec<String> = needs_setup.iter().map(|p| p.id.clone()).collect();
        if !no_apply
            && std::io::stdin().is_terminal()
            && confirm(&format!("Run setup now for {}?", ids.join(", ")), true)?
        {
            return run_setup(ctx, &needs_setup, false);
        }
        ui::hint(&format!(
            "finish setup: dotfiles package setup {}",
            ids.join(" ")
        ));
    }
    Ok(Outcome::Done)
}

pub fn list(ctx: &Ctx, selected_only: bool) -> Result<Outcome> {
    let (_, catalog, config) = load()?;
    let selected = catalog.effective(&config.packages());
    let rows: Vec<&Package> = catalog
        .packages
        .iter()
        .filter(|p| !selected_only || selected.contains(&p.id))
        .collect();

    if ctx.format == Format::Json {
        let data: Vec<_> = rows
            .iter()
            .map(|p| {
                json!({
                    "id": p.id, "name": p.name, "category": p.category,
                    "description": p.description, "selected": selected.contains(&p.id),
                    "installs": p.installs(), "setup": p.setup,
                    "pack": p.pack, "required": p.required,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&data)?);
        return Ok(Outcome::Done);
    }

    let id_width = rows
        .iter()
        .map(|p| p.id.len())
        .chain(catalog.bundles.iter().map(|b| b.id.len()))
        .max()
        .unwrap_or(0);
    let bundles: Vec<&Bundle> = catalog
        .bundles
        .iter()
        .filter(|b| !selected_only || b.packages.iter().any(|id| selected.contains(id)))
        .collect();
    if !bundles.is_empty() {
        ui::section("bundles");
        for b in bundles {
            let have = b
                .packages
                .iter()
                .filter(|id| selected.contains(*id))
                .count();
            let line = format!(
                "{:<id_width$}  {} ({have}/{})  {}",
                b.id,
                b.name,
                b.packages.len(),
                ui::dim(&b.packages.join(", "))
            );
            if have == b.packages.len() {
                ui::ok(&line)
            } else {
                ui::skip(&line)
            }
        }
    }
    let name_width = rows
        .iter()
        .map(|p| p.name.chars().count() + tag(p).chars().count())
        .max()
        .unwrap_or(0);
    let mut category = "";
    for p in rows {
        if p.category != category {
            category = &p.category;
            ui::section(category);
        }
        let label = format!("{}{}", p.name, tag(p));
        let line = format!(
            "{:<id_width$}  {:<name_width$}  {}",
            p.id,
            label,
            ui::dim(&p.description)
        );
        if selected.contains(&p.id) {
            ui::ok(&line)
        } else {
            ui::skip(&line)
        }
    }
    ui::hint("change: dotfiles package");
    Ok(Outcome::Done)
}

fn tag(p: &Package) -> String {
    match (&p.pack, p.required) {
        (Some(pack), true) => format!(" (pack {pack}, required)"),
        (Some(pack), false) => format!(" (pack {pack})"),
        _ => String::new(),
    }
}

// ---- Packs ----------------------------------------------------------------------

/// What `dotfiles pack list` prints.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PackFilter {
    /// The full listing.
    All,
    /// Git URLs of listed packs with no clone yet.
    Missing,
    /// The same, for the packs that take effect only.
    MissingTrusted,
    /// Specs of listed packs that are ignored as untrusted.
    Untrusted,
}

pub fn pack_list(ctx: &Ctx, filter: PackFilter) -> Result<Outcome> {
    let (paths, catalog, config) = load()?;
    let packs = config.all_packs(&paths.home);
    let owners = config.trusted_owners(&paths.home);
    // For scripts (install.sh): one line per pack, nothing else.
    match filter {
        PackFilter::All => {}
        PackFilter::Untrusted => {
            let ignored: Vec<&str> = packs
                .iter()
                .filter(|p| !config.trusts(&p.spec, &owners))
                .map(|p| p.spec.as_str())
                .collect();
            for spec in &ignored {
                println!("{spec}");
            }
            return Ok(if ignored.is_empty() {
                Outcome::NoChange
            } else {
                Outcome::Done
            });
        }
        PackFilter::Missing | PackFilter::MissingTrusted => {
            let urls: Vec<&str> = packs
                .iter()
                .filter(|p| filter == PackFilter::Missing || config.trusts(&p.spec, &owners))
                .filter(|p| {
                    p.repo_dir
                        .as_ref()
                        .is_some_and(|d| !d.join(".git").is_dir())
                })
                .filter_map(|p| p.url.as_deref())
                .collect();
            for url in &urls {
                println!("{url}");
            }
            return Ok(if urls.is_empty() {
                Outcome::NoChange
            } else {
                Outcome::Done
            });
        }
    }
    let status = |spec: &str| catalog.packs.iter().find(|c| c.spec == spec);
    if ctx.format == Format::Json {
        let data: Vec<_> = packs
            .iter()
            .map(|p| {
                let c = status(&p.spec);
                let skipped: Vec<_> = c
                    .map(|c| {
                        c.skipped
                            .iter()
                            .map(|(id, owner)| json!({"id": id, "taken_by": owner}))
                            .collect()
                    })
                    .unwrap_or_default();
                json!({
                    "spec": p.spec, "dir": p.dir, "url": p.url, "present": p.dir.is_dir(),
                    "trusted": config.trusts(&p.spec, &owners),
                    "adds": c.map(|c| c.added.clone()).unwrap_or_default(),
                    "offers": c.map(|c| c.offered.clone()).unwrap_or_default(),
                    "skipped": skipped,
                    "error": c.and_then(|c| c.error.clone()),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&data)?);
        return Ok(Outcome::Done);
    }
    ui::section("Packs (stacked in this order; later ones win)");
    if packs.is_empty() {
        ui::skip("none; add one: dotfiles pack add <git url | url//folder | ~/folder>");
        return Ok(Outcome::NoChange);
    }
    for (i, p) in packs.iter().enumerate() {
        let head = format!("{}. {}", i + 1, p.spec);
        if !config.trusts(&p.spec, &owners) {
            warn_untrusted(&p.spec, &owners);
            continue;
        }
        if !p.dir.is_dir() {
            ui::warn(&format!("{head}  not fetched yet"));
            ui::hint(if p.url.is_some() {
                "dotfiles apply clones it (repo access: dotfiles identity)"
            } else {
                "create the folder, or: dotfiles pack remove <spec>"
            });
            continue;
        }
        let Some(c) = status(&p.spec) else {
            ui::ok(&format!("{head}  {}", ui::dim("no catalog")));
            continue;
        };
        if let Some(error) = &c.error {
            ui::warn(&format!("{head}  catalog ignored"));
            ui::hint(&format!("{error}; fix {}", c.path.display()));
            continue;
        }
        let adds: Vec<String> = c
            .added
            .iter()
            .map(|id| match catalog.get(id) {
                Some(pkg) if pkg.required => format!("{id} (required)"),
                _ => id.clone(),
            })
            .collect();
        let detail = if adds.is_empty() {
            "adds no packages".to_string()
        } else {
            format!("adds {}", adds.join(", "))
        };
        ui::ok(&format!("{head}  {}", ui::dim(&detail)));
        if !c.offered.is_empty() {
            ui::hint(&format!("offers packs: {}", c.offered.join(", ")));
        }
        if !c.skipped.is_empty() {
            ui::hint(&format!("skipped: {}", crate::doctor::taken(&c.skipped)));
        }
    }
    offer_packs(ctx, false, false)?;
    Ok(Outcome::Done)
}

pub fn pack_add(ctx: &Ctx, specs: Vec<String>, allow_dangerous: bool) -> Result<Outcome> {
    if specs.is_empty() {
        return pick_offers(ctx, allow_dangerous);
    }
    add_packs(ctx, specs, &[], allow_dangerous)
}

// ---- Pack trust -------------------------------------------------------------------
//
// A pack runs code on the machine: its env.zsh in every shell, its Brewfile,
// and its catalog installers. Only packs from the signed-in GitHub account,
// its orgs, or a local folder take effect. Any other pack needs an explicit
// --allow-dangerous, which records its spec in `allowed_packs`.

/// Write the signed-in gh account and its orgs to `OWNERS_FILE`. Keeps the
/// old file when gh is missing, signed out, or offline.
fn refresh_owners(home: &std::path::Path) {
    let run = |args: &[&str]| {
        Command::new("gh")
            .args(args)
            .stderr(std::process::Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let Some(user) = run(&["api", "user", "--jq", ".login"]) else {
        return;
    };
    let orgs = run(&["api", "user/orgs", "--paginate", "--jq", ".[].login"]).unwrap_or_default();
    let path = home.join(config::OWNERS_FILE);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, format!("{}\n{}", user.trim(), orgs));
}

/// Add `specs` to `allowed_packs`. A config from before the key trusted every
/// pack it listed, so the first write seeds it with the current list.
fn allow_packs(home: &std::path::Path, config: &mut Config, specs: &[String]) -> Result<()> {
    let mut allowed = if config.has_data("allowed_packs") {
        config.data_list("allowed_packs")
    } else {
        config.pack_specs(home)
    };
    for s in specs {
        if !allowed.contains(s) {
            allowed.push(s.clone());
        }
    }
    config.set_data_list("allowed_packs", &allowed)
}

fn warn_untrusted(spec: &str, owners: &[String]) {
    let from = config::github_owner(spec).map_or_else(
        || "a host whose owner cannot be checked".to_string(),
        |o| format!("GitHub account `{o}`"),
    );
    ui::warn(&format!(
        "{spec}: from {from}, not you or your orgs ({}); ignored",
        if owners.is_empty() {
            "unknown: sign in with dotfiles identity".into()
        } else {
            owners.join(", ")
        }
    ));
    ui::hint(&format!(
        "it would run code on this machine; review it, then: dotfiles pack add --allow-dangerous {spec}"
    ));
}

/// Append `specs` to the pack list (skipping ones already there), clear
/// `undecline` from `declined_packs`, fetch and apply, then ask about any
/// packs the new ones offer. Untrusted specs are refused unless
/// `allow_dangerous`; with it they are recorded in `allowed_packs`, including
/// ones already in the list (that is how an ignored pack is turned on).
fn add_packs(
    ctx: &Ctx,
    specs: Vec<String>,
    undecline: &[String],
    allow_dangerous: bool,
) -> Result<Outcome> {
    let (paths, _, mut config) = load()?;
    refresh_owners(&paths.home);
    let owners = config.trusted_owners(&paths.home);
    let mut list = config.pack_specs(&paths.home);
    let have: Vec<config::Pack> = config.all_packs(&paths.home);
    let (mut new, mut allow, mut refused) = (Vec::new(), Vec::new(), 0);
    for s in specs.into_iter().map(|s| s.trim().to_string()) {
        if s.is_empty() || new.contains(&s) {
            continue;
        }
        let dir = config::Pack::parse(&s, &paths.home).dir;
        let listed = have.iter().find(|p| p.dir == dir).map(|p| p.spec.clone());
        let spec = listed.clone().unwrap_or_else(|| s.clone());
        if !config.trusts(&spec, &owners) {
            if !allow_dangerous {
                if refused == 0 {
                    ui::section("Packs");
                }
                warn_untrusted(&spec, &owners);
                refused += 1;
                continue;
            }
            allow.push(spec.clone());
        }
        if listed.is_none() {
            new.push(s);
        }
    }
    if new.is_empty() && allow.is_empty() {
        if refused == 0 {
            ui::skip("already in the pack list");
        }
        return Ok(Outcome::NoChange);
    }
    ui::section("Packs");
    for s in &new {
        ui::change('+', s);
    }
    for s in &allow {
        ui::warn(&format!(
            "{s}: allowed with --allow-dangerous; it runs code on this machine"
        ));
    }
    if ctx.dry_run {
        ui::skip("dry run; nothing saved");
        return Ok(Outcome::Done);
    }
    if !undecline.is_empty() {
        let declined: Vec<String> = config
            .data_list("declined_packs")
            .into_iter()
            .filter(|id| !undecline.contains(id))
            .collect();
        config.set_data_list("declined_packs", &declined)?;
    }
    if !allow.is_empty() {
        allow_packs(&paths.home, &mut config, &allow)?;
    }
    list.extend(new);
    save_packs(&paths, &mut config, &list)?;
    offer_packs(ctx, true, allow_dangerous)?;
    Ok(Outcome::Done)
}

/// `dotfiles pack add` with no specs: pick from every offered pack not yet
/// added, declined ones included.
fn pick_offers(ctx: &Ctx, allow_dangerous: bool) -> Result<Outcome> {
    let (paths, catalog, config) = load()?;
    let packs = config.all_packs(&paths.home);
    let offers = catalog.pending_offers(&packs, &[], &paths.home);
    if offers.is_empty() {
        ui::skip("no pack offers left");
        ui::hint(
            "find community packs: dotfiles pack search; or add by spec: dotfiles pack add <spec>",
        );
        return Ok(Outcome::NoChange);
    }
    require_tty("the pack picker (or pass specs: dotfiles pack add <spec>...)")?;
    let choices: Vec<OfferChoice> = offers.iter().map(|&o| OfferChoice(o)).collect();
    let picked = MultiSelect::new("Add packs", choices)
        .with_formatter(&|picked| format!("{} selected", picked.len()))
        .with_help_message("space to toggle, enter to add, esc to cancel")
        .prompt()?;
    if picked.is_empty() {
        ui::skip("nothing picked");
        return Ok(Outcome::NoChange);
    }
    let ids: Vec<String> = picked.iter().map(|c| c.0.id.clone()).collect();
    let specs = picked.iter().map(|c| c.0.spec.clone()).collect();
    add_packs(ctx, specs, &ids, allow_dangerous)
}

/// GitHub topic that marks a repo as a community pack.
pub const PACK_TOPIC: &str = "dotfiles-pack";

#[derive(serde::Deserialize, serde::Serialize)]
struct RepoHit {
    full_name: String,
    description: Option<String>,
    stargazers_count: u64,
    html_url: String,
}

/// One community pack in the search picker: owner/repo, stars, description.
struct HitChoice<'a>(&'a RepoHit);

impl fmt::Display for HitChoice<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let desc = self.0.description.as_deref().unwrap_or("");
        write!(
            f,
            "{}  {}  {}",
            self.0.full_name,
            ui::dim(&format!("★{}", self.0.stargazers_count)),
            ui::dim(desc)
        )
    }
}

/// `dotfiles pack search [words]`: GitHub repos with the `dotfiles-pack`
/// topic, most stars first, marked when added or untrusted. With a terminal,
/// pick trusted ones to add (untrusted ones too with --allow-dangerous).
pub fn pack_search(ctx: &Ctx, words: Vec<String>, allow_dangerous: bool) -> Result<Outcome> {
    let q = format!("topic:{PACK_TOPIC} {}", words.join(" "));
    let out = Command::new("gh")
        .args(["api", "-X", "GET", "search/repositories"])
        .args([
            "-f",
            &format!("q={}", q.trim()),
            "-f",
            "sort=stars",
            "-f",
            "per_page=30",
        ])
        .args(["--jq", ".items"])
        .output()
        .context("running gh (install it, then sign in: dotfiles identity)")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!(
            "GitHub search failed: {}; sign gh in: dotfiles identity",
            err.lines().next().unwrap_or("no output").trim()
        );
    }
    let hits: Vec<RepoHit> = serde_json::from_slice(&out.stdout).context("reading gh output")?;
    let (paths, _, config) = load()?;
    refresh_owners(&paths.home);
    let owners = config.trusted_owners(&paths.home);
    let have: Vec<PathBuf> = config
        .all_packs(&paths.home)
        .into_iter()
        .map(|p| p.dir)
        .collect();
    let added = |h: &RepoHit| have.contains(&config::Pack::parse(&h.full_name, &paths.home).dir);
    let trusted = |h: &RepoHit| config.trusts(&h.full_name, &owners);
    if ctx.format == Format::Json {
        let data: Vec<_> = hits
            .iter()
            .map(|h| {
                json!({
                    "spec": h.full_name, "url": h.html_url, "description": h.description,
                    "stars": h.stargazers_count, "added": added(h), "trusted": trusted(h),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&data)?);
        return Ok(Outcome::Done);
    }
    ui::section(&format!("Community packs (GitHub topic {PACK_TOPIC})"));
    if hits.is_empty() {
        ui::skip("none found");
        ui::hint(&format!(
            "publish one: add the `{PACK_TOPIC}` topic to a pack repo"
        ));
        return Ok(Outcome::NoChange);
    }
    let addable = |h: &RepoHit| !added(h) && (allow_dangerous || trusted(h));
    let fresh: Vec<&RepoHit> = hits.iter().filter(|h| addable(h)).collect();
    if ctx.dry_run || !std::io::stdin().is_terminal() || fresh.is_empty() {
        for h in &hits {
            let line = HitChoice(h).to_string();
            if added(h) {
                ui::ok(&format!("{line}  {}", ui::dim("(added)")));
            } else if trusted(h) {
                ui::skip(&line);
            } else {
                ui::skip(&format!("{line}  {}", ui::dim("(not you or your orgs)")));
            }
        }
        ui::hint(
            "add one: dotfiles pack add <owner/repo> (add --allow-dangerous for packs not from you or your orgs)",
        );
        return Ok(Outcome::Done);
    }
    let hidden = hits.iter().filter(|h| !added(h) && !addable(h)).count();
    if hidden > 0 {
        ui::skip(&format!(
            "{hidden} packs not from you or your orgs are hidden; show them with --allow-dangerous"
        ));
    }
    let choices: Vec<HitChoice> = fresh.iter().map(|&h| HitChoice(h)).collect();
    let picked = MultiSelect::new("Add community packs", choices)
        .with_page_size(15)
        .with_formatter(&|picked| format!("{} selected", picked.len()))
        .with_help_message("type to search, space to toggle, enter to add, esc to cancel")
        .prompt()?;
    if picked.is_empty() {
        ui::skip("nothing picked");
        return Ok(Outcome::NoChange);
    }
    ui::warn("packs run their env.zsh in every shell and install their Brewfile and catalog");
    for c in &picked {
        ui::hint(&format!("review first: {}", c.0.html_url));
    }
    if !confirm("Add these packs?", false)? {
        ui::skip("cancelled; nothing added");
        return Ok(Outcome::NoChange);
    }
    add_packs(
        ctx,
        picked.iter().map(|c| c.0.full_name.clone()).collect(),
        &[],
        allow_dangerous,
    )
}

/// One offered pack in the picker: name, description, who offers it.
struct OfferChoice<'a>(&'a PackOffer);

impl fmt::Display for OfferChoice<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}  {}", self.0.name, ui::dim(&self.0.description))?;
        write!(f, "  {}", ui::dim(&format!("from {}", offered_by(self.0))))
    }
}

fn offered_by(o: &PackOffer) -> String {
    o.from.clone().unwrap_or_else(|| "dotfiles".into())
}

/// Ask once about each offered pack this machine has neither added nor
/// declined. Yes adds, fetches, and applies it; no goes to `declined_packs`.
/// Packs added here can offer more, so it asks again (a few rounds at most).
/// Without a terminal, or with `ask` false, it prints how to add each one.
/// An offer of an untrusted pack is only listed unless `allow_dangerous`.
pub fn offer_packs(ctx: &Ctx, ask: bool, allow_dangerous: bool) -> Result<()> {
    if ctx.format == Format::Json {
        return Ok(());
    }
    for _ in 0..5 {
        let (paths, catalog, mut config) = load()?;
        let owners = config.trusted_owners(&paths.home);
        let packs = config.all_packs(&paths.home);
        let mut declined = config.data_list("declined_packs");
        let offers = catalog.pending_offers(&packs, &declined, &paths.home);
        if offers.is_empty() {
            return Ok(());
        }
        ui::section("Pack offers");
        let interactive = ask && !ctx.dry_run && std::io::stdin().is_terminal();
        let (askable, listed): (Vec<&PackOffer>, Vec<&PackOffer>) = offers
            .into_iter()
            .partition(|o| interactive && (allow_dangerous || config.trusts(&o.spec, &owners)));
        for o in &listed {
            let trusted = config.trusts(&o.spec, &owners);
            ui::skip(&format!(
                "{} offers {}: {}{}",
                offered_by(o),
                o.name,
                o.description,
                if trusted {
                    ""
                } else {
                    " (not you or your orgs)"
                }
            ));
            ui::hint(&format!(
                "add it: dotfiles pack add {}{}",
                if trusted { "" } else { "--allow-dangerous " },
                o.spec
            ));
        }
        if askable.is_empty() {
            return Ok(());
        }
        let mut list = config.pack_specs(&paths.home);
        let mut allow = Vec::new();
        let before = list.len();
        for o in askable {
            let trusted = config.trusts(&o.spec, &owners);
            let question = format!(
                "Add pack {} ({}){}?",
                o.name,
                o.description,
                if trusted {
                    ""
                } else {
                    ", not from you or your orgs"
                }
            );
            let yes = Confirm::new(&question)
                .with_default(false)
                .with_help_message(&format!("offered by {}: {}", offered_by(o), o.spec))
                .prompt()?;
            if yes {
                ui::change('+', &o.spec);
                list.push(o.spec.clone());
                if !trusted {
                    allow.push(o.spec.clone());
                }
            } else {
                declined.push(o.id.clone());
            }
        }
        config.set_data_list("declined_packs", &declined)?;
        if !allow.is_empty() {
            allow_packs(&paths.home, &mut config, &allow)?;
        }
        if list.len() == before {
            config.save()?;
            ui::hint("declined packs stay listed in: dotfiles pack add");
            return Ok(());
        }
        save_packs(&paths, &mut config, &list)?;
    }
    Ok(())
}

pub fn pack_remove(ctx: &Ctx, specs: Vec<String>) -> Result<Outcome> {
    let (paths, _, mut config) = load()?;
    let list = config.pack_specs(&paths.home);
    let unknown: Vec<&String> = specs.iter().filter(|s| !list.contains(s)).collect();
    if !unknown.is_empty() {
        bail!(
            "not in the pack list: {}; see: dotfiles pack list",
            unknown
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    ui::section("Packs");
    for s in &specs {
        ui::change('-', s);
    }
    if ctx.dry_run {
        ui::skip("dry run; nothing saved");
        return Ok(Outcome::Done);
    }
    let next: Vec<String> = list.into_iter().filter(|s| !specs.contains(s)).collect();
    save_packs(&paths, &mut config, &next)?;
    ui::hint("its clone stays under ~/.config/packs; delete it by hand if unused");
    Ok(Outcome::Done)
}

/// Save the list and apply twice: the first apply fetches new packs, the
/// second renders what they contain (AGENTS.md, Brewfile, catalog).
fn save_packs(paths: &Paths, config: &mut Config, list: &[String]) -> Result<()> {
    config.set_packs(list)?;
    config.save()?;
    ui::ok(&format!("saved to {}", paths.config.display()));
    let first = apply_files(paths, config);
    let (paths, catalog, config) = load()?;
    let second = apply_files(&paths, &config);
    let packages = converge(&paths, &catalog, &config, false);
    first.and(second).and(packages)
}

// ---- Setup ----------------------------------------------------------------------

pub fn setup(ctx: &Ctx, ids: Vec<String>, force: bool) -> Result<Outcome> {
    let (_, catalog, config) = load()?;
    let targets: Vec<&Package> = if ids.is_empty() {
        let selected = catalog.effective(&config.packages());
        catalog
            .packages
            .iter()
            .filter(|p| selected.contains(&p.id) && !p.setup.is_empty())
            .collect()
    } else {
        catalog.resolve(&ids)?
    };
    run_setup(ctx, &targets, force)
}

fn run_setup(ctx: &Ctx, targets: &[&Package], force: bool) -> Result<Outcome> {
    ui::section("Setup");
    let mut ran = false;
    let mut failed = Vec::new();
    for p in targets {
        if p.setup.is_empty() {
            ui::skip(&format!("{}: no setup needed", p.name));
            continue;
        }
        if !force && p.check.as_deref().is_some_and(passes) {
            ui::skip(&format!("{}: already set up", p.name));
            continue;
        }
        ran = true;
        for cmd in &p.setup {
            if ctx.dry_run {
                ui::skip(&format!("{}: would run `{cmd}`", p.name));
                continue;
            }
            require_tty("setup (it may open a browser or ask questions)")?;
            if !sh(&format!("{}: {cmd}", p.name), cmd)? {
                failed.push(p.id.clone());
                break;
            }
        }
    }
    if !failed.is_empty() {
        bail!(
            "setup failed for {}; rerun: dotfiles package setup {}",
            failed.join(", "),
            failed.join(" ")
        );
    }
    Ok(if ran {
        Outcome::Done
    } else {
        Outcome::NoChange
    })
}

// ---- Plan, apply, diff ------------------------------------------------------------

/// Desired vs observed, computed fresh: pending migrations (applied in
/// memory), managed files that differ, and the package plan.
struct Pending {
    migrations: Vec<String>,
    files: engine::Pending,
    plan: Plan,
}

impl Pending {
    fn compute(paths: &Paths, catalog: &Catalog, config: &mut Config) -> Result<Self> {
        let migrations = migrate::run(config, catalog)?;
        let files = Engine::load(paths.clone(), config)?.pending(&[]);
        let exclude = state::excludes(config.data_str("pkg_exclude"));
        let plan = state::plan(
            catalog,
            &config.packages(),
            &Inventory::read(),
            &exclude,
            &Managed::load(&paths.home),
        );
        Ok(Self {
            migrations,
            files,
            plan,
        })
    }

    fn has_work(&self, prune: bool) -> bool {
        !self.migrations.is_empty() || !self.files.is_empty() || self.plan.has_work(prune)
    }

    fn show(&self, catalog: &Catalog, prune: bool) {
        let name = |id: &String| catalog.get(id).map_or(id.clone(), |p| p.name.clone());
        if !self.migrations.is_empty() {
            ui::section("Config migrations");
            for m in &self.migrations {
                ui::change('+', m);
            }
        }
        let files = &self.files;
        if !files.changes.is_empty() {
            ui::section(&format!(
                "Files ({} to update)",
                ui::count(files.changes.len(), "file")
            ));
            // A fresh machine changes every file; the full list is `dotfiles diff`.
            const SHOWN: usize = 10;
            for change in files.changes.iter().take(SHOWN) {
                let sign = match change.action {
                    Action::Create => '+',
                    Action::Remove => '-',
                    Action::Update | Action::Mode => '~',
                };
                let note = match (change.edited, change.action) {
                    (true, _) => " (edited on this machine; kept unless --force)",
                    (_, Action::Mode) => " (permissions)",
                    _ => "",
                };
                ui::change(sign, &format!("~/{}{note}", change.target));
            }
            if files.changes.len() > SHOWN {
                ui::skip(&format!(
                    "and {} more (dotfiles diff)",
                    files.changes.len() - SHOWN
                ));
            }
        }
        if !files.hooks.is_empty() {
            ui::section(&format!("Hooks ({} to run)", files.hooks.len()));
            for hook in &files.hooks {
                ui::change('~', hook);
            }
        }
        if !files.problems.is_empty() {
            ui::section("Could not render");
            for (target, error) in &files.problems {
                ui::fail(&format!("{target}: {error}"));
            }
        }
        let plan = &self.plan;
        if !(plan.install.is_empty() && plan.remove.is_empty() && plan.setup.is_empty()) {
            ui::section("Packages");
        }
        for id in &plan.install {
            ui::change(
                '+',
                &format!("{} ({id}): selected, not installed", name(id)),
            );
        }
        for id in &plan.remove {
            if prune {
                ui::change(
                    '-',
                    &format!("{} ({id}): deselected, will be uninstalled", name(id)),
                );
            } else {
                ui::change(
                    '-',
                    &format!(
                        "{} ({id}): deselected, still installed (remove with --prune)",
                        name(id)
                    ),
                );
            }
        }
        for id in &plan.setup {
            ui::change(
                '~',
                &format!(
                    "{} ({id}): sign-in pending (dotfiles package setup {id})",
                    name(id)
                ),
            );
        }
        if !plan.unmanaged.is_empty() {
            ui::section("Not managed (installed by hand, left alone)");
            ui::skip(&format!(
                "{} (adopt: dotfiles package add <id>)",
                plan.unmanaged.join(", ")
            ));
        }
    }

    fn json(&self) -> serde_json::Value {
        let files: Vec<String> = self
            .files
            .changes
            .iter()
            .map(|c| format!("~/{}", c.target))
            .collect();
        json!({
            "migrations": self.migrations,
            "files": files,
            "changes": self.files.changes,
            "hooks": self.files.hooks,
            "problems": self.files.problems,
            "packages": self.plan,
        })
    }
}

pub fn plan(ctx: &Ctx, prune: bool) -> Result<Outcome> {
    let (paths, catalog, mut config) = load()?;
    let pending = Pending::compute(&paths, &catalog, &mut config)?;
    if ctx.format == Format::Json {
        println!("{}", serde_json::to_string_pretty(&pending.json())?);
    } else if pending.has_work(prune) {
        pending.show(&catalog, prune);
        ui::hint("apply: dotfiles apply");
    } else {
        // Verdict first, then the informational extras.
        ui::section("Plan");
        ui::ok("up to date: files applied, every selected package installed");
        pending.show(&catalog, prune);
    }
    Ok(if pending.has_work(prune) {
        Outcome::Done
    } else {
        Outcome::NoChange
    })
}

/// When `dotfiles apply` runs the hooks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hooks {
    /// With the files, when something is pending (the default).
    WhenPending,
    /// Even when nothing else is pending (`--hooks`).
    Always,
    /// Not at all: files only (`--no-hooks`).
    Never,
}

pub struct Apply {
    /// Skip the confirmation.
    pub yes: bool,
    /// Also uninstall deselected packages.
    pub prune: bool,
    /// Take in listed packs that are not trusted.
    pub allow_dangerous: bool,
    /// Replace files edited on this machine.
    pub force: bool,
    pub hooks: Hooks,
}

impl Apply {
    /// What the other commands apply with: no questions, hooks included.
    fn unattended() -> Self {
        Self {
            yes: true,
            prune: false,
            allow_dangerous: false,
            force: false,
            hooks: Hooks::Always,
        }
    }
}

/// Make the machine match the desired state: config migrations, managed
/// files and hooks, then any selected package still missing. `force`
/// replaces files edited on this machine; `hooks` runs the every-apply hooks
/// even when nothing else is pending.
pub fn apply(ctx: &Ctx, opts: Apply) -> Result<Outcome> {
    let Apply {
        yes,
        prune,
        allow_dangerous,
        force,
        hooks,
    } = opts;
    allow_listed_packs(ctx, allow_dangerous)?;
    // DOTFILES_NO_HOOKS=1 keeps every apply to files only, whoever starts
    // it: for sandboxes and for trying a checkout without side effects.
    let hooks = if std::env::var_os("DOTFILES_NO_HOOKS").is_some_and(|v| !v.is_empty()) {
        Hooks::Never
    } else {
        hooks
    };
    let always = hooks == Hooks::Always;
    let (paths, catalog, mut config) = load()?;
    let pending = Pending::compute(&paths, &catalog, &mut config)?;
    if !pending.has_work(prune) && !always {
        ui::section("Apply");
        ui::ok("already up to date");
        pending.show(&catalog, prune);
        // Still record ownership, so a later deselect can be pruned.
        if !ctx.dry_run {
            let mut managed = Managed::load(&paths.home);
            let exclude = state::excludes(config.data_str("pkg_exclude"));
            managed.refresh(&catalog, &config.packages(), &Inventory::read(), &exclude);
            managed.save()?;
        }
        offer_packs(ctx, !yes, allow_dangerous)?;
        return Ok(Outcome::NoChange);
    }
    pending.show(&catalog, prune);
    if ctx.dry_run {
        ui::skip("dry run; nothing applied");
        return Ok(Outcome::Done);
    }
    if !yes && pending.has_work(prune) && !confirm("Apply these changes?", true)? {
        ui::skip("cancelled; nothing applied");
        return Ok(Outcome::NoChange);
    }
    if !pending.migrations.is_empty() {
        config.save()?;
    }
    let files = if pending.files.is_empty() && pending.migrations.is_empty() && !always {
        Ok(())
    } else {
        apply_engine(
            &paths,
            &config,
            &engine::Options {
                hooks: hooks != Hooks::Never,
                // --yes means no questions: a hand-edited file is kept and reported.
                ..engine::Options::everything(force, !yes)
            },
        )
    };
    if hooks == Hooks::Never {
        // Files only means files only: nothing is installed either.
        files?;
        ui::skip(
            "hooks and package installs were skipped (--no-hooks); run them with: dotfiles apply",
        );
        return Ok(Outcome::Done);
    }
    // Converge even when a file or hook failed: packages are independent.
    let packages = converge(&paths, &catalog, &config, prune);
    files.and(packages)?;
    offer_packs(ctx, !yes, allow_dangerous)?;
    Ok(Outcome::Done)
}

/// Before an apply: refresh the trusted GitHub owners and report packs in
/// the list that are ignored as untrusted. With `allow_dangerous`, record
/// them in `allowed_packs` so this apply takes them in.
fn allow_listed_packs(ctx: &Ctx, allow_dangerous: bool) -> Result<()> {
    let (paths, mut config) = adopt::open()?;
    refresh_owners(&paths.home);
    let owners = config.trusted_owners(&paths.home);
    let ignored: Vec<String> = config
        .pack_specs(&paths.home)
        .into_iter()
        .filter(|s| !config.trusts(s, &owners))
        .collect();
    if ignored.is_empty() {
        return Ok(());
    }
    ui::section("Packs");
    if !allow_dangerous || ctx.dry_run {
        for s in &ignored {
            warn_untrusted(s, &owners);
        }
        return Ok(());
    }
    for s in &ignored {
        ui::warn(&format!(
            "{s}: allowed with --allow-dangerous; it runs code on this machine"
        ));
    }
    allow_packs(&paths.home, &mut config, &ignored)?;
    config.save()
}

/// Install what the plan says is missing (and, with `prune`, uninstall what
/// was deselected), probing again first since the hooks may have just
/// installed some of it. Records ownership afterwards.
fn converge(paths: &Paths, catalog: &Catalog, config: &Config, prune: bool) -> Result<()> {
    let selected = config.packages();
    let exclude = state::excludes(config.data_str("pkg_exclude"));
    let mut managed = Managed::load(&paths.home);
    let inv = Inventory::read();
    let plan = state::plan(catalog, &selected, &inv, &exclude, &managed);
    let mut failed = Vec::new();
    if plan.has_work(prune) {
        ui::section("Packages");
    }
    for id in &plan.install {
        let Some(p) = catalog.get(id) else { continue };
        let cmd = state::install_command(p, &inv, &exclude);
        if cmd.is_empty() || !sh(&format!("install {}", p.name), &cmd)? {
            failed.push(id.clone());
        }
    }
    if prune {
        for id in &plan.remove {
            let Some(p) = catalog.get(id) else { continue };
            match state::uninstall_command(p, &inv) {
                Some(cmd) => {
                    if !sh(&format!("uninstall {}", p.name), &cmd)? {
                        failed.push(id.clone());
                    }
                }
                None => ui::warn(&format!(
                    "{} came from an installer script; remove it by hand",
                    p.name
                )),
            }
        }
    }
    managed.refresh(catalog, &selected, &Inventory::read(), &exclude);
    managed.save()?;
    if !failed.is_empty() {
        bail!(
            "could not install or remove: {}; retry: dotfiles apply (dotfiles doctor shows the state)",
            failed.join(", ")
        );
    }
    Ok(())
}

/// Pending file changes as unified diffs; `targets` limits it to those files.
pub fn diff(targets: Vec<String>) -> Result<Outcome> {
    let (paths, _, config) = load()?;
    let engine = Engine::load(paths.clone(), &config)?;
    let only: Vec<String> = targets.iter().map(|t| target_of(&paths, t)).collect();
    let pending = engine.pending(&only);
    for change in &pending.changes {
        print!("{}", engine.diff(change));
    }
    for (target, error) in &pending.problems {
        ui::fail(&format!("{target}: {error}"));
    }
    if !pending.problems.is_empty() {
        bail!("some files could not be rendered");
    }
    Ok(if pending.changes.is_empty() {
        Outcome::NoChange
    } else {
        Outcome::Done
    })
}

/// Ask the setup questions that have no saved answer, then apply. Creates
/// the config on a new machine.
pub fn config(ctx: &Ctx, defaults: bool, set: Vec<String>, no_apply: bool) -> Result<Outcome> {
    ui::section("Setup questions (saved answers are kept)");
    let discovered = Paths::discover()?;
    let (paths, mut config) = if discovered.config.exists() || adopt::needed(&discovered) {
        adopt::open()?
    } else {
        let config = init::blank(&discovered.config)?;
        (discovered, config)
    };
    engine::format_of(&paths.source)?;
    let answers = init::Answers::new(defaults, &set)?;
    let changed = init::run(&paths, &mut config, &answers)?;
    if ctx.dry_run {
        ui::skip("dry run; nothing saved or applied");
        return Ok(Outcome::Done);
    }
    if changed {
        config.save()?;
        ui::ok(&format!("saved to {}", tilde(&paths.config, &paths.home)));
    } else {
        ui::skip("every answer is already saved");
    }
    if no_apply {
        ui::hint("apply later: dotfiles apply");
        return Ok(Outcome::Done);
    }
    apply(ctx, Apply::unattended())
}

/// Print every managed file and hook rendered for this machine into `out`
/// (`home/`, `modify/`, `hooks/`), touching nothing else. CI renders each
/// machine type this way; so can a session that wants to compare two commits.
pub fn render(out: std::path::PathBuf) -> Result<Outcome> {
    let (paths, _, config) = load()?;
    let engine = Engine::load(paths, &config)?;
    let count = engine.render_to(&out)?;
    ui::ok(&format!("rendered {count} files into {}", out.display()));
    Ok(Outcome::Done)
}

/// Managed files (paths under $HOME), one per line.
pub fn managed(ctx: &Ctx) -> Result<Outcome> {
    let (paths, _, config) = load()?;
    let engine = Engine::load(paths, &config)?;
    if ctx.format == Format::Json {
        // `rendered` is where `dotfiles render <dir>` puts each one.
        let entries: Vec<serde_json::Value> = engine
            .files()
            .chain(engine.hooks())
            .map(|e| {
                let (kind, dir) = match e.kind {
                    engine::source::Kind::File => ("file", "home"),
                    engine::source::Kind::Modify => ("modify", "modify"),
                    engine::source::Kind::Hook { .. } => ("hook", "hooks"),
                };
                let source = e
                    .source
                    .strip_prefix(&engine.paths.source)
                    .unwrap_or(&e.source);
                json!({
                    "target": e.target,
                    "source": source,
                    "kind": kind,
                    "template": e.template,
                    "rendered": format!("{dir}/{}", e.target),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&entries)?);
    } else {
        for file in engine.files() {
            println!("{}", file.target);
        }
    }
    Ok(Outcome::Done)
}

pub fn source_path() -> Result<Outcome> {
    println!("{}", Paths::discover()?.source.display());
    Ok(Outcome::Done)
}

pub fn update(ctx: &Ctx, target: UpdateTarget) -> Result<Outcome> {
    let mut steps: Vec<(String, String)> = Vec::new();
    if matches!(target, UpdateTarget::All | UpdateTarget::Brew) {
        steps.push(("brew update".into(), "brew update".into()));
        steps.push(("brew upgrade".into(), "brew upgrade".into()));
    }
    if matches!(target, UpdateTarget::All | UpdateTarget::Ai) {
        // The selected AI coding CLIs (catalog category "agents"): Homebrew
        // ones are upgraded in place, installer-based ones re-run their
        // installer, which updates them.
        let (_, catalog, config) = load()?;
        let selected = config.packages();
        let agents: Vec<&Package> = catalog
            .packages
            .iter()
            .filter(|p| p.category == "agents" && selected.contains(&p.id))
            .collect();
        let brewed: Vec<&str> = agents
            .iter()
            .flat_map(|p| p.brew.iter().chain(&p.cask))
            .map(String::as_str)
            .collect();
        if cfg!(target_os = "macos") && !brewed.is_empty() && matches!(target, UpdateTarget::Ai) {
            steps.push(("brew update".into(), "brew update".into()));
            steps.push((
                format!("upgrade {}", brewed.join(", ")),
                format!("brew upgrade {}", brewed.join(" ")),
            ));
        }
        for p in agents {
            if let Some(cmd) = p.installer_command() {
                steps.push((format!("update {}", p.name), cmd));
            }
        }
    }

    ui::section("Updating");
    if ctx.dry_run {
        for (label, cmd) in &steps {
            ui::skip(&format!("would run {label}: {cmd}"));
        }
        ui::skip("would run dotfiles apply --hooks");
        return Ok(Outcome::Done);
    }
    for (label, cmd) in &steps {
        if !sh(label, cmd)? {
            bail!("{label} failed; fix it, then rerun: dotfiles package update");
        }
    }
    let (paths, _, config) = load()?;
    apply_files(&paths, &config)?;
    Ok(Outcome::Done)
}

// ---- Inspection -----------------------------------------------------------------

fn version_of(bin: &str) -> Option<String> {
    let out = Command::new(bin).arg("--version").output().ok()?;
    out.status.success().then(|| {
        short_version(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or(""),
        )
    })
}

/// The version number from a `--version` line, with the tool's own
/// decoration (product name, commit, build date) kept only when there is no
/// recognizable number: `gh version 2.70.5 (2026-06-03)` -> `2.70.5`.
fn short_version(line: &str) -> String {
    line.split(|c: char| c.is_whitespace() || c == ',')
        .find(|w| {
            let w = w.trim_start_matches('v');
            w.contains('.') && w.chars().next().is_some_and(|c| c.is_ascii_digit())
        })
        .map(|w| w.trim_end_matches('.').to_string())
        .unwrap_or_else(|| line.trim().to_string())
}

pub fn status(ctx: &Ctx) -> Result<Outcome> {
    let (paths, catalog, config) = load()?;
    let selected = config.packages();
    let packs = config.pack_specs(&paths.home);
    let effective = catalog.effective(&selected);
    let pending: Vec<&str> = catalog
        .packages
        .iter()
        .filter(|p| effective.contains(&p.id) && !p.setup.is_empty())
        .filter(|p| !p.check.as_deref().is_some_and(passes))
        .map(|p| p.id.as_str())
        .collect();
    let engine_state = State::load(&paths.state);
    let tools = ["claude", "codex", "agy", "copilot", "opencode", "cortex"];
    let versions: Vec<(&str, Option<String>)> = tools.iter().map(|t| (*t, version_of(t))).collect();

    if ctx.format == Format::Json {
        let tools: serde_json::Map<String, serde_json::Value> = versions
            .iter()
            .map(|(t, v)| (t.to_string(), json!(v)))
            .collect();
        let data = json!({
            "version": env!("CARGO_PKG_VERSION"),
            "source": paths.source,
            "config": paths.config,
            "commit": git(&paths.source, &["rev-parse", "HEAD"]),
            // Where the last `dotfiles update` moved the checkout from and to.
            "last_update": engine_state.last_update,
            "moved_from_chezmoi": engine_state.adopted_from_chezmoi,
            "backups": paths.state.join("backups"),
            "machine": config.machine(),
            "packages": selected,
            "packs": packs,
            "setup_pending": pending,
            "tools": tools,
        });
        println!("{}", serde_json::to_string_pretty(&data)?);
        return Ok(Outcome::Done);
    }

    ui::section("Dotfiles");
    let commit = git(&paths.source, &["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    ui::ok(&format!(
        "source: {} at {commit}",
        tilde(&paths.source, &paths.home)
    ));
    if let Some(update) = &engine_state.last_update {
        ui::skip(&format!(
            "last update: {} → {}",
            &update.from[..update.from.len().min(7)],
            &update.to[..update.to.len().min(7)]
        ));
    }
    ui::ok(&format!(
        "machine: {}",
        config.machine().unwrap_or_else(|| "unknown".into())
    ));
    ui::ok(&format!(
        "packages: {}",
        if selected.is_empty() {
            "none".into()
        } else {
            selected.join(", ")
        }
    ));
    ui::ok(&format!(
        "packs: {}",
        if packs.is_empty() {
            "none".into()
        } else {
            packs.join(", ")
        }
    ));
    if !pending.is_empty() {
        ui::warn(&format!("setup pending: {}", pending.join(", ")));
        ui::hint("finish it: dotfiles package setup");
    }
    ui::section("Tools");
    for (tool, version) in versions {
        match version {
            Some(v) => ui::ok(&format!("{tool}: {v}")),
            None => ui::skip(&format!("{tool}: not installed")),
        }
    }
    Ok(Outcome::Done)
}

/// Open the checkout in $EDITOR, or the source file behind one managed file.
pub fn edit(target: Option<String>) -> Result<Outcome> {
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nvim".into());
    let (paths, file) = match target {
        None => (Paths::discover()?, None),
        Some(arg) => {
            let (paths, _, config) = load()?;
            let target = target_of(&paths, &arg);
            let engine = Engine::load(paths.clone(), &config)?;
            let source = engine
                .files()
                .find(|e| e.target == target)
                .map(|e| e.source.clone())
                .with_context(|| {
                    format!("~/{target} is not managed (dotfiles managed lists what is)")
                })?;
            (paths, Some(source))
        }
    };
    let mut cmd = Command::new(&editor);
    match &file {
        Some(file) => cmd.arg(file),
        None => cmd.arg("."),
    };
    cmd.current_dir(&paths.source)
        .status()
        .with_context(|| format!("running {editor}"))?;
    if file.is_some() {
        ui::hint("apply the edit: dotfiles apply");
    }
    Ok(Outcome::Done)
}

/// Start managing files that exist under $HOME: copy each into the checkout
/// under the name that deploys it back with the same permissions. A file
/// already managed as a plain copy is refreshed from $HOME.
pub fn track(ctx: &Ctx, files: Vec<String>) -> Result<Outcome> {
    use std::os::unix::fs::PermissionsExt;
    let (paths, _, config) = load()?;
    let engine = Engine::load(paths.clone(), &config)?;
    ui::section("Track");
    for arg in &files {
        let target = target_of(&paths, arg);
        let live = paths.home.join(&target);
        let meta =
            std::fs::metadata(&live).with_context(|| format!("reading {}", live.display()))?;
        if !meta.is_file() || !live.starts_with(&paths.home) {
            bail!(
                "{arg}: only regular files under {} can be tracked",
                paths.home.display()
            );
        }
        if engine.is_ignored(&target) {
            bail!(
                "~/{target} is on the ignore list (.dotfiles/ignore), so it would never be applied"
            );
        }
        let dest = match engine.files().find(|e| e.target == target) {
            Some(entry) if entry.template || entry.kind != engine::source::Kind::File => bail!(
                "~/{target} is generated from {}; edit that instead: dotfiles edit ~/{target}",
                entry.source.display()
            ),
            Some(entry) => entry.source.clone(),
            None => {
                // Reuse the checkout's directories as far as they go, then
                // name the rest after the live ones.
                let parts: Vec<&str> = target.split('/').collect();
                let (dirs, name) = parts.split_at(parts.len() - 1);
                let mut dest = paths.source.clone();
                let mut prefix = String::new();
                for dir in dirs {
                    prefix = if prefix.is_empty() {
                        dir.to_string()
                    } else {
                        format!("{prefix}/{dir}")
                    };
                    dest = match engine.source_dir_of(&prefix) {
                        Some(existing) => existing.to_path_buf(),
                        None => {
                            let mode = std::fs::metadata(paths.home.join(&prefix))?
                                .permissions()
                                .mode();
                            dest.join(engine::source::source_name(dir, mode & 0o077 == 0, false))
                        }
                    };
                }
                let mode = meta.permissions().mode();
                dest.join(engine::source::source_name(
                    name[0],
                    mode & 0o077 == 0,
                    mode & 0o111 != 0,
                ))
            }
        };
        let shown = dest
            .strip_prefix(&paths.source)
            .unwrap_or(&dest)
            .display()
            .to_string();
        if ctx.dry_run {
            ui::skip(&format!("would copy ~/{target} to {shown}"));
            continue;
        }
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        std::fs::copy(&live, &dest).with_context(|| format!("writing {}", dest.display()))?;
        // The mode lives in the name; keep the copy itself ordinary.
        std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o644))?;
        ui::change('+', &format!("~/{target} -> {shown}"));
    }
    if !ctx.dry_run {
        ui::hint(&format!(
            "commit it: git -C {} status",
            paths.source.display()
        ));
    }
    Ok(Outcome::Done)
}

pub fn clean(ctx: &Ctx, yes: bool) -> Result<Outcome> {
    let root = home()?.join("github");
    let root = root.display();
    let find = |name: &str, depth: u8| {
        format!("find '{root}' -maxdepth {depth} -name {name} -type d -prune")
    };
    ui::section(&format!("Clean regenerable artifacts under {root}"));
    if ctx.dry_run {
        sh(
            "would remove these directories",
            &format!(
                "{{ {}; {}; {}; }} 2>/dev/null",
                find("target", 3),
                find("node_modules", 3),
                find("__pycache__", 4)
            ),
        )?;
        ui::skip("would also clear go, pip, uv, and Homebrew caches");
        return Ok(Outcome::Done);
    }
    if !yes
        && !confirm(
            "Delete target/, node_modules/, __pycache__/ and tool caches?",
            false,
        )?
    {
        ui::skip("cancelled; nothing removed");
        return Ok(Outcome::NoChange);
    }
    sh("disk before", "df -h / | awk 'NR==2 {print $4 \" free\"}'")?;
    for (name, depth) in [("target", 3), ("node_modules", 3), ("__pycache__", 4)] {
        sh(
            &format!("removed {name}/ directories"),
            &format!(
                "{} -exec rm -rf {{}} + 2>/dev/null; true",
                find(name, depth)
            ),
        )?;
    }
    sh(
        "cleared tool caches",
        "go clean -cache 2>/dev/null; pip cache purge 2>/dev/null; uv cache clean 2>/dev/null; brew cleanup --prune=all -s 2>/dev/null; true",
    )?;
    sh("disk after", "df -h / | awk 'NR==2 {print $4 \" free\"}'")?;
    Ok(Outcome::Done)
}

fn git(source: &std::path::Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(source)
        .args(args)
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Fast-forward the checkout. A failure only warns: the current checkout is
/// still applied. The move is recorded so it can be found again.
fn pull(paths: &Paths) -> Result<()> {
    ui::section("Dotfiles (pull)");
    let before = git(&paths.source, &["rev-parse", "HEAD"]);
    let pulled = Command::new("git")
        .arg("-C")
        .arg(&paths.source)
        .args([
            "-c",
            "advice.diverging=false",
            "pull",
            "--ff-only",
            "--quiet",
        ])
        .status()
        .context("running git (is it installed?)")?
        .success();
    if !pulled {
        ui::warn("could not pull the dotfiles; applying the current checkout");
        ui::hint(&format!("check: git -C {} status", paths.source.display()));
        return Ok(());
    }
    let after = git(&paths.source, &["rev-parse", "HEAD"]);
    match (before, after) {
        (Some(from), Some(to)) if from != to => {
            ui::ok(&format!(
                "{} → {}",
                &from[..from.len().min(7)],
                &to[..to.len().min(7)]
            ));
            let mut state = State::load(&paths.state);
            state.last_update = Some(Update {
                from,
                to,
                at: engine::state::now(),
            });
            state.save()?;
        }
        _ => ui::skip("already at the newest commit"),
    }
    Ok(())
}

/// `dotfiles update`: the CLI first, then the checkout, then apply. When the
/// CLI updated itself, the new binary takes over (`resumed`), so a checkout
/// that needs the newer CLI is never applied by the older one. A failed CLI
/// update only warns: the dotfiles still update.
pub fn update_all(ctx: &Ctx, resumed: bool) -> Result<Outcome> {
    if ctx.dry_run {
        ui::skip("dry run; would update the CLI, pull the dotfiles, then apply");
        return Ok(Outcome::Done);
    }
    if !resumed {
        let this = std::env::current_exe().ok();
        match self_update() {
            Ok(Outcome::Done) => {
                if let Some(exe) = this {
                    use std::os::unix::process::CommandExt;
                    // Only returns when the new binary could not start.
                    let err = Command::new(&exe).args(["update", "--resume"]).exec();
                    ui::warn(&format!(
                        "could not start the updated CLI ({err}); continuing with this one"
                    ));
                }
            }
            Ok(Outcome::NoChange) => {}
            Err(err) => {
                ui::warn(&format!("CLI update failed: {err:#}"));
                ui::hint("retry later: dotfiles self-update");
            }
        }
    }
    let paths = Paths::discover()?;
    pull(&paths)?;
    if let Ok(format) = engine::format_of(&paths.source)
        && format > engine::FORMAT
    {
        bail!(
            "the checkout now needs a newer dotfiles CLI (source format {format}) and none is released yet; nothing was applied. Retry in a few minutes: dotfiles update"
        );
    }
    // A fresh process would load the pulled catalog; this one reads it now.
    apply(ctx, Apply::unattended())
}

pub fn self_update() -> Result<Outcome> {
    ui::section("Self-update");
    ui::ok(&format!("current: v{}", env!("CARGO_PKG_VERSION")));
    match agentspec_update::self_update(REPO, env!("CARGO_PKG_VERSION"), "dotfiles")? {
        agentspec_update::UpdateResult::AlreadyUpToDate => {
            ui::skip("already up to date");
            Ok(Outcome::NoChange)
        }
        agentspec_update::UpdateResult::Updated { from, to } => {
            ui::ok(&format!("updated: {from} → {to}"));
            Ok(Outcome::Done)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn short_versions() {
        use super::short_version;
        assert_eq!(
            short_version("tool version v2.70.5, commit b81bd8d, built at 2026-06-03T21:59:37Z"),
            "v2.70.5"
        );
        assert_eq!(short_version("2.1.289 (Claude Code)"), "2.1.289");
        assert_eq!(short_version("GitHub Copilot CLI 1.0.91."), "1.0.91");
        assert_eq!(short_version("codex-cli 0.160.1"), "0.160.1");
        assert_eq!(short_version("nightly"), "nightly");
    }
}
