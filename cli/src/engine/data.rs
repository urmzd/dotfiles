//! What every template can read: this machine's config answers, facts
//! detected on the machine, and the resolved packs, catalog, skill packs
//! and theme. One place computes them, for the templates and the CLI alike.
//!
//!   name, email, work_email, github_username, *_signing_key, machine,
//!   use_secrets, install_cortex, packages, pkg_exclude      (config.toml)
//!   os, arch, home, source_dir, is_macos, is_linux, is_wsl,
//!   is_work, is_personal, has_homebrew                      (detected)
//!   packs    [{spec, dir, url, repo_dir, key, trusted}]     (trusted packs, in order)
//!   packs_all  the same for every listed pack, trusted or not
//!   catalog  {package: [...]}   catalog.toml, then each pack's catalog
//!   skills   {hidden, sources, packs}
//!   theme    the machine's theme merged onto the default

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::{Map, Value, json};

use crate::catalog::PACK_COPIES;
use crate::config::{Config, Pack, Paths};
use crate::theme;

/// The platform templates render for. `DOTFILES_OS` and `DOTFILES_ARCH`
/// override detection so CI can render every platform on one runner.
#[derive(Debug, Clone)]
pub struct Platform {
    /// `darwin` or `linux`.
    pub os: String,
    /// `arm64` or `amd64`.
    pub arch: String,
}

impl Platform {
    pub fn detect() -> Self {
        let os = std::env::var("DOTFILES_OS").unwrap_or_else(|_| {
            match std::env::consts::OS {
                "macos" => "darwin",
                other => other,
            }
            .to_string()
        });
        let arch = std::env::var("DOTFILES_ARCH").unwrap_or_else(|_| {
            match std::env::consts::ARCH {
                "aarch64" => "arm64",
                "x86_64" => "amd64",
                other => other,
            }
            .to_string()
        });
        Self { os, arch }
    }
}

/// First match for `name` on PATH, like `command -v`; empty when missing.
pub fn look_path(name: &str) -> String {
    if name.contains('/') {
        return if is_executable(Path::new(name)) {
            name.to_string()
        } else {
            String::new()
        };
    }
    std::env::var_os("PATH")
        .and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(name))
                .find(|p| is_executable(p))
        })
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub fn read_toml(path: &Path) -> Result<Value> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let value: toml::Value =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    serde_json::to_value(value).with_context(|| format!("converting {}", path.display()))
}

fn packages_of(file: &Value) -> Vec<Value> {
    file.get("package")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn str_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
    }
}

/// catalog.toml, then each pack's catalog in pack order. Packs are read from
/// validated copies (written by the CLI and the sync-packs hook once they
/// parse), never the pack's file itself: a broken pack file must not break
/// every apply. A copy only counts while its pack still has a catalog.toml.
/// An id already taken is skipped; `dotfiles pack` reports it.
fn catalog(paths: &Paths, packs: &[Pack]) -> Result<(Vec<Value>, Vec<Value>)> {
    let own = packages_of(&read_toml(&paths.source.join("catalog.toml"))?);
    let mut seen: BTreeSet<String> = own
        .iter()
        .filter_map(|p| p.get("id")?.as_str().map(String::from))
        .collect();
    let mut all = own.clone();
    for pack in packs {
        let copy = paths
            .home
            .join(PACK_COPIES)
            .join(format!("{}.toml", pack.key));
        if !copy.exists() || !pack.dir.join("catalog.toml").exists() {
            continue;
        }
        for package in packages_of(&read_toml(&copy)?) {
            let id = package
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if seen.insert(id) {
                all.push(package);
            }
        }
    }
    Ok((own, all))
}

/// Skill packs (catalog packages with `skills`):
///   hidden:  dotfiles skills (bare names, dot_agents/skills) of packs not
///            selected; the ignore list skips them and the
///            sync-agent-resources hook unlinks any left behind.
///   sources: anycontext sources (owner/repo[@path]) of selected packs.
///   packs:   ids of the selected skill packs.
/// Bare names count only from catalog.toml: a pack cannot hide them.
fn skills(own: &[Value], all: &[Value], selected: &[String], seeded: bool) -> Value {
    let mut selected: Vec<String> = selected.to_vec();
    // A config from before skill packs keeps every pack until the config
    // migration selects them, so an apply never removes them.
    if !seeded {
        for package in own {
            if truthy(package.get("skills")) {
                selected.extend(package.get("id").and_then(Value::as_str).map(String::from));
            }
        }
    }
    let wanted = |package: &Value| {
        let id = package
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        selected.iter().any(|s| s == id) || truthy(package.get("required"))
    };
    let mut hidden = Vec::new();
    for package in own.iter().filter(|p| !wanted(p)) {
        for skill in str_list(package.get("skills")) {
            if !skill.contains('/') && !hidden.contains(&skill) {
                hidden.push(skill);
            }
        }
    }
    let mut sources = Vec::new();
    let mut packs = Vec::new();
    for package in all.iter().filter(|p| wanted(p) && truthy(p.get("skills"))) {
        packs.push(package.get("id").cloned().unwrap_or(Value::Null));
        for skill in str_list(package.get("skills")) {
            if skill.contains('/') && !sources.contains(&skill) {
                sources.push(skill);
            }
        }
    }
    json!({ "hidden": hidden, "sources": sources, "packs": packs })
}

