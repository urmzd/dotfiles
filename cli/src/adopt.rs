//! Machines set up before v0.41 were applied by chezmoi. The first command
//! the newer CLI runs on one moves it over, once:
//!
//!   ~/.config/chezmoi/chezmoi.toml [data]  ->  ~/.config/dotfiles/config.toml
//!   chezmoi's record of written files and
//!   scripts already run (chezmoi state dump) -> ~/.local/state/dotfiles/engine.json
//!
//! chezmoi's own files are read and never changed, so going back is
//! `rm ~/.config/dotfiles/config.toml` plus an older checkout. The config is
//! written last: an interrupted run starts over on the next command.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::config::{Config, LEGACY_SOURCE, Paths, tilde};
use crate::engine::state::{State, Written};
use crate::engine::{self, Engine};
use crate::ui;

/// Keys chezmoi's config stored that are now detected on every run.
const DERIVED: [&str; 8] = [
    "is_personal",
    "is_work",
    "is_macos",
    "is_linux",
    "is_wsl",
    "has_homebrew",
    "has_apt",
    "has_direnv",
];

/// Written first, in this order; any other key follows in file order.
const ORDER: [&str; 19] = [
    "name",
    "email",
    "work_email",
    "github_username",
    "gpg_signing_key",
    "ssh_signing_key",
    "work_signing_key",
    "machine",
    "packs",
    "declined_packs",
    "allowed_packs",
    "theme",
    "use_secrets",
    "install_cortex",
    "packages",
    "agents_seeded",
    "skills_seeded",
    "pkg_exclude",
    "package_preset",
];

/// Package groups from before the catalog (`install_*` flags), as catalog ids.
const LEGACY_GROUPS: [(&str, &[&str]); 5] = [
    (
        "install_cloud",
        &["docker", "kubernetes", "terraform", "runpod"],
    ),
    ("install_fonts", &["nerd-fonts"]),
    ("install_mobile", &["android", "cocoapods"]),
    ("install_alt_langs", &["zig", "scala", "mise"]),
    ("install_temporal", &["temporal"]),
];

pub const HEADER: &str = "\
# This machine's dotfiles settings. Change them with `dotfiles config`,
# `dotfiles package`, `dotfiles pack` and `dotfiles theme`, or edit this file
# and run `dotfiles apply`.
";

/// The paths and config every command starts from. A machine chezmoi set up
/// is moved over first.
pub fn open() -> Result<(Paths, Config)> {
    let mut paths = Paths::discover()?;
    if needed(&paths) {
        if crate::dry_run() {
            // Preview: the same move, written to a scratch folder instead.
            // Done once per run; later calls reuse it.
            let scratch =
                std::env::temp_dir().join(format!("dotfiles-preview-{}", std::process::id()));
            let real = paths.clone();
            paths.config = scratch.join("config.toml");
            paths.state = scratch.join("state");
            if !paths.config.exists() {
                adopt(&real, &paths)?;
                ui::skip("dry run: the move above was only previewed; nothing was saved");
            }
        } else {
            adopt(&paths, &paths)?;
            paths = Paths::discover()?;
        }
    }
    let config = Config::load(&paths.config)?;
    Ok((paths, config))
}

/// A chezmoi config exists and the dotfiles one does not yet.
pub fn needed(paths: &Paths) -> bool {
    !paths.config.exists() && paths.legacy_config.exists()
}

/// The new config's text for a chezmoi config's text.
pub fn convert(legacy: &str, source: &str, home: &Path) -> Result<String> {
    let doc: toml::Value = toml::from_str(legacy).context("parsing the chezmoi config")?;
    let empty = toml::map::Map::new();
    let data = doc
        .get("data")
        .and_then(toml::Value::as_table)
        .unwrap_or(&empty);
    let flag = |key: &str| {
        data.get(key)
            .and_then(toml::Value::as_bool)
            .unwrap_or(false)
    };
    let text = |key: &str| {
        data.get(key)
            .and_then(toml::Value::as_str)
            .filter(|s| !s.is_empty())
    };
    let mut out = toml::map::Map::new();
    for (key, value) in data {
        if !DERIVED.contains(&key.as_str())
            && !key.starts_with("install_")
            && key != "work_pack"
            && key != "work_pack_repo"
        {
            out.insert(key.clone(), value.clone());
        }
    }
    out.insert("install_cortex".into(), flag("install_cortex").into());
    let machine = match text("machine") {
        Some(m) => m.to_string(),
        None if flag("is_work") => "work".into(),
        None => "personal".into(),
    };
    // One list of packs replaced the single work pack.
    if !data.contains_key("packs") {
        let packs: Vec<toml::Value> = match text("work_pack").or_else(|| text("work_pack_repo")) {
            Some(pack) => vec![pack.into()],
            None if machine == "work" && home.join(".config/work").is_dir() => {
                vec!["~/.config/work".into()]
            }
            None => Vec::new(),
        };
        out.insert("packs".into(), packs.into());
    }
    // Catalog ids replaced the install_* group flags.
    if !data.contains_key("packages") {
        let mut ids: BTreeSet<&str> = LEGACY_GROUPS
            .iter()
            .filter(|(group, _)| flag(group))
            .flat_map(|(_, ids)| ids.iter().copied())
            .collect();
        if machine == "personal" {
            ids.insert("obsidian");
        }
        let ids: Vec<toml::Value> = ids.into_iter().map(Into::into).collect();
        out.insert("packages".into(), ids.into());
    }
    out.insert("machine".into(), machine.into());

    let mut lines = vec![
        HEADER.to_string(),
        "# The dotfiles checkout.".to_string(),
        format!("source = {}", toml::Value::from(source)),
        String::new(),
    ];
    let mut keys: Vec<&String> = out.keys().collect();
    keys.sort_by_key(|k| ORDER.iter().position(|o| o == k).unwrap_or(ORDER.len()));
    for key in keys {
        lines.push(format!("{key} = {}", out[key]));
    }
    Ok(lines.join("\n") + "\n")
}

