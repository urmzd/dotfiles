//! What the engine remembers between runs (~/.local/state/dotfiles/engine.json):
//! the content it last wrote to each file (to tell a local edit from a stale
//! file), which run-once hooks already ran, and the content each on-change
//! hook last ran with. Losing the file is safe: hooks run again, and they
//! are written to be re-run.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Written {
    pub sha256: String,
    pub mode: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ran {
    /// Hook name for run-once hooks; content hash for on-change hooks.
    pub what: String,
    /// Seconds since the Unix epoch.
    pub at: u64,
}

/// The last `dotfiles update`: where the checkout was and where it went.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Update {
    pub from: String,
    pub to: String,
    pub at: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(skip)]
    path: PathBuf,
    /// Target path under $HOME -> what the engine last wrote there.
    #[serde(default)]
    pub files: BTreeMap<String, Written>,
    /// Content hash -> the run-once hook that ran with it.
    #[serde(default)]
    pub once: BTreeMap<String, Ran>,
    /// Hook name -> the content hash it last ran with.
    #[serde(default)]
    pub onchange: BTreeMap<String, Ran>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_update: Option<Update>,
    /// Set when this machine came over from chezmoi: the version that did it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adopted_from_chezmoi: Option<String>,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl State {
    pub fn file(dir: &Path) -> PathBuf {
        dir.join("engine.json")
    }

    /// Missing or unreadable state is an empty one.
    pub fn load(dir: &Path) -> Self {
        let path = Self::file(dir);
        let mut state: State = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        state.path = path;
        state
    }

    pub fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)? + "\n")
            .with_context(|| format!("writing {}", tmp.display()))?;
        std::fs::rename(&tmp, &self.path)
            .with_context(|| format!("replacing {}", self.path.display()))
    }

    pub fn ran_once(&self, hash: &str) -> bool {
        self.once.contains_key(hash)
    }

    pub fn ran_with(&self, name: &str, hash: &str) -> bool {
        self.onchange.get(name).is_some_and(|r| r.what == hash)
    }

    pub fn record_once(&mut self, hash: &str, name: &str) {
        self.once.insert(
            hash.to_string(),
            Ran {
                what: name.to_string(),
                at: now(),
            },
        );
    }

    pub fn record_onchange(&mut self, name: &str, hash: &str) {
        self.onchange.insert(
            name.to_string(),
            Ran {
                what: hash.to_string(),
                at: now(),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_survives_a_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = State::load(dir.path());
        assert!(!State::file(dir.path()).exists() && state.files.is_empty());
        state.record_once("abc", "install.sh");
        state.record_onchange("brew.sh", "def");
        state.files.insert(
            ".zshrc".into(),
            Written {
                sha256: "123".into(),
                mode: 0o644,
            },
        );
        state.save().unwrap();
        let again = State::load(dir.path());
        assert!(again.ran_once("abc") && again.ran_with("brew.sh", "def"));
        assert!(!again.ran_with("brew.sh", "other"));
        assert_eq!(again.files[".zshrc"].mode, 0o644);
    }
}
