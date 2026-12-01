//! `dotfiles doctor`: one health report for the machine, each finding with the
//! command that fixes it. Read-only.

use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::Result;
use serde::Serialize;

use crate::catalog::Catalog;
use crate::commands::Ctx;
use crate::config::{Config, Pack, Paths};
use crate::identity::{gh_login, output};
use crate::migrate;
use crate::state::{self, Inventory, Managed};
use crate::{Format, Outcome, ui};

#[derive(Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Level {
    Ok,
    Warn,
    Fail,
}

#[derive(Serialize)]
struct Finding {
    check: &'static str,
    level: Level,
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fix: Option<String>,
}

#[derive(Default)]
struct Report(Vec<Finding>);

impl Report {
    fn ok(&mut self, check: &'static str, detail: impl Into<String>) {
        self.0.push(Finding {
            check,
            level: Level::Ok,
            detail: detail.into(),
            fix: None,
        });
    }
    fn warn(&mut self, check: &'static str, detail: impl Into<String>, fix: impl Into<String>) {
        self.0.push(Finding {
            check,
            level: Level::Warn,
            detail: detail.into(),
            fix: Some(fix.into()),
        });
    }
    fn fail(&mut self, check: &'static str, detail: impl Into<String>, fix: impl Into<String>) {
        self.0.push(Finding {
            check,
            level: Level::Fail,
            detail: detail.into(),
            fix: Some(fix.into()),
        });
    }
}

/// AI coding CLIs that have been installed more than one way at some point.
const SHADOW_CANDIDATES: &[&str] = &[
    "claude",
    "codex",
    "copilot",
    "agy",
    "opencode",
    "gemini",
    "cursor-agent",
    "amp",
];

pub fn run(ctx: &Ctx) -> Result<Outcome> {
    let mut r = Report::default();
    // The first command on a machine chezmoi set up moves it over.
    let (paths, config) = match crate::adopt::open() {
        Ok((paths, config)) => (paths, Some(config)),
        Err(err) => {
            r.fail("config", format!("{err:#}"), "dotfiles config");
            (Paths::discover()?, None)
        }
    };

    check_source(&mut r, &paths);
    let packs = config
        .as_ref()
        .map(|c| c.packs(&paths.home))
        .unwrap_or_default();
    let catalog = Catalog::load(&paths.source, &packs, &paths.home).ok();
    check_packs(&mut r, &packs, catalog.as_ref());
    if let Some(config) = &config {
        check_theme(&mut r, &paths, config, &packs);
    }
    check_catalog(&mut r, catalog.as_ref(), config.as_ref());
    check_cli_version(&mut r);
    if let Some(config) = &config {
        check_pending(&mut r, &paths, config);
    }
    check_python(&mut r);
    if let Some(config) = &config {
        check_gh_account(&mut r, config);
    }
    check_signing(&mut r);
    check_shadowing(&mut r);
    if let (Some(catalog), Some(config)) = (&catalog, &config) {
        check_packages(&mut r, &paths.home, catalog, config);
    }

    if ctx.format == Format::Json {
        println!("{}", serde_json::to_string_pretty(&r.0)?);
    } else {
        ui::section("Doctor");
        for f in &r.0 {
            let line = format!("{}: {}", f.check, f.detail);
            match f.level {
                Level::Ok => ui::ok(&line),
                Level::Warn => ui::warn(&line),
                Level::Fail => ui::fail(&line),
            }
            if let Some(fix) = &f.fix {
                ui::hint(&format!("fix: {fix}"));
            }
        }
        let count = |l: Level| r.0.iter().filter(|f| f.level == l).count();
        let (warns, fails) = (count(Level::Warn), count(Level::Fail));
        if warns + fails == 0 {
            ui::ok("everything looks healthy");
        } else {
            ui::hint(&format!("{fails} failing, {}", ui::count(warns, "warning")));
        }
    }
    let failing = r.0.iter().any(|f| f.level == Level::Fail);
    if failing {
        anyhow::bail!("doctor found failing checks");
    }
    Ok(Outcome::Done)
}

