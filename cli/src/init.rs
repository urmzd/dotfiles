//! The setup questions behind `dotfiles config`. Each is asked at most once
//! and only when its answer cannot be derived; saved answers are reused, so
//! re-running on a configured machine asks nothing.
//!
//! Without a terminal, or with `--defaults`, every question takes its
//! default. `--set key=value` answers one up front (CI, install.sh).

use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use inquire::{Confirm, MultiSelect, Select, Text};
use serde_json::Value;

use crate::adopt::HEADER;
use crate::config::{Config, Paths, tilde};
use crate::engine::data::{look_path, read_toml};

const PRESETS: [&str; 4] = ["minimal", "standard", "full", "custom"];

pub struct Answers {
    /// Ask on the terminal; false takes every default.
    interactive: bool,
    preset: BTreeMap<String, String>,
}

impl Answers {
    pub fn new(defaults: bool, set: &[String]) -> Result<Self> {
        let mut preset = BTreeMap::new();
        for pair in set {
            let (key, value) = pair
                .split_once('=')
                .with_context(|| format!("--set takes key=value, got `{pair}`"))?;
            preset.insert(key.trim().to_string(), value.to_string());
        }
        Ok(Self {
            interactive: !defaults && std::io::stdin().is_terminal(),
            preset,
        })
    }

    fn text(&self, key: &str, question: &str, default: &str) -> Result<String> {
        if let Some(v) = self.preset.get(key) {
            return Ok(v.clone());
        }
        if !self.interactive {
            return Ok(default.to_string());
        }
        Ok(Text::new(question).with_default(default).prompt()?)
    }

    fn yes(&self, key: &str, question: &str, default: bool) -> Result<bool> {
        if let Some(v) = self.preset.get(key) {
            return Ok(matches!(v.as_str(), "true" | "yes" | "y" | "1"));
        }
        if !self.interactive {
            return Ok(default);
        }
        Ok(Confirm::new(question).with_default(default).prompt()?)
    }

    fn choice(&self, key: &str, question: &str, options: &[&str], default: &str) -> Result<String> {
        if let Some(v) = self.preset.get(key) {
            if !options.contains(&v.as_str()) {
                bail!("{key} must be one of: {}", options.join(", "));
            }
            return Ok(v.clone());
        }
        if !self.interactive {
            return Ok(default.to_string());
        }
        let start = options.iter().position(|o| *o == default).unwrap_or(0);
        Ok(Select::new(question, options.to_vec())
            .with_starting_cursor(start)
            .prompt()?
            .to_string())
    }

    fn several(
        &self,
        key: &str,
        question: &str,
        options: &[String],
        default: &[&str],
    ) -> Result<Vec<String>> {
        if let Some(v) = self.preset.get(key) {
            return Ok(split_list(v));
        }
        let default: Vec<String> = default
            .iter()
            .filter(|d| options.iter().any(|o| o == *d))
            .map(|d| d.to_string())
            .collect();
        if !self.interactive {
            return Ok(default);
        }
        let on: Vec<usize> = options
            .iter()
            .enumerate()
            .filter(|(_, o)| default.contains(o))
            .map(|(i, _)| i)
            .collect();
        Ok(MultiSelect::new(question, options.to_vec())
            .with_default(&on)
            .prompt()?)
    }
}

fn split_list(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd)
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The owner in a GitHub remote URL (`git@github.com:owner/repo.git`).
fn github_owner(remote: &str) -> Option<String> {
    let rest = remote.split("github.com").nth(1)?;
    let owner = rest.trim_start_matches([':', '/']).split('/').next()?;
    (!owner.is_empty() && rest.contains('/')).then(|| owner.to_string())
}

/// Fingerprint of the first secret GPG key whose UID has this email.
fn gpg_key_for(email: &str) -> Option<String> {
    if email.is_empty() || look_path("gpg").is_empty() {
        return None;
    }
    let listing = output(
        "gpg",
        &[
            "--list-secret-keys",
            "--with-colons",
            "--",
            &format!("<{email}>"),
        ],
    )?;
    listing.lines().find_map(|line| {
        let fpr = line.strip_prefix("fpr:")?.trim_matches(':');
        (fpr.len() == 40 && fpr.chars().all(|c| c.is_ascii_hexdigit())).then(|| fpr.to_string())
    })
}

