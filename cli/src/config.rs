//! Where the dotfiles live on this machine, and the machine's own answers
//! (identity, machine type, packs, package selection) in
//! ~/.config/dotfiles/config.toml.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use toml_edit::{Array, DocumentMut, Item, Value};

/// One pack entry; templates see the same values as `packs`:
///   `~/folder` or `/folder`  -> that folder, used in place
///   `<git url>`              -> the repo, cloned to ~/.config/packs/<repo>
///   `<git url>//<folder>`    -> one folder of that repo
#[derive(Debug, Clone, PartialEq)]
pub struct Pack {
    pub spec: String,
    /// The folder whose files are read.
    pub dir: PathBuf,
    /// Git URL to clone, for repo packs.
    pub url: Option<String>,
    /// Where the repo is cloned, for repo packs.
    pub repo_dir: Option<PathBuf>,
    /// File-name-safe id, the validated catalog copy's name.
    pub key: String,
}

/// `owner/repo` or `owner/repo//folder` as a GitHub HTTPS URL; None for
/// anything else.
pub fn github_shorthand(spec: &str) -> Option<String> {
    let (repo, sub) = match spec.split_once("//") {
        Some((repo, sub)) => (repo, Some(sub)),
        None => (spec, None),
    };
    let (owner, name) = repo.split_once('/')?;
    let part = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if !part(owner) || !part(name) {
        return None;
    }
    Some(match sub {
        Some(sub) => format!("https://github.com/{repo}//{sub}"),
        None => format!("https://github.com/{repo}"),
    })
}

/// Signed-in GitHub accounts whose packs are trusted, one per line: the gh
/// user, then its orgs. Written by `dotfiles` and run_after_sync-packs.
pub const OWNERS_FILE: &str = ".local/share/dotfiles/github-owners";

/// The GitHub account (lowercased) that owns a pack repo, for
/// `owner/repo`, https://github.com/..., git@github.com:..., and
/// ssh://git@github.com/... specs; None for other hosts and folders.
pub fn github_owner(spec: &str) -> Option<String> {
    let full = github_shorthand(spec).unwrap_or_else(|| spec.to_string());
    let rest = [
        "https://github.com/",
        "https://www.github.com/",
        "http://github.com/",
        "ssh://git@github.com/",
        "git@github.com:",
    ]
    .iter()
    .find_map(|p| full.strip_prefix(p))?;
    let (owner, _) = rest.split_once('/')?;
    (!owner.is_empty()).then(|| owner.to_lowercase())
}

impl Pack {
    pub fn parse(spec: &str, home: &Path) -> Self {
        let (dir, url, repo_dir) = if let Some(rest) = spec.strip_prefix('~') {
            (home.join(rest.trim_start_matches('/')), None, None)
        } else if spec.starts_with('/') {
            (PathBuf::from(spec), None, None)
        } else {
            // `owner/repo[//folder]` is a GitHub repo over HTTPS.
            let full = github_shorthand(spec);
            let spec_url = full.as_deref().unwrap_or(spec);
            // Split `//folder` off after the scheme's own `://`.
            let scheme_end = spec_url.find("://").map_or(0, |i| i + 3);
            let (scheme, rest) = spec_url.split_at(scheme_end);
            let (repo, sub) = rest.split_once("//").unwrap_or((rest, ""));
            let name = repo.rsplit(['/', ':']).next().unwrap_or(repo);
            let repo_dir = home
                .join(".config/packs")
                .join(name.trim_end_matches(".git"));
            let dir = if sub.is_empty() {
                repo_dir.clone()
            } else {
                repo_dir.join(sub)
            };
            (dir, Some(format!("{scheme}{repo}")), Some(repo_dir))
        };
        // No trailing slash or `.` parts: templates print this path.
        let dir: PathBuf = dir.components().collect();
        let rel = dir.strip_prefix(home).unwrap_or(&dir).to_string_lossy();
        let key = rel
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        Self {
            spec: spec.to_string(),
            dir,
            url,
            repo_dir,
            key,
        }
    }

    /// Short label: the pack folder's name (backend-engineer, acme-setup).
    pub fn name(&self) -> String {
        self.dir
            .file_name()
            .map_or_else(|| self.spec.clone(), |n| n.to_string_lossy().into_owned())
    }
}

/// Resolved locations. Each can be overridden for tests and odd layouts.
#[derive(Debug, Clone)]
pub struct Paths {
    pub home: PathBuf,
    /// The dotfiles checkout: `DOTFILES_SOURCE`, else `source` in the config,
    /// else ~/.dotfiles (or the checkout a chezmoi-era machine already has).
    pub source: PathBuf,
    /// This machine's answers: `DOTFILES_CONFIG`, else
    /// ~/.config/dotfiles/config.toml.
    pub config: PathBuf,
    /// Engine and package state: ~/.local/state/dotfiles.
    pub state: PathBuf,
    /// The config chezmoi used before the dotfiles CLI applied files itself;
    /// read once, by `adopt`, and never written.
    pub legacy_config: PathBuf,
}