/// chezmoi's record of what it wrote and ran, when chezmoi is still
/// installed. Read from a copy of its database: during the hand-off this
/// runs inside `chezmoi apply`, which holds the lock on the real one.
fn chezmoi_state(paths: &Paths) -> Option<Value> {
    let chezmoi = engine::data::look_path("chezmoi");
    if chezmoi.is_empty() {
        return None;
    }
    let database = paths.legacy_config.with_file_name("chezmoistate.boltdb");
    let copy = std::env::temp_dir().join(format!(
        "dotfiles-chezmoistate-{}.boltdb",
        std::process::id()
    ));
    std::fs::copy(&database, &copy).ok()?;
    let out = Command::new(chezmoi)
        .arg("--config")
        .arg(&paths.legacy_config)
        .arg("--persistent-state")
        .arg(&copy)
        .args(["state", "dump", "--format=json"])
        .stderr(Stdio::null())
        .output();
    let _ = std::fs::remove_file(&copy);
    let out = out.ok()?;
    out.status
        .success()
        .then(|| serde_json::from_slice(&out.stdout).ok())
        .flatten()
}

/// Carry chezmoi's record into the engine state: the content it last wrote
/// to each managed file, and the names of the scripts it ran.
pub fn import(
    dump: &Value,
    home: &Path,
    managed: &BTreeSet<String>,
    state: &mut State,
) -> Vec<String> {
    let mut hooks = BTreeSet::new();
    let entries = dump.get("entryState").and_then(Value::as_object);
    for (path, entry) in entries.into_iter().flatten() {
        let Ok(rel) = Path::new(path).strip_prefix(home) else {
            continue;
        };
        let rel = rel.to_string_lossy().into_owned();
        match entry.get("type").and_then(Value::as_str) {
            Some("script") => {
                hooks.insert(rel);
            }
            Some("file") if managed.contains(&rel) => {
                if let Some(sha) = entry.get("contentsSHA256").and_then(Value::as_str) {
                    state.files.insert(
                        rel,
                        Written {
                            sha256: sha.to_string(),
                            mode: entry.get("mode").and_then(Value::as_u64).unwrap_or(0) as u32
                                & 0o777,
                        },
                    );
                }
            }
            _ => {}
        }
    }
    let scripts = dump.get("scriptState").and_then(Value::as_object);
    for script in scripts.into_iter().flatten().map(|(_, v)| v) {
        if let Some(name) = script.get("name").and_then(Value::as_str) {
            hooks.insert(name.to_string());
        }
    }
    hooks.into_iter().collect()
}

/// Move the machine at `paths` over, writing the config and state to the
/// locations in `to` (the same paths, except in a dry run).
fn adopt(paths: &Paths, to: &Paths) -> Result<()> {
    ui::section("Moving this machine from chezmoi to the dotfiles CLI");
    if engine::format_of(&paths.source).is_err() {
        bail!(
            "the checkout at {} is still in the chezmoi layout; pull the new one first: dotfiles update",
            paths.source.display()
        );
    }
    let legacy = std::fs::read_to_string(&paths.legacy_config)
        .with_context(|| format!("reading {}", paths.legacy_config.display()))?;
    let text = convert(&legacy, &tilde(&paths.source, &paths.home), &paths.home)?;
    let config = Config::parse_at(&to.config, &text)?;

    // State before config: the config's presence marks the move as done.
    let engine = Engine::load(paths.clone(), &config)?;
    let mut state = State::load(&to.state);
    let managed: BTreeSet<String> = engine.files().map(|e| e.target.clone()).collect();
    let marked = match chezmoi_state(paths) {
        Some(dump) => {
            let ran = import(&dump, &paths.home, &managed, &mut state);
            ui::ok(&format!(
                "carried over chezmoi's record of {}",
                ui::count(state.files.len(), "file")
            ));
            engine.mark_hooks_done(&mut state, Some(&ran))?
        }
        None => {
            ui::skip(
                "chezmoi's record could not be read (chezmoi is not installed, or has no state); treating its setup scripts as done",
            );
            engine.mark_hooks_done(&mut state, None)?
        }
    };
    ui::ok(&format!(
        "{} already ran under chezmoi and will not run again",
        ui::count(marked, "setup hook")
    ));
    state.adopted_from_chezmoi = Some(env!("CARGO_PKG_VERSION").to_string());
    state.save()?;
    config.save()?;
    if to.config == paths.config {
        ui::ok(&format!(
            "settings are now in {}",
            tilde(&to.config, &paths.home)
        ));
    } else {
        ui::skip(&format!(
            "settings would be saved to {}",
            tilde(&paths.config, &paths.home)
        ));
    }
    ui::skip(&format!(
        "chezmoi's files are untouched ({}); once `dotfiles doctor` is clean they can go",
        tilde(&paths.legacy_config, &paths.home)
    ));
    Ok(())
}

