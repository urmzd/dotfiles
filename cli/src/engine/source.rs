//! The source tree: which file in the checkout becomes which file under
//! $HOME. A name's prefixes carry what the target needs (see AGENTS.md):
//!
//!   dot_x              -> .x
//!   private_x          -> x, readable by the owner only
//!   executable_x       -> x, executable
//!   empty_x            -> x, kept even when it renders empty
//!   modify_x           -> a script: stdin is the live file, stdout the new one
//!   run_[once_|onchange_](before_|after_)x -> a hook, never written to $HOME
//!   x.tmpl             -> x, rendered as a template first
//!
//! Names starting with `.` are never deployed (repo metadata, `.dotfiles/`).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    Before,
    After,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freq {
    /// Every apply.
    Always,
    /// Once per distinct rendered content.
    Once,
    /// Whenever the rendered content differs from the last successful run.
    OnChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Modify,
    Hook { when: When, freq: Freq },
}

#[derive(Debug, Clone)]
pub struct Entry {
    /// Absolute path in the checkout.
    pub source: PathBuf,
    /// Path under $HOME with `/` separators; for a hook, its name.
    pub target: String,
    pub kind: Kind,
    pub template: bool,
    pub private: bool,
    pub executable: bool,
    pub keep_empty: bool,
}

impl Entry {
    /// Permission bits the target gets.
    pub fn mode(&self) -> u32 {
        let base = if self.executable { 0o755 } else { 0o644 };
        if self.private { base & 0o700 } else { base }
    }
}

#[derive(Debug, Clone)]
pub struct Dir {
    /// Absolute path in the checkout.
    pub source: PathBuf,
    pub target: String,
    pub private: bool,
}

#[derive(Debug, Default)]
pub struct Tree {
    pub dirs: Vec<Dir>,
    /// Files and modify scripts, sorted by target.
    pub files: Vec<Entry>,
    /// Hooks, sorted by name.
    pub hooks: Vec<Entry>,
}

/// Prefixes other dotfile managers define that this engine does not implement. A source
/// name using one stops the run: skipping it would deploy something else.
const UNSUPPORTED: [&str; 7] = [
    "create_",
    "encrypted_",
    "exact_",
    "external_",
    "readonly_",
    "remove_",
    "symlink_",
];

fn unsupported(name: &str, path: &Path) -> Result<()> {
    if let Some(prefix) = UNSUPPORTED.iter().find(|p| name.starts_with(**p)) {
        bail!(
            "{}: the `{prefix}` prefix is not supported (supported: dot_, private_, executable_, empty_, modify_, run_, literal_)",
            path.display()
        );
    }
    Ok(())
}

/// A directory name to (target name, private).
fn parse_dir(name: &str, path: &Path) -> Result<(String, bool)> {
    let mut rest = name;
    let mut private = false;
    loop {
        unsupported(rest, path)?;
        if let Some(r) = rest.strip_prefix("private_") {
            private = true;
            rest = r;
        } else {
            break;
        }
    }
    Ok((plain_name(rest), private))
}

/// `dot_x` -> `.x`; `literal_x` -> `x` with no further parsing.
fn plain_name(rest: &str) -> String {
    if let Some(r) = rest.strip_prefix("literal_") {
        r.to_string()
    } else if let Some(r) = rest.strip_prefix("dot_") {
        format!(".{r}")
    } else {
        rest.to_string()
    }
}

fn parse_file(name: &str, path: &Path, parent: &str) -> Result<Entry> {
    // `x.tmpl.literal` is a plain file that deploys as `x.tmpl`.
    let (stem, template) = match (name.strip_suffix(".literal"), name.strip_suffix(".tmpl")) {
        (Some(s), _) => (s, false),
        (None, Some(s)) => (s, true),
        (None, None) => (name, false),
    };
    let join = |n: &str| {
        if parent.is_empty() {
            n.to_string()
        } else {
            format!("{parent}/{n}")
        }
    };
    let mut entry = Entry {
        source: path.to_path_buf(),
        target: String::new(),
        kind: Kind::File,
        template,
        private: false,
        executable: false,
        keep_empty: false,
    };
    if let Some(mut rest) = stem.strip_prefix("run_") {
        let mut freq = Freq::Always;
        if let Some(r) = rest.strip_prefix("once_") {
            freq = Freq::Once;
            rest = r;
        } else if let Some(r) = rest.strip_prefix("onchange_") {
            freq = Freq::OnChange;
            rest = r;
        }
        let when = if let Some(r) = rest.strip_prefix("before_") {
            rest = r;
            When::Before
        } else if let Some(r) = rest.strip_prefix("after_") {
            rest = r;
            When::After
        } else {
            bail!(
                "{}: a hook says when it runs: run_[once_|onchange_]before_<name> or ..._after_<name>",
                path.display()
            );
        };
        entry.kind = Kind::Hook { when, freq };
        entry.target = join(rest);
        return Ok(entry);
    }
    let mut rest = stem;
    if let Some(r) = rest.strip_prefix("modify_") {
        entry.kind = Kind::Modify;
        rest = r;
    }
    loop {
        unsupported(rest, path)?;
        if let Some(r) = rest.strip_prefix("private_") {
            entry.private = true;
            rest = r;
        } else if let Some(r) = rest.strip_prefix("empty_") {
            entry.keep_empty = true;
            rest = r;
        } else if let Some(r) = rest.strip_prefix("executable_") {
            entry.executable = true;
            rest = r;
        } else {
            break;
        }
    }
    entry.target = join(&plain_name(rest));
    Ok(entry)
}