/// Where chezmoi kept the checkout; machines set up before v0.41 still do.
pub const LEGACY_SOURCE: &str = ".local/share/chezmoi";

impl Paths {
    pub fn discover() -> Result<Self> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .context("HOME is not set")?;
        let xdg_config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        let config = match std::env::var_os("DOTFILES_CONFIG") {
            Some(file) => PathBuf::from(file),
            None => xdg_config.join("dotfiles/config.toml"),
        };
        let source = match std::env::var_os("DOTFILES_SOURCE") {
            Some(dir) => PathBuf::from(dir),
            None => saved_source(&config, &home).unwrap_or_else(|| default_source(&home)),
        };
        Ok(Self {
            state: home.join(".local/state/dotfiles"),
            legacy_config: xdg_config.join("chezmoi/chezmoi.toml"),
            home,
            source,
            config,
        })
    }
}

/// `source` from the config file, with a leading `~` expanded.
fn saved_source(config: &Path, home: &Path) -> Option<PathBuf> {
    let doc = std::fs::read_to_string(config)
        .ok()?
        .parse::<DocumentMut>()
        .ok()?;
    let source = doc.get("source")?.as_str()?.to_string();
    (!source.is_empty()).then(|| expand_home(&source, home))
}

/// ~/.dotfiles for new machines; the chezmoi-era checkout when only it exists.
pub fn default_source(home: &Path) -> PathBuf {
    let modern = home.join(".dotfiles");
    let legacy = home.join(LEGACY_SOURCE);
    if !modern.exists() && legacy.join(".git").exists() {
        legacy
    } else {
        modern
    }
}

pub fn expand_home(path: &str, home: &Path) -> PathBuf {
    match path.strip_prefix('~') {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(path),
    }
}