fn ids_of(list: Option<&Value>) -> Vec<String> {
    list.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Packages a preset selects: its bundles' packages, plus packages that name
/// the preset themselves and suit this machine type.
pub fn preset_packages(
    catalog: &Value,
    preset: &str,
    bundles: Option<&[String]>,
    machine: &str,
) -> Vec<String> {
    let all_bundles = catalog
        .get("bundle")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut ids = Vec::new();
    for bundle in &all_bundles {
        let id = bundle.get("id").and_then(Value::as_str).unwrap_or_default();
        let chosen = match bundles {
            Some(picked) => picked.iter().any(|b| b == id),
            None => ids_of(bundle.get("presets")).iter().any(|p| p == preset),
        };
        if chosen {
            ids.extend(ids_of(bundle.get("packages")));
        }
    }
    // A custom pick still gets the standard single packages (fonts, notes).
    let level = if preset == "custom" {
        "standard"
    } else {
        preset
    };
    for package in catalog
        .get("package")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let machines = ids_of(package.get("machines"));
        let fits = machines.is_empty() || machines.iter().any(|m| m == machine);
        if fits && ids_of(package.get("presets")).iter().any(|p| p == level) {
            ids.extend(package.get("id").and_then(Value::as_str).map(String::from));
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

/// Fill in every answer the config lacks. Returns whether anything changed.
pub fn run(paths: &Paths, config: &mut Config, answers: &Answers) -> Result<bool> {
    let before = config.to_json()?;
    let saved = |config: &Config, key: &str| config.data_str(key);

    if !config.has_data("source") {
        config.set_data_str("source", &tilde(&paths.source, &paths.home))?;
    }

    // ---- Identity ----
    if saved(config, "name").is_none() {
        let default = if cfg!(target_os = "macos") {
            output("id", &["-F"]).unwrap_or_default()
        } else {
            String::new()
        };
        config.set_data_str("name", &answers.text("name", "Full name", &default)?)?;
    }

    // ---- Machine ---- (asked before any email: it decides the identity)
    let machine = match saved(config, "machine") {
        Some(m) => m,
        None => {
            let m = answers.choice("machine", "Machine type", &["personal", "work"], "personal")?;
            config.set_data_str("machine", &m)?;
            m
        }
    };
    let is_work = machine == "work";

    // The GitHub account this machine pushes as. Personal: the owner of this
    // checkout's origin. Work: the separate work account, asked once.
    if saved(config, "github_username").is_none() {
        let from_remote = output(
            "git",
            &[
                "-C",
                &paths.source.to_string_lossy(),
                "remote",
                "get-url",
                "origin",
            ],
        )
        .and_then(|remote| github_owner(&remote));
        let user = if is_work {
            answers.text(
                "github_username",
                "Work GitHub username (the account this machine pushes as)",
                "",
            )?
        } else {
            match answers
                .preset
                .get("github_username")
                .cloned()
                .or(from_remote)
            {
                Some(user) => user,
                None => answers.text("github_username", "GitHub username", "")?,
            }
        };
        config.set_data_str("github_username", &user)?;
    }

    // One identity per machine. A work machine only pulls this repo, so it
    // never asks for a personal email or key.
    let (email_key, key_key, email_q, key_q) = if is_work {
        (
            "work_email",
            "work_signing_key",
            "Work email for git commits",
            "Work GPG signing key ID (optional)",
        )
    } else {
        (
            "email",
            "gpg_signing_key",
            "Email for git commits",
            "GPG signing key ID (optional)",
        )
    };
    if saved(config, email_key).is_none() {
        config.set_data_str(email_key, &answers.text(email_key, email_q, "")?)?;
    }
    // Detect whenever no key is saved, so creating the key and re-running
    // picks it up; ask only the first time.
    if saved(config, key_key).is_none() {
        let email = saved(config, email_key).unwrap_or_default();
        let first_time = !config.has_data(key_key);
        let key = match gpg_key_for(&email) {
            Some(key) => key,
            None if first_time => answers.text(key_key, key_q, "")?,
            None => String::new(),
        };
        config.set_data_str(key_key, &key)?;
    }
    for key in [
        "email",
        "work_email",
        "gpg_signing_key",
        "work_signing_key",
        "ssh_signing_key",
    ] {
        if !config.has_data(key) {
            config.set_data_str(key, "")?;
        }
    }

    // ---- Packs ---- (company, team, personal overlays, stacked in order)
    let catalog = read_toml(&paths.source.join("catalog.toml"))?;
    if !config.has_data("packs") {
        let from_env = std::env::var("DOTFILES_PACKS")
            .ok()
            .filter(|list| !list.trim().is_empty());
        // Nothing chosen up front: ask, and offer what the catalog offers.
        let ask = !answers.preset.contains_key("packs") && from_env.is_none();
        let mut packs = match (answers.preset.get("packs"), from_env) {
            (Some(list), _) => split_list(list),
            (None, Some(list)) => split_list(&list),
            (None, None) if is_work => split_list(&answers.text(
                "packs",
                "Packs, in order, comma-separated: git URL, URL//folder (one folder of a repo, e.g. acme.git//backend-engineer), owner/repo, or local folder (optional)",
                "",
            )?),
            (None, None) => Vec::new(),
        };
        // A pack runs code, so one that is not from the user, their GitHub
        // orgs or a local folder takes effect only when allowed. install.sh
        // --allow-dangerous allows its --pack list.
        if !config.has_data("allowed_packs") {
            let allowed =
                if std::env::var_os("DOTFILES_ALLOW_DANGEROUS").is_some_and(|v| !v.is_empty()) {
                    packs.clone()
                } else {
                    Vec::new()
                };
            config.set_data_list("allowed_packs", &allowed)?;
        }
        // Packs the dotfiles catalog offers ([[pack]]): asked one by one. A
        // "no" is kept in declined_packs; `dotfiles pack add` offers it again.
        let mut declined = config.data_list("declined_packs");
        if ask {
            for offer in catalog
                .get("pack")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let field = |key: &str| offer.get(key).and_then(Value::as_str).unwrap_or_default();
                let (id, spec) = (field("id"), field("spec"));
                if id.is_empty() || spec.is_empty() {
                    continue;
                }
                let question = format!("Add pack {}: {}", field("name"), field("description"));
                if answers.yes(&format!("pack.{id}"), &question, false)? {
                    packs.push(spec.to_string());
                } else if !declined.iter().any(|d| d == id) {
                    declined.push(id.to_string());
                }
            }
        }
        config.set_packs(&packs)?;
        config.set_data_list("declined_packs", &declined)?;
    } else {
        // A config from before these keys trusts every pack it lists; write
        // that down so the rule is visible and stops applying to new packs.
        if !config.has_data("allowed_packs") {
            let listed = config.pack_specs(&paths.home);
            config.set_data_list("allowed_packs", &listed)?;
        }
        if !config.has_data("declined_packs") {
            config.set_data_list("declined_packs", &[])?;
        }
    }
    if !config.has_data("theme") {
        config.set_data_str("theme", "")?;
    }

    // ---- Features ----
    if !config.has_data("use_secrets") {
        let on = !is_work
            && answers.yes(
                "use_secrets",
                "Use age encryption + 1Password CLI for secrets",
                false,
            )?;
        config.set_data_bool("use_secrets", on)?;
    }
    if !config.has_data("install_cortex") {
        let on = answers.yes("install_cortex", "Install Snowflake Cortex Code CLI", false)?;
        config.set_data_bool("install_cortex", on)?;
    }

    // ---- Packages ---- (catalog.toml ids; refined later with `dotfiles package`)
    if !config.has_data("packages") {
        let preset = answers.choice(
            "package_preset",
            "Package preset; refine later with `dotfiles package` (minimal: core CLI, editor, core agent skills; standard: + cloud, fonts, developer skills; full: + framework skills; custom: pick bundles)",
            &PRESETS,
            "standard",
        )?;
        let bundles = if preset == "custom" {
            let names: Vec<String> = catalog
                .get("bundle")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|b| b.get("id")?.as_str().map(String::from))
                .collect();
            Some(answers.several(
                "bundles",
                "Bundles (space to toggle)",
                &names,
                &["cloud", "dev-skills"],
            )?)
        } else {
            None
        };
        let mut packages = preset_packages(&catalog, &preset, bundles.as_deref(), &machine);
        config.set_data_str("package_preset", &preset)?;
        // AI coding agents (catalog category "agents"): chosen on first setup.
        let agents: Vec<String> = catalog
            .get("package")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|p| p.get("category").and_then(Value::as_str) == Some("agents"))
            .filter_map(|p| p.get("id")?.as_str().map(String::from))
            .collect();
        packages.extend(answers.several(
            "agents",
            "AI coding CLIs to install (more later with `dotfiles package`)",
            &agents,
            &["claude-code", "codex"],
        )?);
        config.set_packages(&packages)?;
        // A fresh selection already holds what older configs are given later.
        config.set_data_bool("agents_seeded", true)?;
        config.set_data_bool("skills_seeded", true)?;
    }
    if !config.has_data("pkg_exclude") {
        let exclude = answers.text(
            "pkg_exclude",
            "Packages to exclude by name; separate with commas (optional; e.g. k9s)",
            "",
        )?;
        config.set_data_str("pkg_exclude", &exclude)?;
    }
    Ok(config.to_json()? != before)
}