/// Keys every template may read without a default.
const DEFAULTS: [(&str, Value); 12] = [
    ("name", Value::String(String::new())),
    ("email", Value::String(String::new())),
    ("work_email", Value::String(String::new())),
    ("github_username", Value::String(String::new())),
    ("gpg_signing_key", Value::String(String::new())),
    ("ssh_signing_key", Value::String(String::new())),
    ("work_signing_key", Value::String(String::new())),
    ("use_secrets", Value::Bool(false)),
    ("install_cortex", Value::Bool(false)),
    ("pkg_exclude", Value::String(String::new())),
    ("packages", Value::Array(Vec::new())),
    ("machine", Value::Null),
];

/// The template data for this machine.
pub fn build(paths: &Paths, config: &Config, platform: &Platform) -> Result<Value> {
    let mut data: Map<String, Value> = match config.to_json()? {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    for (key, default) in DEFAULTS {
        data.entry(key.to_string()).or_insert(default);
    }
    let machine = config.machine().unwrap_or_else(|| "personal".into());
    let is_work = machine == "work";
    let packs = config.packs(&paths.home);
    let (own, all) = catalog(paths, &packs)?;
    let selected = config.packages();
    let skills = skills(&own, &all, &selected, config.has_data("skills_seeded"));
    let theme = theme::resolved(
        &paths.source,
        &packs,
        &paths.home,
        config.data_str("theme").as_deref(),
    )?;
    // `packs` holds the packs that take effect; `packs_all` every listed
    // one, with `trusted` saying which is which (see `Config::trusts`).
    let owners = config.trusted_owners(&paths.home);
    let describe = |p: &Pack| {
        json!({
            "spec": p.spec,
            "dir": p.dir.to_string_lossy(),
            "url": p.url.clone().unwrap_or_default(),
            "repo_dir": p.repo_dir.as_ref().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default(),
            "key": p.key,
            "trusted": config.trusts(&p.spec, &owners),
        })
    };
    let packs_all: Vec<Value> = config.all_packs(&paths.home).iter().map(describe).collect();
    let packs: Vec<Value> = packs.iter().map(describe).collect();
    let derived = json!({
        "machine": machine,
        "is_work": is_work,
        "is_personal": !is_work,
        "os": platform.os,
        "arch": platform.arch,
        "is_macos": platform.os == "darwin",
        "is_linux": platform.os == "linux",
        "is_wsl": std::env::var("WSL_DISTRO_NAME").is_ok_and(|v| !v.is_empty()),
        "has_homebrew": !look_path("brew").is_empty(),
        "home": paths.home.to_string_lossy(),
        "source_dir": paths.source.to_string_lossy(),
        "packs": packs,
        "packs_all": packs_all,
        "catalog": { "package": all },
        "skills": skills,
        "theme": theme,
    });
    if let Value::Object(derived) = derived {
        data.extend(derived);
    }
    Ok(Value::Object(data))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(id: &str, extra: Value) -> Value {
        let mut p = json!({ "id": id });
        p.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        p
    }

    #[test]
    fn splits_skill_packs() {
        let own = vec![
            pkg(
                "skills-dev",
                json!({ "skills": ["commit", "urmzd/sr@skills"] }),
            ),
            pkg("skills-web", json!({ "skills": ["fastapi"] })),
            pkg(
                "skills-core",
                json!({ "skills": ["dotfiles"], "required": true }),
            ),
            pkg("zig", json!({})),
        ];
        let mut all = own.clone();
        all.push(pkg(
            "acme",
            json!({ "skills": ["acme/skills"], "required": true }),
        ));
        let got = skills(&own, &all, &["skills-dev".to_string()], true);
        assert_eq!(got["hidden"], json!(["fastapi"]));
        assert_eq!(got["sources"], json!(["urmzd/sr@skills", "acme/skills"]));
        assert_eq!(got["packs"], json!(["skills-dev", "skills-core", "acme"]));
        // Before skill packs existed, nothing is hidden.
        let legacy = skills(&own, &all, &[], false);
        assert_eq!(legacy["hidden"], json!([]));
    }

    #[test]
    fn finds_executables_on_path() {
        assert!(!look_path("sh").is_empty());
        assert!(look_path("definitely-not-a-real-binary-xyz").is_empty());
    }
}