/// The checkout: present, in a layout this CLI reads, and clean.
fn check_source(r: &mut Report, paths: &Paths) {
    let source = crate::config::tilde(&paths.source, &paths.home);
    match crate::engine::format_of(&paths.source) {
        Err(err) => {
            r.fail("source", format!("{err:#}"), "dotfiles update");
            return;
        }
        Ok(format) if format > crate::engine::FORMAT => {
            r.fail(
                "source",
                format!("{source} needs a newer dotfiles CLI (source format {format})"),
                "dotfiles self-update",
            );
            return;
        }
        Ok(_) => {}
    }
    let git = |args: &[&str]| {
        output(
            "git",
            &[&["-C", &paths.source.to_string_lossy()], args].concat(),
        )
    };
    match git(&["status", "--porcelain"]) {
        None => r.warn(
            "source",
            format!("{source} is not a git checkout, so `dotfiles update` cannot pull"),
            "clone github.com/urmzd/dotfiles there, or set `source` in ~/.config/dotfiles/config.toml",
        ),
        Some(dirty) if !dirty.trim().is_empty() => r.warn(
            "source",
            format!("{source} has uncommitted changes"),
            format!("commit or stash the changes in {source}"),
        ),
        Some(_) => {
            let commit = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_default();
            r.ok("source", format!("{source} at {}", commit.trim()));
        }
    }
    let leftovers = crate::adopt::leftovers(paths);
    if !leftovers.is_empty() {
        r.ok(
            "chezmoi",
            format!(
                "no longer used; safe to delete when you are ready: {} (and `brew uninstall chezmoi` or ~/.local/bin/chezmoi)",
                leftovers.join(", ")
            ),
        );
    }
}

fn check_catalog(r: &mut Report, catalog: Option<&Catalog>, config: Option<&Config>) {
    let Some(catalog) = catalog else {
        r.fail(
            "catalog",
            "catalog.toml is missing or invalid",
            "dotfiles update",
        );
        return;
    };
    let Some(config) = config else {
        r.fail("config", "no dotfiles config", "dotfiles config");
        return;
    };
    let unknown: Vec<String> = config
        .packages()
        .into_iter()
        .filter(|id| catalog.get(id).is_none())
        .collect();
    if unknown.is_empty() {
        r.ok(
            "catalog",
            format!(
                "{} packages, every selected id exists",
                catalog.packages.len()
            ),
        );
    } else {
        let fix = if catalog.packs.iter().any(|p| p.error.is_some()) {
            "fix the pack catalog (above); its ids come back with it".to_string()
        } else {
            format!("dotfiles package remove {}", unknown.join(" "))
        };
        r.warn(
            "catalog",
            format!("selected but not in the catalog: {}", unknown.join(", ")),
            fix,
        );
    }
}

/// The theme in effect, an unknown `theme` setting, and broken pack themes.
fn check_theme(r: &mut Report, paths: &Paths, config: &Config, packs: &[Pack]) {
    let (themes, errors) = crate::theme::discover(&paths.source, packs, &paths.home);
    for (spec, error) in errors {
        r.fail(
            "theme",
            format!("{spec}: theme.toml ignored: {error}"),
            "fix the pack's theme.toml, then: dotfiles doctor",
        );
    }
    let setting = config.data_str("theme");
    match crate::theme::resolve(setting.as_deref(), &themes) {
        (_, _, false) => r.warn(
            "theme",
            format!(
                "`{}` is not a known theme; using the default",
                setting.unwrap_or_default()
            ),
            "dotfiles theme (lists them), then: dotfiles theme set <name>",
        ),
        (Some(t), why, true) => r.ok("theme", format!("{} ({why})", t.name)),
        (None, _, true) => {}
    }
}

/// Each pack: fetched (or present), and its catalog usable.
fn check_packs(r: &mut Report, packs: &[Pack], catalog: Option<&Catalog>) {
    for pack in packs {
        let name = pack.name();
        if !pack.dir.is_dir() {
            let fix = if pack.url.is_some() {
                "dotfiles apply (clones it; check repo access with dotfiles identity)"
            } else {
                "create the folder, or: dotfiles pack remove <spec>"
            };
            r.warn(
                "pack",
                format!("{name}: {} is not on disk", pack.dir.display()),
                fix,
            );
            continue;
        }
        match catalog.and_then(|c| c.packs.iter().find(|c| c.spec == pack.spec)) {
            Some(c) if c.error.is_some() => r.fail(
                "pack",
                format!(
                    "{name}: catalog ignored: {}",
                    c.error.as_deref().unwrap_or("")
                ),
                format!("fix {}, then: dotfiles doctor", c.path.display()),
            ),
            Some(c) if !c.skipped.is_empty() => r.warn(
                "pack",
                format!(
                    "{name}: {}; skipped ids already taken: {}",
                    ui::count(c.added.len(), "package"),
                    taken(&c.skipped)
                ),
                "rename them in the pack, or drop the duplicate pack",
            ),
            Some(c) => r.ok(
                "pack",
                format!(
                    "{name}: {} ({})",
                    ui::count(c.added.len(), "package"),
                    pack.spec
                ),
            ),
            None => r.ok("pack", format!("{name}: {}", pack.spec)),
        }
    }
}