/// Leftovers from chezmoi on an adopted machine, for `dotfiles doctor`.
pub fn leftovers(paths: &Paths) -> Vec<String> {
    let mut found = Vec::new();
    if paths.legacy_config.exists() {
        found.push(tilde(
            paths.legacy_config.parent().unwrap_or(&paths.legacy_config),
            &paths.home,
        ));
    }
    if paths.source == paths.home.join(LEGACY_SOURCE) {
        // Still the checkout: only the name is from chezmoi, and it works.
    } else if paths.home.join(LEGACY_SOURCE).exists() {
        found.push(format!("~/{LEGACY_SOURCE}"));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const LEGACY: &str = r#"# Chezmoi configuration template
[data]
    name = "A B"
    email = "a@example.com"
    work_email = ""
    github_username = "ab"
    gpg_signing_key = "ABCD"
    machine = "personal"
    is_personal = true
    is_work = false
    work_pack = ""
    use_secrets = false
    install_cortex = false
    packages = ["docker", "obsidian"]
    agents_seeded = true
    pkg_exclude = ""
    is_macos = true
    has_homebrew = true

[git]
    autoCommit = true

[diff]
    command = "nvim"
"#;

    #[test]
    fn converts_a_chezmoi_config() {
        let text = convert(LEGACY, "~/.local/share/chezmoi", Path::new("/h")).unwrap();
        let config = Config::parse(&text).unwrap();
        assert_eq!(
            config.data_str("source").as_deref(),
            Some("~/.local/share/chezmoi")
        );
        assert_eq!(config.data_str("name").as_deref(), Some("A B"));
        assert_eq!(config.machine().as_deref(), Some("personal"));
        assert_eq!(config.packages(), vec!["docker", "obsidian"]);
        assert!(config.has_data("agents_seeded") && !config.has_data("skills_seeded"));
        assert!(config.has_data("packs") && config.pack_specs(Path::new("/h")).is_empty());
        for gone in [
            "is_macos",
            "has_homebrew",
            "is_work",
            "work_pack",
            "git",
            "diff",
            "data",
        ] {
            assert!(
                !config.has_data(gone),
                "{gone} should not carry over:\n{text}"
            );
        }
        assert!(text.find("name =").unwrap() < text.find("packages =").unwrap());
    }

    #[test]
    fn converts_configs_from_before_packs_and_the_catalog() {
        let legacy = "[data]\n name = \"A\"\n is_work = true\n work_pack = \"git@github.com:acme/dev.git\"\n install_cloud = true\n install_fonts = false\n";
        let config = Config::parse(&convert(legacy, "~/x", Path::new("/h")).unwrap()).unwrap();
        assert_eq!(config.machine().as_deref(), Some("work"));
        assert_eq!(
            config.pack_specs(Path::new("/h")),
            vec!["git@github.com:acme/dev.git"]
        );
        assert_eq!(
            config.packages(),
            vec!["docker", "kubernetes", "runpod", "terraform"]
        );
        assert!(!config.has_data("install_cloud"));
        assert_eq!(config.data_bool("install_cortex"), Some(false));
    }

    #[test]
    fn imports_written_files_and_script_names() {
        let dump = json!({
            "entryState": {
                "/h/.zshrc": { "type": "file", "mode": 420, "contentsSHA256": "aa" },
                "/h/.old": { "type": "file", "mode": 420, "contentsSHA256": "bb" },
                "/h/.config": { "type": "dir", "mode": 2147484141u32 },
                "/h/brewfile-install.sh": { "type": "script", "contentsSHA256": "cc" },
            },
            "scriptState": { "dd": { "name": "install-stack.sh", "runAt": "2026-01-01T00:00:00Z" } },
        });
        let managed: BTreeSet<String> = [".zshrc".to_string()].into();
        let mut state = State::default();
        let ran = import(&dump, Path::new("/h"), &managed, &mut state);
        assert_eq!(ran, vec!["brewfile-install.sh", "install-stack.sh"]);
        assert_eq!(state.files.len(), 1);
        assert_eq!(
            state.files[".zshrc"],
            Written {
                sha256: "aa".into(),
                mode: 0o644
            }
        );
    }
}