/// A new config: the header, then where the checkout is. The header has to
/// sit above a key, or it would end up below everything added later.
pub fn blank(paths: &Paths) -> Result<Config> {
    let source = toml::Value::from(tilde(&paths.source, &paths.home));
    Config::parse_at(
        &paths.config,
        &format!("{HEADER}\n# The dotfiles checkout.\nsource = {source}\n\n"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_github_owners() {
        assert_eq!(
            github_owner("git@github.com:urmzd/dotfiles.git").as_deref(),
            Some("urmzd")
        );
        assert_eq!(
            github_owner("https://github.com/acme/x").as_deref(),
            Some("acme")
        );
        assert_eq!(github_owner("https://gitlab.com/acme/x"), None);
        assert_eq!(github_owner("git@github.com:"), None);
    }

    #[test]
    fn presets_pick_bundles_and_single_packages() {
        let catalog = json!({
            "bundle": [
                { "id": "cloud", "packages": ["docker", "terraform"], "presets": ["standard", "full"] },
                { "id": "web", "packages": ["skills-web"], "presets": ["full"] },
            ],
            "package": [
                { "id": "nerd-fonts", "presets": ["standard", "full"] },
                { "id": "obsidian", "presets": ["standard", "full"], "machines": ["personal"] },
                { "id": "zig" },
            ],
        });
        assert_eq!(
            preset_packages(&catalog, "minimal", None, "personal"),
            Vec::<String>::new()
        );
        assert_eq!(
            preset_packages(&catalog, "standard", None, "work"),
            vec!["docker", "nerd-fonts", "terraform"]
        );
        assert_eq!(
            preset_packages(&catalog, "full", None, "personal"),
            vec![
                "docker",
                "nerd-fonts",
                "obsidian",
                "skills-web",
                "terraform"
            ]
        );
        let custom = preset_packages(&catalog, "custom", Some(&["web".to_string()]), "personal");
        assert_eq!(custom, vec!["nerd-fonts", "obsidian", "skills-web"]);
    }

    #[test]
    fn defaults_fill_a_new_config_without_asking() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("src");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(
            source.join("catalog.toml"),
            "[[bundle]]\nid = \"cloud\"\nname = \"C\"\ndescription = \"d\"\npackages = [\"docker\"]\npresets = [\"standard\"]\n\n[[package]]\nid = \"docker\"\nname = \"D\"\ndescription = \"d\"\ncategory = \"cloud\"\n\n[[package]]\nid = \"codex\"\nname = \"X\"\ndescription = \"d\"\ncategory = \"agents\"\n",
        )
        .unwrap();
        let home = dir.path().join("home");
        let paths = Paths {
            home: home.clone(),
            source,
            config: home.join(".config/dotfiles/config.toml"),
            state: home.join(".local/state/dotfiles"),
            legacy_config: home.join(".config/chezmoi/chezmoi.toml"),
        };
        let mut config = blank(&paths).unwrap();
        let answers = Answers::new(
            true,
            &[
                "machine=work".into(),
                "work_email=ci@work.example.com".into(),
                "github_username=ci-work".into(),
                "name=CI".into(),
                "work_signing_key=".into(),
            ],
        )
        .unwrap();
        assert!(run(&paths, &mut config, &answers).unwrap());
        assert_eq!(config.machine().as_deref(), Some("work"));
        assert_eq!(
            config.data_str("work_email").as_deref(),
            Some("ci@work.example.com")
        );
        assert_eq!(config.packages(), vec!["codex", "docker"]);
        assert_eq!(config.data_bool("use_secrets"), Some(false));
        assert!(config.has_data("agents_seeded") && config.has_data("packs"));
        // A second pass has nothing left to ask or change.
        assert!(!run(&paths, &mut config, &answers).unwrap());
    }
}