/// `eng-cli (taken by engineer), notion (taken by the dotfiles catalog)`.
pub fn taken(skipped: &[(String, String)]) -> String {
    skipped
        .iter()
        .map(|(id, owner)| format!("{id} (taken by {owner})"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn check_cli_version(r: &mut Report) {
    let current = env!("CARGO_PKG_VERSION");
    let latest = output(
        "gh",
        &[
            "api",
            "repos/urmzd/dotfiles/releases/latest",
            "--jq",
            ".tag_name",
        ],
    )
    .or_else(|| {
        output(
            "curl",
            &[
                "-fsSL",
                "--max-time",
                "5",
                "https://api.github.com/repos/urmzd/dotfiles/releases/latest",
            ],
        )
        .and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok())
        .and_then(|v| v["tag_name"].as_str().map(String::from))
    });
    match latest.as_deref().map(|t| t.trim_start_matches('v')) {
        Some(latest) if newer(latest, current) => r.warn(
            "cli",
            format!("dotfiles v{current}; v{latest} is available"),
            "dotfiles update",
        ),
        Some(_) => r.ok("cli", format!("dotfiles v{current} is the latest release")),
        None => r.ok(
            "cli",
            format!("dotfiles v{current} (could not check for a newer release)"),
        ),
    }
}

/// Whether dotted version `a` is newer than `b`.
fn newer(a: &str, b: &str) -> bool {
    let parse = |v: &str| {
        v.split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    parse(a) > parse(b)
}

/// Files that differ from the checkout, hooks that are due, and sources
/// that do not render.
fn check_pending(r: &mut Report, paths: &Paths, config: &Config) {
    let pending = match crate::engine::Engine::load(paths.clone(), config) {
        Ok(engine) => engine.pending(&[]),
        Err(err) => {
            r.fail("apply", format!("{err:#}"), "dotfiles update");
            return;
        }
    };
    for (target, error) in &pending.problems {
        r.fail(
            "apply",
            format!("{target} does not render: {error}"),
            "dotfiles diff",
        );
    }
    let edited = pending.changes.iter().filter(|c| c.edited).count();
    let behind = pending.changes.len() - edited;
    if edited > 0 {
        r.warn(
            "apply",
            format!("{edited} file(s) were edited on this machine and differ from the dotfiles"),
            "dotfiles diff, then move the edit into the dotfiles or: dotfiles apply --force",
        );
    }
    if behind > 0 || !pending.hooks.is_empty() {
        r.warn(
            "apply",
            format!(
                "{behind} file(s) not applied yet, {} hook(s) to run (dotfiles plan lists them)",
                pending.hooks.len()
            ),
            "dotfiles apply",
        );
    } else if edited == 0 && pending.problems.is_empty() {
        r.ok("apply", "everything is applied");
    }
}

fn check_python(r: &mut Report) {
    let version = output("python3", &["--version"]).unwrap_or_default();
    let numbers: Vec<u64> = version
        .trim_start_matches("Python ")
        .split('.')
        .take(2)
        .filter_map(|p| p.parse().ok())
        .collect();
    if numbers.len() < 2 {
        r.warn(
            "python",
            "python3 not found",
            "dotfiles apply --hooks (installs the default Python with uv)",
        );
    } else if (numbers[0], numbers[1]) < (3, 12) {
        r.warn(
            "python",
            format!("python3 is {version}; gcloud components need 3.12+"),
            "open a new shell, or dotfiles apply --hooks (default Python via uv)",
        );
    } else {
        r.ok(
            "python",
            format!("python3 is {}", version.trim_start_matches("Python ")),
        );
    }
    match std::env::var("CLOUDSDK_PYTHON") {
        Ok(p) if std::path::Path::new(&p).exists() => {
            r.ok("gcloud", format!("CLOUDSDK_PYTHON = {p}"))
        }
        Ok(p) => r.warn(
            "gcloud",
            format!("CLOUDSDK_PYTHON points at a missing file: {p}"),
            "dotfiles apply --hooks",
        ),
        Err(_) if on_path("gcloud") => r.warn(
            "gcloud",
            "CLOUDSDK_PYTHON is not set; gcloud may pick macOS's Python 3.9",
            "open a new shell",
        ),
        Err(_) => {}
    }
}

fn check_gh_account(r: &mut Report, config: &Config) {
    let Some(want) = config.data_str("github_username") else {
        return;
    };
    if !on_path("gh") {
        return;
    }
    match gh_login() {
        Some(login) if login == want => r.ok("github", format!("gh signed in as {want}")),
        Some(login) => r.warn(
            "github",
            format!("gh is signed in as {login}, but this machine pushes as {want}"),
            "dotfiles identity",
        ),
        None => r.warn(
            "github",
            format!("gh is not signed in (this machine pushes as {want})"),
            "dotfiles identity",
        ),
    }
}

fn check_signing(r: &mut Report) {
    let key =
        output("git", &["config", "--global", "--get", "user.signingkey"]).unwrap_or_default();
    if key.is_empty() {
        r.warn(
            "signing",
            "no commit signing key configured",
            "dotfiles identity",
        );
        return;
    }
    let has_secret = Command::new("gpg")
        .args(["--list-secret-keys", &key])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if has_secret {
        r.ok("signing", format!("commits signed with {key}"));
    } else {
        r.fail(
            "signing",
            format!("signing key {key} is not in this machine's GPG keyring"),
            "dotfiles identity",
        );
    }
}

/// The same CLI installed twice: the first one on PATH wins, possibly stale.
fn check_shadowing(r: &mut Report) {
    let mut shadowed = Vec::new();
    for tool in SHADOW_CANDIDATES {
        let Some(all) = output("sh", &["-c", &format!("which -a {tool} 2>/dev/null")]) else {
            continue;
        };
        let mut real: Vec<String> = Vec::new();
        for path in all.lines() {
            let resolved = std::fs::canonicalize(path)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| path.into());
            if !real.contains(&resolved) {
                real.push(resolved);
            }
        }
        if real.len() > 1 {
            shadowed.push(format!(
                "{tool} ({} copies; {} wins)",
                real.len(),
                all.lines().next().unwrap_or("")
            ));
        }
    }
    if shadowed.is_empty() {
        r.ok("path", "no AI CLI is installed twice");
    } else {
        r.warn(
            "path",
            format!("installed more than once: {}", shadowed.join("; ")),
            "remove the stale copy (often an npm global in fnm's Node); dotfiles apply --hooks migrates known ones",
        );
    }
}

/// The same plan `dotfiles plan` prints: desired vs what is installed now.
fn check_packages(r: &mut Report, home: &Path, catalog: &Catalog, config: &Config) {
    // Migrations run on a copy: doctor reports, it never writes.
    let mut config = config.clone();
    if let Ok(changes) = migrate::run(&mut config, catalog)
        && !changes.is_empty()
    {
        r.warn("migrations", changes.join("; "), "dotfiles apply");
    }
    let exclude = state::excludes(config.data_str("pkg_exclude"));
    let plan = state::plan(
        catalog,
        &config.packages(),
        &Inventory::read(),
        &exclude,
        &Managed::load(home),
    );
    if plan.install.is_empty() {
        r.ok(
            "packages",
            format!(
                "all {} desired packages are installed",
                catalog.effective(&config.packages()).len()
            ),
        );
    } else {
        r.warn(
            "packages",
            format!("selected but not installed: {}", plan.install.join(", ")),
            "dotfiles apply",
        );
    }
    if !plan.remove.is_empty() {
        r.warn(
            "packages",
            format!("deselected but still installed: {}", plan.remove.join(", ")),
            "dotfiles apply --prune",
        );
    }
    if !plan.setup.is_empty() {
        r.warn(
            "setup",
            format!("sign-in pending: {}", plan.setup.join(", ")),
            "dotfiles package setup",
        );
    }
}

fn on_path(tool: &str) -> bool {
    output("sh", &["-c", &format!("command -v {tool}")]).is_some()
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn compares_versions_numerically() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0.0", "0.99.0"));
        assert!(!newer("0.4.0", "0.4.0"));
        assert!(!newer("0.3.9", "0.4.0"));
    }
}
