//! The engine that makes $HOME match the checkout: read the source tree,
//! render templates, compare with what is on disk, write what differs, and
//! run the hooks.
//!
//!   checkout (source.rs) --render (render.rs, data.rs)--> desired files
//!   desired vs $HOME ----> changes ----> write (backup first) + hooks
//!   engine.json (state.rs): last written content, hooks already run
//!
//! Nothing here deletes a file it does not manage, and every file it
//! replaces or removes is copied to ~/.local/state/dotfiles/backups first.

pub mod data;
pub mod render;
pub mod source;
pub mod state;

use std::io::{IsTerminal, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::config::{Config, Paths};
use crate::ui;
use data::Platform;
use render::{Renderer, sha256_hex};
use source::{Entry, Freq, Kind, Tree, When};
use state::{State, Written};

/// Source-tree layouts this CLI can apply (`format` in .dotfiles/engine.toml).
/// A checkout asking for a newer one needs a newer CLI: `dotfiles self-update`.
pub const FORMAT: u32 = 1;

/// Engine files in the checkout, never deployed.
pub const META_DIR: &str = ".dotfiles";

/// How many apply runs keep their backups.
const BACKUPS_KEPT: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Create,
    Update,
    /// Content matches; only the permission bits differ.
    Mode,
    Remove,
}

#[derive(Debug, Clone, Serialize)]
pub struct Change {
    /// Path under $HOME.
    pub target: String,
    pub action: Action,
    pub mode: u32,
    /// The file on disk differs from both the desired content and what the
    /// engine last wrote: someone edited it.
    pub edited: bool,
    #[serde(skip)]
    pub desired: Option<Vec<u8>>,
    #[serde(skip)]
    pub current: Option<Vec<u8>>,
    #[serde(skip)]
    is_dir: bool,
}

/// Everything an apply would do.
#[derive(Debug, Default, Serialize)]
pub struct Pending {
    pub changes: Vec<Change>,
    /// Run-once and on-change hooks that have not run with their current content.
    pub hooks: Vec<String>,
    /// Sources that could not be rendered: (target, error).
    pub problems: Vec<(String, String)>,
}

impl Pending {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.hooks.is_empty() && self.problems.is_empty()
    }
}

/// What to do with a file someone edited by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edited {
    /// Leave it and report it (the default without a terminal).
    Keep,
    /// Replace it; the backup keeps the edited version.
    Overwrite,
    /// Ask, showing the diff on request.
    Ask,
}

pub struct Options {
    pub edited: Edited,
    /// Run hooks (false when applying single files).
    pub hooks: bool,
    /// Limit to these targets (paths under $HOME); empty means everything.
    pub only: Vec<String>,
}