/// Read the whole checkout. Nothing is rendered or compared yet.
pub fn read(root: &Path) -> Result<Tree> {
    let mut tree = Tree::default();
    walk(root, "", &mut tree)?;
    tree.files.sort_by(|a, b| a.target.cmp(&b.target));
    tree.hooks.sort_by(|a, b| a.target.cmp(&b.target));
    tree.dirs.sort_by(|a, b| a.target.cmp(&b.target));
    for pair in tree.files.windows(2) {
        if pair[0].target == pair[1].target {
            bail!(
                "{} and {} both produce ~/{}",
                pair[0].source.display(),
                pair[1].source.display(),
                pair[0].target
            );
        }
    }
    Ok(tree)
}

fn walk(dir: &Path, parent: &str, tree: &mut Tree) -> Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .collect::<std::io::Result<_>>()
        .with_context(|| format!("reading {}", dir.display()))?;
    entries.sort_by_key(|e| e.file_name());
    for item in entries {
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = item.path();
        // Follow symlinks, as a checkout may link shared files in.
        let meta =
            std::fs::metadata(&path).with_context(|| format!("reading {}", path.display()))?;
        if meta.is_dir() {
            let (target_name, private) = parse_dir(&name, &path)?;
            let target = if parent.is_empty() {
                target_name
            } else {
                format!("{parent}/{target_name}")
            };
            tree.dirs.push(Dir {
                source: path.clone(),
                target: target.clone(),
                private,
            });
            walk(&path, &target, tree)?;
        } else {
            let entry = parse_file(&name, &path, parent)?;
            match entry.kind {
                Kind::Hook { .. } => tree.hooks.push(entry),
                _ => tree.files.push(entry),
            }
        }
    }
    Ok(())
}

/// Prefixes that mean something at the start of a source name.
const KNOWN: [&str; 6] = [
    "dot_",
    "private_",
    "executable_",
    "empty_",
    "modify_",
    "run_",
];

/// The source name for a target name that needs these attributes: the
/// inverse of the parsing above, for `dotfiles add`.
pub fn source_name(target: &str, private: bool, executable: bool) -> String {
    let mut name = String::new();
    if private {
        name.push_str("private_");
    }
    if executable {
        name.push_str("executable_");
    }
    if let Some(rest) = target.strip_prefix('.') {
        name.push_str("dot_");
        name.push_str(rest);
    } else if KNOWN
        .iter()
        .chain(&UNSUPPORTED)
        .chain(&["literal_"])
        .any(|p| target.starts_with(p))
    {
        // A plain name that looks like a prefix must not be parsed as one.
        name.push_str("literal_");
        name.push_str(target);
    } else {
        name.push_str(target);
    }
    if name.ends_with(".tmpl") {
        // Would be rendered as a template; `literal_` only guards the front.
        name.push_str(".literal");
    }
    name
}

/// One ignore or remove pattern over target paths: `*` matches within a
/// path segment, `**` across segments, `?` one character.
pub fn glob_match(pattern: &str, path: &str) -> bool {
    fn go(p: &[u8], s: &[u8]) -> bool {
        match p.first() {
            None => s.is_empty(),
            Some(b'*') if p.get(1) == Some(&b'*') => {
                let rest = if p.get(2) == Some(&b'/') {
                    &p[3..]
                } else {
                    &p[2..]
                };
                (0..=s.len()).any(|i| go(rest, &s[i..]))
            }
            Some(b'*') => {
                let mut i = 0;
                loop {
                    if go(&p[1..], &s[i..]) {
                        return true;
                    }
                    if i == s.len() || s[i] == b'/' {
                        return false;
                    }
                    i += 1;
                }
            }
            Some(b'?') => !s.is_empty() && s[0] != b'/' && go(&p[1..], &s[1..]),
            Some(c) => s.first() == Some(c) && go(&p[1..], &s[1..]),
        }
    }
    go(pattern.as_bytes(), path.as_bytes())
}

/// Patterns from an ignore or remove list: one per line, `#` comments,
/// a trailing `/` allowed.
pub fn parse_patterns(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.trim_end_matches('/').to_string())
        .collect()
}