/// A path under home written with `~`, for config files and messages.
pub fn tilde(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

/// The machine config, edited in place with formatting and comments kept.
#[derive(Clone)]
pub struct Config {
    path: PathBuf,
    doc: DocumentMut,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| {
            format!(
                "reading {} (run `dotfiles config` to create it)",
                path.display()
            )
        })?;
        let doc = text
            .parse::<DocumentMut>()
            .with_context(|| format!("parsing {}", path.display()))?;
        Ok(Self {
            path: path.to_path_buf(),
            doc,
        })
    }

    /// A config held in memory only (tests).
    #[cfg(test)]
    pub fn parse(text: &str) -> Result<Self> {
        Self::parse_at(Path::new(""), text)
    }

    /// Config text that `save` will write to `path`.
    pub fn parse_at(path: &Path, text: &str) -> Result<Self> {
        Ok(Self {
            path: path.to_path_buf(),
            doc: text.parse::<DocumentMut>()?,
        })
    }

    /// Every key, as JSON: the config half of the template data.
    pub fn to_json(&self) -> Result<serde_json::Value> {
        let value: toml::Value = toml::from_str(&self.doc.to_string())
            .with_context(|| format!("parsing {}", self.path.display()))?;
        Ok(serde_json::to_value(value)?)
    }

    #[cfg(test)]
    pub fn data_bool(&self, key: &str) -> Option<bool> {
        self.doc.get(key)?.as_bool()
    }

    /// Whether the config has `key` at all, whatever its value.
    pub fn has_data(&self, key: &str) -> bool {
        self.doc.get(key).is_some()
    }

    pub fn set_data_bool(&mut self, key: &str, val: bool) -> Result<()> {
        let data = self.doc.as_table_mut();
        match data.get_mut(key) {
            Some(item) => *item = Item::Value(Value::from(val)),
            None => {
                data.insert(key, Item::Value(Value::from(val)));
            }
        }
        Ok(())
    }

    /// Selected package ids. Missing key means nothing selected yet.
    pub fn packages(&self) -> Vec<String> {
        self.data_list("packages")
    }

    /// A list of strings; empty when missing.
    pub fn data_list(&self, key: &str) -> Vec<String> {
        self.doc
            .get(key)
            .and_then(Item::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Pack entries as written in the config. Configs from before the list
    /// keep working: a `work_pack` string is a one-pack list, and a hand-made
    /// ~/.config/work on a work machine with neither set is the pack.
    pub fn pack_specs(&self, home: &Path) -> Vec<String> {
        if self.has_data("packs") {
            return self.data_list("packs");
        }
        if let Some(legacy) = self.data_str("work_pack") {
            return vec![legacy];
        }
        if self.machine().as_deref() == Some("work") && home.join(".config/work").is_dir() {
            return vec!["~/.config/work".into()];
        }
        Vec::new()
    }

    /// Every pack in the list, trusted or not.
    pub fn all_packs(&self, home: &Path) -> Vec<Pack> {
        self.pack_specs(home)
            .iter()
            .map(|s| Pack::parse(s, home))
            .collect()
    }

    /// The packs that take effect: the trusted ones (see `trusts`).
    pub fn packs(&self, home: &Path) -> Vec<Pack> {
        let owners = self.trusted_owners(home);
        self.all_packs(home)
            .into_iter()
            .filter(|p| self.trusts(&p.spec, &owners))
            .collect()
    }

    /// GitHub accounts whose packs are trusted: `github_username` plus the
    /// accounts in `OWNERS_FILE` (the signed-in gh user and its orgs),
    /// lowercased.
    pub fn trusted_owners(&self, home: &Path) -> Vec<String> {
        let file = std::fs::read_to_string(home.join(OWNERS_FILE)).unwrap_or_default();
        self.data_str("github_username")
            .into_iter()
            .chain(file.lines().map(str::to_string))
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .fold(Vec::new(), |mut acc, s| {
                if !acc.contains(&s) {
                    acc.push(s);
                }
                acc
            })
    }

    /// Whether a pack takes effect. Local folders do; so do GitHub repos
    /// owned by one of `owners`, and specs in `allowed_packs` (added with
    /// --allow-dangerous). A config from before `allowed_packs` trusts
    /// every pack it already lists.
    pub fn trusts(&self, spec: &str, owners: &[String]) -> bool {
        if spec.starts_with('~') || spec.starts_with('/') {
            return true;
        }
        let allowed = if self.has_data("allowed_packs") {
            self.data_list("allowed_packs")
        } else {
            self.pack_specs(Path::new(""))
        };
        if allowed.iter().any(|a| a == spec) {
            return true;
        }
        github_owner(spec).is_some_and(|o| owners.contains(&o))
    }

    /// Replace the pack list, keeping its order.
    pub fn set_packs(&mut self, specs: &[String]) -> Result<()> {
        self.set_data_list("packs", specs)
    }

    pub fn machine(&self) -> Option<String> {
        self.data_str("machine")
    }

    /// A string; None when missing or empty.
    pub fn data_str(&self, key: &str) -> Option<String> {
        self.doc
            .get(key)?
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from)
    }

    /// Set a string, keeping the line's existing formatting and
    /// trailing comment.
    pub fn set_data_str(&mut self, key: &str, val: &str) -> Result<()> {
        let data = self.doc.as_table_mut();
        let mut new = Value::from(val);
        match data.get_mut(key) {
            Some(item) => {
                if let Some(old) = item.as_value() {
                    *new.decor_mut() = old.decor().clone();
                }
                *item = Item::Value(new);
            }
            None => {
                data.insert(key, Item::Value(new));
            }
        }
        Ok(())
    }

    /// Replace the selection, sorted and de-duplicated.
    pub fn set_packages(&mut self, ids: &[String]) -> Result<()> {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        self.set_data_list("packages", &ids)
    }

    /// Set a list of strings, in the given order.
    pub fn set_data_list(&mut self, key: &str, items: &[String]) -> Result<()> {
        let data = self.doc.as_table_mut();
        let array: Array = items.iter().map(String::as_str).collect();
        match data.get_mut(key) {
            Some(item) => *item = Item::Value(Value::Array(array)),
            None => {
                data.insert(key, Item::Value(Value::Array(array)));
            }
        }
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let tmp = self.path.with_extension("toml.dotfiles-tmp");
        std::fs::write(&tmp, self.doc.to_string())
            .with_context(|| format!("writing {}", tmp.display()))?;
        std::fs::rename(&tmp, &self.path)
            .with_context(|| format!("replacing {}", self.path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"# dotfiles machine config
name = "A"
machine = "work"
# Optional packages
packages = ["docker", "obsidian"]
pkg_exclude = ""
agents_seeded = true
"#;

    #[test]
    fn trusts_own_and_org_packs_only() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".local/share/dotfiles")).unwrap();
        std::fs::write(home.path().join(OWNERS_FILE), "me\nAcmeCorp\n").unwrap();
        let config = Config::parse(
            "github_username = \"Me\"\npacks = [\"me/p\", \"acmecorp/dev//base\", \"stranger/p\", \"~/mine\", \"git@gitlab.com:acme/x.git\", \"bob/ok\"]\nallowed_packs = [\"bob/ok\"]\n",
        )
        .unwrap();
        let owners = config.trusted_owners(home.path());
        assert_eq!(owners, vec!["me", "acmecorp"]);
        let kept: Vec<String> = config
            .packs(home.path())
            .into_iter()
            .map(|p| p.spec)
            .collect();
        assert_eq!(kept, vec!["me/p", "acmecorp/dev//base", "~/mine", "bob/ok"]);
        // A config from before allowed_packs keeps every pack it lists.
        let legacy = Config::parse("packs = [\"stranger/p\"]\n").unwrap();
        assert_eq!(legacy.packs(home.path()).len(), 1);
        // ...but not a new one.
        assert!(!legacy.trusts("stranger/other", &owners));
    }

    fn write(text: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, text).unwrap();
        (dir, path)
    }

    #[test]
    fn parses_pack_specs_like_the_template() {
        let home = Path::new("/h");
        let p = Pack::parse(
            "git@github.com:acme/dev-setup.git//teams/backend-engineer",
            home,
        );
        assert_eq!(p.url.as_deref(), Some("git@github.com:acme/dev-setup.git"));
        assert_eq!(
            p.repo_dir,
            Some(PathBuf::from("/h/.config/packs/dev-setup"))
        );
        assert_eq!(
            p.dir,
            PathBuf::from("/h/.config/packs/dev-setup/teams/backend-engineer")
        );
        assert_eq!(p.key, "config-packs-dev-setup-teams-backend-engineer");
        assert_eq!(p.name(), "backend-engineer");
        let p = Pack::parse("https://github.com/acme/dev-setup.git", home);
        assert_eq!(
            p.url.as_deref(),
            Some("https://github.com/acme/dev-setup.git")
        );
        assert_eq!(p.dir, PathBuf::from("/h/.config/packs/dev-setup"));
        // owner/repo[//folder] is GitHub over HTTPS.
        let p = Pack::parse("acme/dev-setup//base", home);
        assert_eq!(p.url.as_deref(), Some("https://github.com/acme/dev-setup"));
        assert_eq!(p.dir, PathBuf::from("/h/.config/packs/dev-setup/base"));
        assert_eq!(github_shorthand("git@github.com:acme/x.git"), None);
        assert_eq!(github_shorthand("https://github.com/acme/x"), None);
        assert_eq!(github_shorthand("//base"), None);
        for (spec, owner) in [
            ("Acme/x//base", Some("acme")),
            ("git@github.com:Acme/x.git", Some("acme")),
            ("ssh://git@github.com/acme/x.git//a", Some("acme")),
            ("https://github.com/acme/x", Some("acme")),
            ("git@gitlab.com:acme/x.git", None),
            ("~/x", None),
        ] {
            assert_eq!(github_owner(spec).as_deref(), owner, "{spec}");
        }
        let p = Pack::parse("~/my-overrides", home);
        assert_eq!(
            (p.dir, p.url, p.key),
            (
                PathBuf::from("/h/my-overrides"),
                None,
                "my-overrides".into()
            )
        );
    }

    #[test]
    fn reads_selection_and_machine() {
        let (_d, path) = write(CONFIG);
        let cfg = Config::load(&path).unwrap();
        assert_eq!(cfg.packages(), vec!["docker", "obsidian"]);
        assert_eq!(cfg.machine().as_deref(), Some("work"));
    }

    #[test]
    fn rewrites_only_the_selection() {
        let (_d, path) = write(CONFIG);
        let mut cfg = Config::load(&path).unwrap();
        cfg.set_packages(&["twg".into(), "acli".into(), "acli".into()])
            .unwrap();
        cfg.save().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(r#"packages = ["acli", "twg"]"#), "{text}");
        assert!(text.contains("# Optional packages") && text.contains("agents_seeded = true"));
        assert_eq!(Config::load(&path).unwrap().packages(), vec!["acli", "twg"]);
    }

    #[test]
    fn sets_strings_keeping_format() {
        let (_d, path) = write(CONFIG);
        let mut cfg = Config::load(&path).unwrap();
        assert_eq!(cfg.data_str("name").as_deref(), Some("A"));
        assert_eq!(cfg.data_str("missing"), None);
        cfg.set_data_str("name", "B").unwrap();
        cfg.set_data_str("work_signing_key", "ABC123").unwrap();
        cfg.save().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("name = \"B\""), "{text}");
        let cfg = Config::load(&path).unwrap();
        assert_eq!(cfg.data_str("work_signing_key").as_deref(), Some("ABC123"));
        assert_eq!(cfg.packages(), vec!["docker", "obsidian"]);
    }

    #[test]
    fn inserts_missing_key() {
        let (_d, path) = write("name = \"A\"\n");
        let mut cfg = Config::load(&path).unwrap();
        assert!(cfg.packages().is_empty());
        cfg.set_packages(&["notion".into()]).unwrap();
        cfg.save().unwrap();
        assert_eq!(Config::load(&path).unwrap().packages(), vec!["notion"]);
    }
}