impl Options {
    /// Files and hooks. `force` replaces hand-edited files; otherwise `ask`
    /// asks about each one when there is a terminal, and without it (or
    /// without a terminal) they are kept and reported.
    pub fn everything(force: bool, ask: bool) -> Self {
        Self {
            edited: if force {
                Edited::Overwrite
            } else if ask && std::io::stdin().is_terminal() {
                Edited::Ask
            } else {
                Edited::Keep
            },
            hooks: true,
            only: Vec::new(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub written: usize,
    pub kept: Vec<String>,
    pub failed: Vec<String>,
    pub backup: Option<PathBuf>,
}

pub struct Engine {
    pub paths: Paths,
    /// Private folder for rendered scripts while they run; removed on drop.
    scratch: PathBuf,
    renderer: Renderer,
    tree: Tree,
    ignore: Vec<String>,
    remove: Vec<String>,
}

#[derive(serde::Deserialize)]
struct Meta {
    format: u32,
}

/// The source-tree layout a checkout declares, if it is one.
pub fn format_of(source: &Path) -> Result<u32> {
    let file = source.join(META_DIR).join("engine.toml");
    let text = std::fs::read_to_string(&file).with_context(|| {
        format!(
            "{} is not a dotfiles checkout (no {META_DIR}/engine.toml)",
            source.display()
        )
    })?;
    let meta: Meta =
        toml::from_str(&text).with_context(|| format!("parsing {}", file.display()))?;
    Ok(meta.format)
}

/// The process umask, read once: reading it means setting it for a moment,
/// which other threads would see.
fn umask() -> u32 {
    static MASK: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *MASK.get_or_init(|| {
        // SAFETY: umask only swaps a per-process integer; set it straight back.
        unsafe {
            let mask = libc::umask(0);
            libc::umask(mask);
            mask as u32
        }
    })
}

fn mode_of(path: &Path) -> Option<u32> {
    std::fs::metadata(path)
        .ok()
        .map(|m| m.permissions().mode() & 0o777)
}

fn set_mode(path: &Path, mode: u32) -> Result<()> {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .with_context(|| format!("setting permissions on {}", path.display()))
}

/// Start a freshly written script. Another thread that forks at the same
/// moment briefly holds the file open for writing, which makes the kernel
/// refuse to run it ("text file busy"); a short retry gets past that.
fn spawn(cmd: &mut Command) -> std::io::Result<std::process::Child> {
    let mut tries = 0;
    loop {
        match cmd.spawn() {
            Err(e) if e.raw_os_error() == Some(libc::ETXTBSY) && tries < 20 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            other => return other,
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.scratch);
    }
}

impl Engine {
    pub fn load(paths: Paths, config: &Config) -> Result<Self> {
        Self::load_for(paths, config, Platform::detect())
    }

    pub fn load_for(paths: Paths, config: &Config, platform: Platform) -> Result<Self> {
        let format = format_of(&paths.source)?;
        if format > FORMAT {
            bail!(
                "{} needs a newer dotfiles CLI (source format {format}, this CLI reads up to {FORMAT}); run: dotfiles self-update",
                paths.source.display()
            );
        }
        let tree = source::read(&paths.source)?;
        let data = data::build(&paths, config, &platform)?;
        let renderer = Renderer::new(&paths.source, &data)?;
        let meta = paths.source.join(META_DIR);
        let ignore = match std::fs::read_to_string(meta.join("ignore")) {
            Ok(text) => source::parse_patterns(&renderer.render(".dotfiles/ignore", &text)?),
            Err(_) => Vec::new(),
        };
        let remove = std::fs::read_to_string(meta.join("remove"))
            .map(|text| source::parse_patterns(&text))
            .unwrap_or_default();
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let scratch = std::env::temp_dir().join(format!(
            "dotfiles-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        Ok(Self {
            paths,
            scratch,
            renderer,
            tree,
            ignore,
            remove,
        })
    }

    fn ignored(&self, target: &str) -> bool {
        source::matches_any(&self.ignore, target)
    }

    fn wanted(&self, target: &str, only: &[String]) -> bool {
        !self.ignored(target) && (only.is_empty() || only.iter().any(|o| o == target))
    }

    /// The source directory for a target directory, when the checkout has it.
    pub fn source_dir_of(&self, target: &str) -> Option<&Path> {
        self.tree
            .dirs
            .iter()
            .find(|d| d.target == target)
            .map(|d| d.source.as_path())
    }

    /// Whether the ignore list keeps this target out of $HOME.
    pub fn is_ignored(&self, target: &str) -> bool {
        self.ignored(target)
    }

    /// Managed files (not ignored), in target order.
    pub fn files(&self) -> impl Iterator<Item = &Entry> {
        self.tree.files.iter().filter(|e| !self.ignored(&e.target))
    }

    /// Hooks (not ignored), in the order they run within their phase.
    pub fn hooks(&self) -> impl Iterator<Item = &Entry> {
        self.tree.hooks.iter().filter(|e| !self.ignored(&e.target))
    }

    fn read_source(&self, entry: &Entry) -> Result<Vec<u8>> {
        if entry.template {
            Ok(self.renderer.render_file(&entry.source)?.into_bytes())
        } else {
            std::fs::read(&entry.source)
                .with_context(|| format!("reading {}", entry.source.display()))
        }
    }

    /// The bytes a managed file should hold; None when it should not exist
    /// (a template that renders to nothing, or a modify script with no
    /// output and no file to keep).
    pub fn desired(&self, entry: &Entry, current: Option<&[u8]>) -> Result<Option<Vec<u8>>> {
        let rendered = self.read_source(entry)?;
        match entry.kind {
            Kind::File => Ok((!rendered.is_empty() || entry.keep_empty).then_some(rendered)),
            Kind::Modify => {
                let merged = self.run_modify(entry, &rendered, current.unwrap_or_default())?;
                // A modify script that prints nothing has nothing to say:
                // the file stays as it is (and is not created). Never read
                // as "empty the file": a script that lost its tools must
                // not wipe a live config.
                Ok(if merged.is_empty() {
                    current.map(<[u8]>::to_vec)
                } else {
                    Some(merged)
                })
            }
            Kind::Hook { .. } => Ok(Some(rendered)),
        }
    }

    /// A hook's rendered script, or None when it renders to nothing to run.
    pub fn hook_script(&self, entry: &Entry) -> Result<Option<Vec<u8>>> {
        let script = self.read_source(entry)?;
        Ok((!script.trim_ascii().is_empty()).then_some(script))
    }

    fn scratch(&self) -> Result<&Path> {
        let dir = &self.scratch;
        if !dir.is_dir() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
            set_mode(dir, 0o700)?;
        }
        Ok(dir)
    }

    /// Write a script to a private temp file and build the command for it.
    fn script_command(&self, name: &str, script: &[u8]) -> Result<(PathBuf, Command)> {
        let file = self.scratch()?.join(name.replace('/', "-"));
        std::fs::write(&file, script).with_context(|| format!("writing {}", file.display()))?;
        set_mode(&file, 0o700)?;
        let mut cmd = if script.starts_with(b"#!") {
            Command::new(&file)
        } else {
            let mut sh = Command::new("sh");
            sh.arg(&file);
            sh
        };
        cmd.current_dir(&self.paths.home)
            .env("DOTFILES_SOURCE_DIR", &self.paths.source)
            .env("DOTFILES_HOME_DIR", &self.paths.home);
        Ok((file, cmd))
    }

    /// A modify script reads the live file on stdin and prints the new one.
    fn run_modify(&self, entry: &Entry, script: &[u8], current: &[u8]) -> Result<Vec<u8>> {
        let (file, mut cmd) = self.script_command(&format!("modify-{}", entry.target), script)?;
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = spawn(&mut cmd)
            .with_context(|| format!("running the modify script for ~/{}", entry.target))?;
        let mut stdin = child.stdin.take().context("modify script stdin")?;
        let input = current.to_vec();
        // Feed stdin from a thread: the script may print before it has read everything.
        let feeder = std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
        let out = child.wait_with_output()?;
        let _ = feeder.join();
        let _ = std::fs::remove_file(&file);
        if !out.status.success() {
            bail!(
                "modify script for ~/{} failed (exit {}): {}",
                entry.target,
                out.status.code().unwrap_or(1),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(out.stdout)
    }

    /// Compare every managed file with $HOME. Hooks that are due are listed
    /// but not run.
    pub fn pending(&self, only: &[String]) -> Pending {
        let state = State::load(&self.paths.state);
        let mask = umask();
        let mut pending = Pending::default();

        // Private directories that exist too open.
        for dir in self.tree.dirs.iter().filter(|d| d.private) {
            if !self.wanted(&dir.target, only) {
                continue;
            }
            let path = self.paths.home.join(&dir.target);
            if path.is_dir() && mode_of(&path).is_some_and(|m| m & 0o077 != 0) {
                pending.changes.push(Change {
                    target: dir.target.clone(),
                    action: Action::Mode,
                    mode: 0o700,
                    edited: false,
                    desired: None,
                    current: None,
                    is_dir: true,
                });
            }
        }

        for entry in self
            .tree
            .files
            .iter()
            .filter(|e| self.wanted(&e.target, only))
        {
            let path = self.paths.home.join(&entry.target);
            let current = std::fs::read(&path).ok();
            let desired = match self.desired(entry, current.as_deref()) {
                Ok(d) => d,
                Err(e) => {
                    pending
                        .problems
                        .push((entry.target.clone(), format!("{e:#}")));
                    continue;
                }
            };
            let mode = entry.mode() & !mask;
            let action = match (&current, &desired) {
                (None, None) => continue,
                (None, Some(_)) => Action::Create,
                (Some(_), None) => Action::Remove,
                (Some(c), Some(d)) if c != d => Action::Update,
                (Some(_), Some(_)) if mode_of(&path) != Some(mode) => Action::Mode,
                _ => continue,
            };
            // A modify script already merged the live file; nothing to protect.
            let edited = entry.kind == Kind::File
                && matches!(action, Action::Update | Action::Remove)
                && current.as_ref().is_some_and(|c| {
                    state
                        .files
                        .get(&entry.target)
                        .is_some_and(|w| w.sha256 != sha256_hex(c))
                });
            pending.changes.push(Change {
                target: entry.target.clone(),
                action,
                mode,
                edited,
                desired,
                current,
                is_dir: false,
            });
        }

        // Paths the checkout retired.
        if only.is_empty() {
            for target in &self.remove {
                let path = self.paths.home.join(target);
                if path.symlink_metadata().is_ok() {
                    pending.changes.push(Change {
                        target: target.clone(),
                        action: Action::Remove,
                        mode: 0,
                        edited: false,
                        desired: None,
                        current: std::fs::read(&path).ok(),
                        is_dir: path.is_dir(),
                    });
                }
            }
            for hook in self.hooks() {
                let Kind::Hook { freq, .. } = hook.kind else {
                    continue;
                };
                match self.hook_script(hook) {
                    Ok(Some(script)) => {
                        let hash = sha256_hex(&script);
                        let due = match freq {
                            Freq::Always => false,
                            Freq::Once => !state.ran_once(&hash),
                            Freq::OnChange => !state.ran_with(&hook.target, &hash),
                        };
                        if due {
                            pending.hooks.push(hook.target.clone());
                        }
                    }
                    Ok(None) => {}
                    Err(e) => pending
                        .problems
                        .push((hook.target.clone(), format!("{e:#}"))),
                }
            }
        }
        pending
    }

    /// Unified diff of one change, for `dotfiles diff`.
    pub fn diff(&self, change: &Change) -> String {
        let label = format!("~/{}", change.target);
        if change.is_dir || change.action == Action::Mode {
            return format!("{label}: permissions -> {:o}\n", change.mode);
        }
        let old = change.current.as_deref().unwrap_or_default();
        let new = change.desired.as_deref().unwrap_or_default();
        match (std::str::from_utf8(old), std::str::from_utf8(new)) {
            (Ok(old), Ok(new)) => similar::TextDiff::from_lines(old, new)
                .unified_diff()
                .context_radius(3)
                .header(
                    &format!("{label} (on disk)"),
                    &format!("{label} (dotfiles)"),
                )
                .to_string(),
            _ => format!("{label}: binary content differs\n"),
        }
    }

    /// Create the directories above `target`, giving new ones the mode the
    /// source asks for.
    fn make_parents(&self, target: &str) -> Result<()> {
        let mask = umask();
        let mut prefix = String::new();
        let parts: Vec<&str> = target.split('/').collect();
        for part in &parts[..parts.len() - 1] {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(part);
            let path = self.paths.home.join(&prefix);
            if path.is_dir() {
                continue;
            }
            std::fs::create_dir(&path).with_context(|| format!("creating {}", path.display()))?;
            let private = self
                .tree
                .dirs
                .iter()
                .any(|d| d.target == prefix && d.private);
            set_mode(&path, if private { 0o700 } else { 0o755 & !mask })?;
        }
        Ok(())
    }

    fn backup(&self, run: &Path, target: &str) -> Result<()> {
        let from = self.paths.home.join(target);
        let to = run.join(target);
        if let Some(dir) = to.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        if from.is_dir() {
            copy_dir(&from, &to)
        } else {
            std::fs::copy(&from, &to)
                .map(|_| ())
                .with_context(|| format!("backing up {}", from.display()))
        }
    }

    fn write(&self, change: &Change) -> Result<()> {
        let path = self.paths.home.join(&change.target);
        match change.action {
            Action::Mode => set_mode(&path, change.mode),
            Action::Remove => if change.is_dir {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            }
            .with_context(|| format!("removing {}", path.display())),
            Action::Create | Action::Update => {
                self.make_parents(&change.target)?;
                let tmp = path.with_file_name(format!(
                    ".{}.dotfiles-tmp",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ));
                std::fs::write(&tmp, change.desired.as_deref().unwrap_or_default())
                    .with_context(|| format!("writing {}", tmp.display()))?;
                set_mode(&tmp, change.mode)?;
                std::fs::rename(&tmp, &path)
                    .with_context(|| format!("replacing {}", path.display()))
            }
        }
    }

    /// Ask what to do with one hand-edited file.
    fn ask(&self, change: &Change) -> Result<bool> {
        loop {
            let answer = inquire::Select::new(
                &format!("~/{} was edited on this machine", change.target),
                vec![
                    "keep my version",
                    "overwrite (a backup is kept)",
                    "show the diff",
                ],
            )
            .prompt()?;
            match answer {
                "keep my version" => return Ok(false),
                "show the diff" => eprint!("{}", self.diff(change)),
                _ => return Ok(true),
            }
        }
    }

    fn run_hooks(&self, when: When, state: &mut State, report: &mut Report) {
        for hook in self.hooks() {
            let Kind::Hook { when: at, freq } = hook.kind else {
                continue;
            };
            if at != when {
                continue;
            }
            let script = match self.hook_script(hook) {
                Ok(Some(script)) => script,
                Ok(None) => continue,
                Err(e) => {
                    ui::fail(&format!("{}: {e:#}", hook.target));
                    report.failed.push(hook.target.clone());
                    continue;
                }
            };
            let hash = sha256_hex(&script);
            let due = match freq {
                Freq::Always => true,
                Freq::Once => !state.ran_once(&hash),
                Freq::OnChange => !state.ran_with(&hook.target, &hash),
            };
            if !due {
                continue;
            }
            let outcome = self
                .script_command(&hook.target, &script)
                .and_then(|(file, mut cmd)| {
                    let status = spawn(&mut cmd)
                        .and_then(|mut child| child.wait())
                        .with_context(|| format!("running {}", hook.target));
                    let _ = std::fs::remove_file(&file);
                    status
                });
            match outcome {
                Ok(status) if status.success() => {
                    match freq {
                        Freq::Once => state.record_once(&hash, &hook.target),
                        Freq::OnChange => state.record_onchange(&hook.target, &hash),
                        Freq::Always => {}
                    }
                    // Saved per hook: a later failure or Ctrl-C must not forget it.
                    let _ = state.save();
                }
                Ok(status) => {
                    ui::fail(&format!(
                        "{} failed (exit {}); it runs again on the next apply",
                        hook.target,
                        status.code().unwrap_or(1)
                    ));
                    report.failed.push(hook.target.clone());
                }
                Err(e) => {
                    ui::fail(&format!("{e:#}"));
                    report.failed.push(hook.target.clone());
                }
            }
        }
    }

    /// Make $HOME match: before-hooks, files, retired paths, after-hooks.
    /// Keeps going after a failure; the report lists what failed.
    pub fn apply(&self, options: &Options) -> Result<Report> {
        let mut state = State::load(&self.paths.state);
        let mut report = Report::default();
        if options.hooks {
            self.run_hooks(When::Before, &mut state, &mut report);
        }

        // Computed after the before-hooks: they install what modify scripts use.
        let pending = self.pending(&options.only);
        for (target, error) in &pending.problems {
            ui::fail(&format!("~/{target}: {error}"));
            report.failed.push(target.clone());
        }
        let run = self.paths.state.join("backups").join(format!(
            "{}-{}",
            state::now(),
            std::process::id()
        ));
        if !pending.changes.is_empty() {
            ui::section(&format!(
                "Files ({})",
                ui::count(pending.changes.len(), "change")
            ));
        }
        for change in &pending.changes {
            let label = format!("~/{}", change.target);
            if change.edited {
                let overwrite = match options.edited {
                    Edited::Overwrite => true,
                    Edited::Keep => false,
                    Edited::Ask => self.ask(change)?,
                };
                if !overwrite {
                    ui::warn(&format!("{label}: edited on this machine; kept"));
                    ui::hint(&format!(
                        "compare: dotfiles diff {label}   replace: dotfiles apply --force   keep: dotfiles edit {label}"
                    ));
                    report.kept.push(change.target.clone());
                    continue;
                }
            }
            let result = (|| {
                if (change.current.is_some() || change.is_dir) && change.action != Action::Mode {
                    self.backup(&run, &change.target)?;
                    report.backup = Some(run.clone());
                }
                self.write(change)
            })();
            match result {
                Ok(()) => {
                    report.written += 1;
                    let sign = match change.action {
                        Action::Create => '+',
                        Action::Remove => '-',
                        _ => '~',
                    };
                    ui::change(sign, &label);
                }
                Err(e) => {
                    ui::fail(&format!("{label}: {e:#}"));
                    report.failed.push(change.target.clone());
                }
            }
        }

        // Remember what every managed file holds now, so the next run can
        // tell a hand edit from a file that is merely behind.
        let kept: Vec<&String> = report.kept.iter().chain(&report.failed).collect();
        for entry in self
            .tree
            .files
            .iter()
            .filter(|e| self.wanted(&e.target, &options.only))
        {
            if kept.contains(&&entry.target) {
                continue;
            }
            let path = self.paths.home.join(&entry.target);
            match std::fs::read(&path) {
                Ok(bytes) => {
                    state.files.insert(
                        entry.target.clone(),
                        Written {
                            sha256: sha256_hex(&bytes),
                            mode: mode_of(&path).unwrap_or(0),
                        },
                    );
                }
                Err(_) => {
                    state.files.remove(&entry.target);
                }
            }
        }
        state.save()?;
        prune_backups(&self.paths.state.join("backups"));

        if options.hooks {
            self.run_hooks(When::After, &mut state, &mut report);
        }
        state.save()?;
        Ok(report)
    }

    /// Render everything into `out` instead of $HOME: managed files under
    /// `out/home`, hooks under `out/hooks`. Modify scripts are rendered, not
    /// run. For CI and for comparing two checkouts.
    pub fn render_to(&self, out: &Path) -> Result<usize> {
        let mut count = 0;
        let mut put = |rel: PathBuf, bytes: &[u8], mode: u32| -> Result<()> {
            let path = out.join(rel);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
            set_mode(&path, mode)?;
            count += 1;
            Ok(())
        };
        for entry in self.files() {
            let bytes = self.read_source(entry)?;
            match entry.kind {
                Kind::Modify => put(Path::new("modify").join(&entry.target), &bytes, 0o755)?,
                _ if bytes.is_empty() && !entry.keep_empty => {}
                _ => put(Path::new("home").join(&entry.target), &bytes, entry.mode())?,
            }
        }
        for hook in self.hooks() {
            if let Some(script) = self.hook_script(hook)? {
                put(Path::new("hooks").join(&hook.target), &script, 0o755)?;
            }
        }
        Ok(count)
    }

    /// Mark every run-once and on-change hook as already run with its
    /// current content, without running it. For a machine another tool set
    /// up: its hooks already did their work.
    pub fn mark_hooks_done(&self, state: &mut State, names: Option<&[String]>) -> Result<usize> {
        let mut marked = 0;
        for hook in self.hooks() {
            let Kind::Hook { freq, .. } = hook.kind else {
                continue;
            };
            if names.is_some_and(|n| !n.contains(&hook.target)) {
                continue;
            }
            let Some(script) = self.hook_script(hook)? else {
                continue;
            };
            let hash = sha256_hex(&script);
            match freq {
                Freq::Once if !state.ran_once(&hash) => state.record_once(&hash, &hook.target),
                Freq::OnChange if !state.ran_with(&hook.target, &hash) => {
                    state.record_onchange(&hook.target, &hash)
                }
                _ => continue,
            }
            marked += 1;
        }
        Ok(marked)
    }
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    for item in std::fs::read_dir(from).with_context(|| format!("reading {}", from.display()))? {
        let item = item?;
        let dest = to.join(item.file_name());
        if item.file_type()?.is_dir() {
            copy_dir(&item.path(), &dest)?;
        } else {
            std::fs::copy(item.path(), &dest)
                .with_context(|| format!("backing up {}", item.path().display()))?;
        }
    }
    Ok(())
}

/// Keep the newest runs; names start with a timestamp, so they sort by age.
fn prune_backups(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut runs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    runs.sort();
    let extra = runs.len().saturating_sub(BACKUPS_KEPT);
    for old in runs.into_iter().take(extra) {
        let _ = std::fs::remove_dir_all(old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    const CATALOG: &str = "[[package]]\nid = \"docker\"\nname = \"Docker\"\ndescription = \"d\"\ncategory = \"cloud\"\n";
    const THEME: &str = "name = \"cyberdream\"\nghostty = \"cyberdream\"\n[nvim]\nmodule = \"cyberdream\"\n[tmux]\nflavour = \"x\"\n[ui]\npreset = \"default\"\n";

    struct Machine {
        _dir: tempfile::TempDir,
        paths: Paths,
        config: Config,
    }

    impl Machine {
        /// A checkout with one of everything, and an empty $HOME.
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let source = dir.path().join("src");
            let home = dir.path().join("home");
            std::fs::create_dir_all(&home).unwrap();
            let write = |rel: &str, text: &str| {
                let path = source.join(rel);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            };
            write(".dotfiles/engine.toml", "format = 1\n");
            write(
                ".dotfiles/ignore",
                "README.md\ncatalog.toml\nthemes/\n{% if not is_work %}\n.work-only\n{% endif %}\n",
            );
            write(".dotfiles/remove", "# retired\n.retired\n");
            write(".dotfiles/templates/greet.sh", "echo hello {{ name }}\n");
            write("catalog.toml", CATALOG);
            write("themes/cyberdream.toml", THEME);
            write("README.md", "docs\n");
            write("dot_plain", "plain\n");
            write("dot_work-only", "work\n");
            write(
                "dot_greeting.tmpl",
                "{% include \"greet.sh\" %}machine={{ machine }}\n",
            );
            write(
                "dot_empty.tmpl",
                "{% if is_work %}only at work\n{% endif %}",
            );
            write("private_dot_secret/private_key", "k\n");
            write("dot_local/bin/executable_tool", "#!/bin/sh\necho tool\n");
            // Keeps the live lines and makes sure the managed one is there.
            write(
                "modify_dot_merged.tmpl",
                "#!/bin/sh\nlive=\"$(cat)\"\n[ -n \"$live\" ] && printf '%s\\n' \"$live\"\nprintf '%s\\n' \"$live\" | grep -q '^managed={{ name }}$' || echo 'managed={{ name }}'\n",
            );
            write(
                "run_once_before_first.sh.tmpl",
                "#!/bin/sh\necho once >> \"$DOTFILES_HOME_DIR/log\"\n",
            );
            write(
                "run_onchange_after_change.sh.tmpl",
                "#!/bin/sh\n# {{ packages | join(',') }}\necho change >> \"$DOTFILES_HOME_DIR/log\"\n",
            );
            write(
                "run_after_always.sh",
                "#!/bin/sh\necho always >> \"$DOTFILES_HOME_DIR/log\"\n",
            );
            write(
                "run_after_nothing.sh.tmpl",
                "{% if is_work %}echo work{% endif %}\n",
            );
            let paths = Paths {
                state: home.join(".local/state/dotfiles"),
                config: home.join(".config/dotfiles/config.toml"),
                legacy_config: home.join(".config/chezmoi/chezmoi.toml"),
                home,
                source,
            };
            let config = Config::parse_at(
                &paths.config,
                "name = \"Ada\"\nmachine = \"personal\"\npackages = []\n",
            )
            .unwrap();
            Self {
                _dir: dir,
                paths,
                config,
            }
        }

        fn engine(&self) -> Engine {
            Engine::load_for(
                self.paths.clone(),
                &self.config,
                Platform {
                    os: "linux".into(),
                    arch: "amd64".into(),
                },
            )
            .unwrap()
        }

        fn apply(&self, edited: Edited) -> Report {
            self.engine()
                .apply(&Options {
                    edited,
                    hooks: true,
                    only: Vec::new(),
                })
                .unwrap()
        }

        fn read(&self, rel: &str) -> String {
            std::fs::read_to_string(self.paths.home.join(rel)).unwrap_or_default()
        }

        fn log(&self) -> Vec<String> {
            self.read("log").lines().map(String::from).collect()
        }
    }

    #[test]
    fn applies_a_checkout_to_an_empty_home() {
        let m = Machine::new();
        std::fs::write(m.paths.home.join(".merged"), "mine=1\n").unwrap();
        std::fs::write(m.paths.home.join(".retired"), "old\n").unwrap();

        let pending = m.engine().pending(&[]);
        let targets: Vec<&str> = pending.changes.iter().map(|c| c.target.as_str()).collect();
        assert_eq!(
            targets,
            vec![
                ".greeting",
                ".local/bin/tool",
                ".merged",
                ".plain",
                ".secret/key",
                ".retired"
            ]
        );
        assert_eq!(pending.hooks, vec!["change.sh", "first.sh"]);

        let report = m.apply(Edited::Keep);
        assert!(
            report.failed.is_empty() && report.kept.is_empty(),
            "{report:?}"
        );
        assert_eq!(m.read(".plain"), "plain\n");
        assert_eq!(m.read(".greeting"), "echo hello Ada\nmachine=personal\n");
        // A modify script keeps what was there and adds its own.
        assert_eq!(m.read(".merged"), "mine=1\nmanaged=Ada\n");
        // Ignored, rendered-empty and retired paths do not exist.
        for gone in [
            "README.md",
            ".work-only",
            ".empty",
            ".retired",
            "catalog.toml",
        ] {
            assert!(!m.paths.home.join(gone).exists(), "{gone} should not exist");
        }
        assert_eq!(mode_of(&m.paths.home.join(".secret")), Some(0o700));
        assert_eq!(mode_of(&m.paths.home.join(".secret/key")), Some(0o600));
        assert_eq!(
            mode_of(&m.paths.home.join(".local/bin/tool")).map(|m| m & 0o111),
            Some(0o111)
        );
        assert_eq!(m.log(), vec!["once", "always", "change"]);
        // What was replaced or removed is in the backup.
        let backup = report.backup.unwrap();
        assert_eq!(
            std::fs::read_to_string(backup.join(".retired")).unwrap(),
            "old\n"
        );
        assert_eq!(
            std::fs::read_to_string(backup.join(".merged")).unwrap(),
            "mine=1\n"
        );

        // A second apply changes nothing; only the every-apply hook runs.
        assert!(m.engine().pending(&[]).is_empty());
        let again = m.apply(Edited::Keep);
        assert_eq!(again.written, 0);
        assert_eq!(m.log(), vec!["once", "always", "change", "always"]);
    }

    #[test]
    fn a_modify_script_with_no_output_changes_nothing() {
        let m = Machine::new();
        std::fs::write(
            m.paths.source.join("modify_dot_quiet"),
            "#!/bin/sh\ncat >/dev/null\n",
        )
        .unwrap();
        m.apply(Edited::Keep);
        // No file to keep: none is created.
        assert!(!m.paths.home.join(".quiet").exists());
        // A live file is left exactly as it is.
        std::fs::write(m.paths.home.join(".quiet"), "live\n").unwrap();
        assert!(m.engine().pending(&[]).is_empty());
        m.apply(Edited::Keep);
        assert_eq!(m.read(".quiet"), "live\n");
    }

    #[test]
    fn keeps_a_hand_edit_until_forced() {
        let m = Machine::new();
        m.apply(Edited::Keep);
        std::fs::write(m.paths.home.join(".plain"), "my edit\n").unwrap();
        let pending = m.engine().pending(&[]);
        assert_eq!(pending.changes.len(), 1);
        assert!(pending.changes[0].edited);

        let kept = m.apply(Edited::Keep);
        assert_eq!(kept.kept, vec![".plain"]);
        assert_eq!(m.read(".plain"), "my edit\n");
        // Still reported as edited next time: the record was not moved.
        assert!(m.engine().pending(&[]).changes[0].edited);

        let forced = m.apply(Edited::Overwrite);
        assert_eq!(m.read(".plain"), "plain\n");
        let backup = forced.backup.unwrap();
        assert_eq!(
            std::fs::read_to_string(backup.join(".plain")).unwrap(),
            "my edit\n"
        );
    }

    #[test]
    fn a_stale_file_is_updated_without_asking() {
        let m = Machine::new();
        m.apply(Edited::Keep);
        // The checkout moves on; the file on disk is what the engine wrote.
        std::fs::write(m.paths.source.join("dot_plain"), "plain v2\n").unwrap();
        let pending = m.engine().pending(&[]);
        assert!(!pending.changes[0].edited);
        m.apply(Edited::Keep);
        assert_eq!(m.read(".plain"), "plain v2\n");
    }

    #[test]
    fn hooks_rerun_only_when_they_should() {
        let mut m = Machine::new();
        m.apply(Edited::Keep);
        // New data changes the on-change hook's rendered content.
        m.config.set_packages(&["docker".into()]).unwrap();
        assert_eq!(m.engine().pending(&[]).hooks, vec!["change.sh"]);
        m.apply(Edited::Keep);
        assert_eq!(
            m.log(),
            vec!["once", "always", "change", "always", "change"]
        );
    }

    #[test]
    fn a_failed_hook_is_retried() {
        let m = Machine::new();
        std::fs::write(
            m.paths.source.join("run_once_before_first.sh.tmpl"),
            "#!/bin/sh\n[ -f \"$DOTFILES_HOME_DIR/ready\" ] || exit 3\necho once >> \"$DOTFILES_HOME_DIR/log\"\n",
        )
        .unwrap();
        let report = m.apply(Edited::Keep);
        assert_eq!(report.failed, vec!["first.sh"]);
        // Everything else was still applied.
        assert_eq!(m.read(".plain"), "plain\n");
        assert_eq!(m.engine().pending(&[]).hooks, vec!["first.sh"]);
        std::fs::write(m.paths.home.join("ready"), "").unwrap();
        assert!(m.apply(Edited::Keep).failed.is_empty());
        assert_eq!(m.log(), vec!["always", "change", "once", "always"]);
    }

    #[test]
    fn a_broken_template_is_reported_and_the_rest_applies() {
        let m = Machine::new();
        std::fs::write(
            m.paths.source.join("dot_broken.tmpl"),
            "{{ no_such_key }}\n",
        )
        .unwrap();
        let pending = m.engine().pending(&[]);
        assert_eq!(pending.problems.len(), 1);
        assert_eq!(pending.problems[0].0, ".broken");
        let report = m.apply(Edited::Keep);
        assert_eq!(report.failed, vec![".broken"]);
        assert_eq!(m.read(".plain"), "plain\n");
    }

    #[test]
    fn applies_only_the_named_targets() {
        let m = Machine::new();
        let report = m
            .engine()
            .apply(&Options {
                edited: Edited::Keep,
                hooks: false,
                only: vec![".plain".into()],
            })
            .unwrap();
        assert_eq!(report.written, 1);
        assert!(m.paths.home.join(".plain").exists());
        assert!(!m.paths.home.join(".greeting").exists() && m.log().is_empty());
    }

    #[test]
    fn refuses_a_newer_layout() {
        let m = Machine::new();
        std::fs::write(
            m.paths.source.join(".dotfiles/engine.toml"),
            "format = 99\n",
        )
        .unwrap();
        let err = Engine::load(m.paths.clone(), &m.config).err().unwrap();
        assert!(err.to_string().contains("dotfiles self-update"), "{err}");
    }

    #[test]
    fn marks_hooks_done_without_running_them() {
        let m = Machine::new();
        let mut state = State::load(&m.paths.state);
        let engine = m.engine();
        assert_eq!(
            engine
                .mark_hooks_done(&mut state, Some(&["first.sh".to_string()]))
                .unwrap(),
            1
        );
        assert_eq!(engine.mark_hooks_done(&mut state, None).unwrap(), 1);
        state.save().unwrap();
        assert!(m.engine().pending(&[]).hooks.is_empty());
        m.apply(Edited::Keep);
        assert_eq!(m.log(), vec!["always"]);
    }
}