/// Whether `target` or a directory above it matches any pattern.
pub fn matches_any(patterns: &[String], target: &str) -> bool {
    let mut end = target.len();
    loop {
        let prefix = &target[..end];
        if patterns.iter().any(|p| glob_match(p, prefix)) {
            return true;
        }
        match prefix.rfind('/') {
            Some(i) => end = i,
            None => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> Entry {
        parse_file(name, Path::new(name), "").unwrap()
    }

    #[test]
    fn parses_file_names() {
        let e = file("dot_zshrc.tmpl");
        assert_eq!(
            (e.target.as_str(), e.template, e.mode()),
            (".zshrc", true, 0o644)
        );
        let e = file("private_gpg-agent.conf.tmpl");
        assert_eq!((e.target.as_str(), e.mode()), ("gpg-agent.conf", 0o600));
        let e = file("executable_statusline-command.sh");
        assert_eq!(
            (e.target.as_str(), e.mode()),
            ("statusline-command.sh", 0o755)
        );
        let e = file("modify_private_config.toml.tmpl");
        assert_eq!(
            (e.target.as_str(), e.kind, e.mode()),
            ("config.toml", Kind::Modify, 0o600)
        );
        let e = file("Brewfile.tmpl");
        assert_eq!((e.target.as_str(), e.kind), ("Brewfile", Kind::File));
        let e = file("literal_dot_keep");
        assert_eq!(e.target, "dot_keep");
    }

    #[test]
    fn names_a_source_for_a_target() {
        for (target, private, executable, want) in [
            (".zshrc", false, false, "dot_zshrc"),
            ("config", true, false, "private_config"),
            ("tool", false, true, "executable_tool"),
            (".key", true, true, "private_executable_dot_key"),
            ("run_me", false, false, "literal_run_me"),
            ("dot_x", false, false, "literal_dot_x"),
            ("page.tmpl", false, false, "page.tmpl.literal"),
        ] {
            let name = source_name(target, private, executable);
            assert_eq!(name, want);
            // And it parses back to the same target and attributes.
            let e = file(&name);
            assert_eq!(
                (e.target.as_str(), e.private, e.executable, e.template),
                (target, private, executable, false)
            );
        }
    }

    #[test]
    fn parses_hooks() {
        let e = file("run_onchange_after_z-generate-completions.sh.tmpl");
        assert_eq!(e.target, "z-generate-completions.sh");
        assert_eq!(
            e.kind,
            Kind::Hook {
                when: When::After,
                freq: Freq::OnChange
            }
        );
        let e = file("run_once_before_install-packages-v2.sh.tmpl");
        assert_eq!(
            e.kind,
            Kind::Hook {
                when: When::Before,
                freq: Freq::Once
            }
        );
        let e = file("run_before_install-python.sh.tmpl");
        assert_eq!(
            e.kind,
            Kind::Hook {
                when: When::Before,
                freq: Freq::Always
            }
        );
        assert!(parse_file("run_sometime.sh", Path::new("x"), "").is_err());
    }

    #[test]
    fn rejects_prefixes_it_does_not_implement() {
        assert!(parse_file("symlink_dot_x", Path::new("x"), "").is_err());
        assert!(parse_file("encrypted_private_key", Path::new("x"), "").is_err());
        assert!(parse_dir("exact_dot_config", Path::new("x")).is_err());
    }

    #[test]
    fn parses_dirs() {
        assert_eq!(
            parse_dir("private_dot_ssh", Path::new("x")).unwrap(),
            (".ssh".into(), true)
        );
        assert_eq!(
            parse_dir("private_Application Support", Path::new("x")).unwrap(),
            ("Application Support".into(), true)
        );
    }

    #[test]
    fn reads_a_tree() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("private_dot_ssh")).unwrap();
        std::fs::create_dir_all(root.join(".dotfiles")).unwrap();
        std::fs::write(root.join("private_dot_ssh/config.tmpl"), "").unwrap();
        std::fs::write(root.join("dot_zshrc"), "").unwrap();
        std::fs::write(root.join(".dotfiles/ignore"), "").unwrap();
        std::fs::write(root.join("run_after_sync.sh"), "").unwrap();
        let tree = read(root).unwrap();
        let targets: Vec<&str> = tree.files.iter().map(|e| e.target.as_str()).collect();
        assert_eq!(targets, vec![".ssh/config", ".zshrc"]);
        assert_eq!(tree.hooks.len(), 1);
        assert!(tree.dirs[0].private);
    }

    #[test]
    fn matches_globs_and_parents() {
        assert!(glob_match("*.md", "README.md"));
        assert!(!glob_match("*.md", "docs/README.md"));
        assert!(glob_match("**/*.md", "docs/a/README.md"));
        assert!(glob_match(".config/nvim/undo", ".config/nvim/undo"));
        let patterns = parse_patterns("cli/\n# note\nLibrary  # macOS\n.config/nvim/*.tmp\n");
        assert!(matches_any(&patterns, "cli/src/main.rs"));
        assert!(matches_any(
            &patterns,
            "Library/Application Support/Code/User/settings.json"
        ));
        assert!(matches_any(&patterns, ".config/nvim/x.tmp"));
        assert!(!matches_any(&patterns, "client/x"));
    }
}
