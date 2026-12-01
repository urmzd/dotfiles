//! The binary, end to end, in a throwaway $HOME with a small checkout:
//! first setup, apply, update from a remote, and the move from chezmoi.
//! PATH holds only the system tools, so nothing here can install software.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CATALOG: &str = r#"[[bundle]]
id = "cloud"
name = "Cloud"
description = "d"
packages = []
presets = ["standard"]

[[package]]
id = "notes"
name = "Notes"
description = "d"
category = "apps"
check = "true"
"#;

const THEME: &str = "name = \"cyberdream\"\nghostty = \"cyberdream\"\n[nvim]\nmodule = \"cyberdream\"\n[tmux]\nflavour = \"x\"\n[ui]\npreset = \"default\"\n";

struct Sandbox {
    _dir: tempfile::TempDir,
    home: PathBuf,
    bin: PathBuf,
}

/// git that ignores the developer's own config (signing, hooks, aliases).
fn plain_git() -> Command {
    let mut git = Command::new("git");
    git.env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1");
    git
}

fn git(dir: &Path, args: &[&str]) {
    let out = plain_git()
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A checkout with one of everything the engine handles.
fn fill_checkout(root: &Path) {
    write(root, ".dotfiles/engine.toml", "format = 1\n");
    write(root, ".dotfiles/ignore", "catalog.toml\nthemes\n");
    write(root, ".dotfiles/remove", ".retired\n");
    write(
        root,
        ".dotfiles/templates/hello.sh",
        "echo hello {{ name }}\n",
    );
    write(root, "catalog.toml", CATALOG);
    write(root, "themes/cyberdream.toml", THEME);
    write(root, "dot_plain", "v1\n");
    write(
        root,
        "dot_greeting.tmpl",
        "{% include \"hello.sh\" %}machine={{ machine }} packs={{ packs | length }}\n",
    );
    write(root, "private_dot_secret/private_key", "k\n");
    write(
        root,
        "run_once_before_setup.sh.tmpl",
        "#!/bin/sh\necho once >> \"$DOTFILES_HOME_DIR/log\"\n",
    );
    write(
        root,
        "run_after_sync.sh",
        "#!/bin/sh\necho always >> \"$DOTFILES_HOME_DIR/log\"\n",
    );
}

impl Sandbox {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        // Canonical: macOS temp paths are symlinks, and paths are compared.
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("home");
        let bin = root.join("bin");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        Self {
            _dir: dir,
            home,
            bin,
        }
    }

    /// A bare "remote" and a clone of it at `rel` under $HOME.
    fn clone_checkout(&self, rel: &str) -> (PathBuf, PathBuf) {
        let remote = self.home.parent().unwrap().join("remote.git");
        let seed = self.home.parent().unwrap().join("seed");
        std::fs::create_dir_all(&seed).unwrap();
        git(&seed, &["init", "-q", "-b", "main"]);
        fill_checkout(&seed);
        git(&seed, &["add", "-A"]);
        git(&seed, &["commit", "-q", "-m", "first"]);
        let out = plain_git()
            .args(["clone", "-q", "--bare"])
            .arg(&seed)
            .arg(&remote)
            .output()
            .unwrap();
        assert!(out.status.success());
        git(
            &seed,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        let checkout = self.home.join(rel);
        std::fs::create_dir_all(checkout.parent().unwrap()).unwrap();
        let out = plain_git()
            .args(["clone", "-q"])
            .arg(&remote)
            .arg(&checkout)
            .output()
            .unwrap();
        assert!(out.status.success());
        (seed, checkout)
    }

    fn dotfiles(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_dotfiles"))
            .args(args)
            .env_clear()
            .env("HOME", &self.home)
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", self.bin.display()),
            )
            .env("NO_COLOR", "1")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap()
    }

    /// Run and require success (exit 0, or 2 for "nothing to do").
    fn ok(&self, args: &[&str]) -> String {
        let out = self.dotfiles(args);
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            matches!(out.status.code(), Some(0 | 2)),
            "dotfiles {args:?} failed:\n{text}"
        );
        text
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.home.join(rel)).unwrap_or_default()
    }

    fn setup(&self) {
        self.ok(&[
            "config",
            "--defaults",
            "--no-apply",
            "--set",
            "name=Ada",
            "--set",
            "email=ada@example.com",
            "--set",
            "github_username=ada",
            "--set",
            "package_preset=minimal",
            "--set",
            "agents=",
        ]);
    }
}

#[test]
fn first_setup_then_apply_then_nothing_to_do() {
    let sb = Sandbox::new();
    sb.clone_checkout(".dotfiles");
    sb.setup();
    let config = sb.read(".config/dotfiles/config.toml");
    assert!(config.contains("source = \"~/.dotfiles\""), "{config}");
    assert!(
        config.starts_with("# This machine's dotfiles settings"),
        "{config}"
    );
    assert!(config.contains("name = \"Ada\"") && config.contains("machine = \"personal\""));

    let plan = sb.ok(&["plan"]);
    assert!(
        plan.contains("~/.plain") && plan.contains("setup.sh"),
        "{plan}"
    );

    sb.ok(&["apply", "--yes"]);
    assert_eq!(sb.read(".plain"), "v1\n");
    assert_eq!(
        sb.read(".greeting"),
        "echo hello Ada\nmachine=personal packs=0\n"
    );
    assert_eq!(sb.read("log"), "once\nalways\n");

    // Converged: exit 2, and a plain apply runs no hooks.
    assert_eq!(sb.dotfiles(&["plan"]).status.code(), Some(2));
    assert_eq!(sb.dotfiles(&["apply", "--yes"]).status.code(), Some(2));
    assert_eq!(sb.read("log"), "once\nalways\n");
    // --hooks runs the every-apply hook again, and only that one.
    sb.ok(&["apply", "--yes", "--hooks"]);
    assert_eq!(sb.read("log"), "once\nalways\nalways\n");
}

#[test]
fn no_hooks_writes_files_only() {
    let sb = Sandbox::new();
    sb.clone_checkout(".dotfiles");
    sb.setup();
    let out = sb.ok(&["apply", "--yes", "--no-hooks"]);
    assert_eq!(sb.read(".plain"), "v1\n");
    assert_eq!(sb.read("log"), "", "{out}");
    // The hook is still due afterwards.
    assert!(sb.ok(&["plan"]).contains("setup.sh"));
}

#[test]
fn update_pulls_applies_and_records_the_move() {
    let sb = Sandbox::new();
    let (seed, checkout) = sb.clone_checkout(".dotfiles");
    sb.setup();
    sb.ok(&["apply", "--yes"]);

    // A new commit lands on the remote.
    write(&seed, "dot_plain", "v2\n");
    write(&seed, "dot_new", "new\n");
    git(&seed, &["commit", "-q", "-am", "second"]);
    git(&seed, &["add", "-A"]);
    git(&seed, &["commit", "-q", "-m", "third"]);
    git(&seed, &["push", "-q", "origin", "main"]);

    // `--resume` is what the CLI passes itself after a self-update; it skips
    // the release download.
    let out = sb.ok(&["update", "--resume"]);
    assert_eq!(sb.read(".plain"), "v2\n", "{out}");
    assert_eq!(sb.read(".new"), "new\n");
    // The replaced file is in the backup.
    let backups = sb.home.join(".local/state/dotfiles/backups");
    let run = std::fs::read_dir(&backups)
        .unwrap()
        .flatten()
        .last()
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(run.path().join(".plain")).unwrap(),
        "v1\n"
    );
    let status = sb.ok(&["--format", "json", "status"]);
    let json: serde_json::Value =
        serde_json::from_str(&status[status.find('{').unwrap()..=status.rfind('}').unwrap()])
            .unwrap();
    assert_eq!(json["last_update"]["to"], json["commit"], "{status}");
    assert_ne!(json["last_update"]["from"], json["last_update"]["to"]);

    // Roll the checkout back and apply: the old file content returns.
    let from = json["last_update"]["from"].as_str().unwrap();
    git(&checkout, &["reset", "-q", "--hard", from]);
    sb.ok(&["apply", "--yes"]);
    assert_eq!(sb.read(".plain"), "v1\n");
}

#[test]
fn a_checkout_that_needs_a_newer_cli_is_not_applied() {
    let sb = Sandbox::new();
    let (seed, _) = sb.clone_checkout(".dotfiles");
    sb.setup();
    sb.ok(&["apply", "--yes"]);
    write(&seed, ".dotfiles/engine.toml", "format = 99\n");
    write(&seed, "dot_plain", "from the future\n");
    git(&seed, &["commit", "-q", "-am", "newer layout"]);
    git(&seed, &["push", "-q", "origin", "main"]);

    let out = sb.dotfiles(&["update", "--resume"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("needs a newer dotfiles CLI"), "{err}");
    assert_eq!(sb.read(".plain"), "v1\n");
}

const CHEZMOI_CONFIG: &str = r#"[data]
    name = "Ada"
    email = "ada@example.com"
    work_email = ""
    github_username = "ada"
    gpg_signing_key = ""
    ssh_signing_key = ""
    work_signing_key = ""
    machine = "personal"
    is_personal = true
    is_work = false
    packs = []
    theme = ""
    use_secrets = false
    install_cortex = false
    packages = []
    agents_seeded = true
    skills_seeded = true
    pkg_exclude = ""
    is_macos = true
    has_homebrew = true

[git]
    autoCommit = true
"#;

fn sha256(text: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A machine chezmoi set up: its config, its checkout location, deployed
/// files, and a `chezmoi` on PATH that reports what it wrote and ran.
fn chezmoi_machine(sb: &Sandbox) {
    sb.clone_checkout(".local/share/chezmoi");
    write(&sb.home, ".config/chezmoi/chezmoi.toml", CHEZMOI_CONFIG);
    write(&sb.home, ".config/chezmoi/chezmoistate.boltdb", "");
    // What chezmoi deployed: .plain as written, .greeting since hand-edited.
    write(&sb.home, ".plain", "v0 from chezmoi\n");
    write(&sb.home, ".greeting", "my own greeting\n");
    write(&sb.home, ".retired", "old\n");
    let home = sb.home.display();
    // chezmoi's record: .plain as it is on disk, .greeting with other content.
    let dump = format!(
        r#"{{"entryState":{{
            "{home}/.plain":{{"type":"file","mode":420,"contentsSHA256":"{plain}"}},
            "{home}/.greeting":{{"type":"file","mode":420,"contentsSHA256":"{other}"}},
            "{home}/setup.sh":{{"type":"script","contentsSHA256":"{other}"}}}},
          "scriptState":{{"{other}":{{"name":"setup.sh","runAt":"2026-01-01T00:00:00Z"}}}}}}"#,
        plain = sha256("v0 from chezmoi\n"),
        other = "0000000000000000000000000000000000000000000000000000000000000000",
    );
    write(&sb.home, "chezmoi-dump.json", &dump);
    write(
        &sb.bin,
        "chezmoi",
        "#!/bin/sh\ncase \"$*\" in *'state dump'*) cat \"$HOME/chezmoi-dump.json\" ;; *) exit 1 ;; esac\n",
    );
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(
        sb.bin.join("chezmoi"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
}

#[test]
fn a_chezmoi_machine_previews_then_moves_over() {
    let sb = Sandbox::new();
    chezmoi_machine(&sb);
    let config = sb.home.join(".config/dotfiles/config.toml");

    // The preview shows the move and the plan, and saves nothing.
    let preview = sb.ok(&["--dry-run", "plan"]);
    assert!(
        preview.contains("Moving this machine from chezmoi"),
        "{preview}"
    );
    assert!(preview.contains("only previewed"), "{preview}");
    assert!(!config.exists());
    assert!(!sb.home.join(".local/state/dotfiles/engine.json").exists());

    // The real move: files only.
    let out = sb.ok(&["apply", "--yes", "--no-hooks"]);
    let text = std::fs::read_to_string(&config).unwrap();
    assert!(
        text.contains("source = \"~/.local/share/chezmoi\""),
        "{text}"
    );
    assert!(
        text.contains("name = \"Ada\"") && !text.contains("is_macos") && !text.contains("[data]")
    );
    // A file chezmoi wrote and nobody touched is updated...
    assert_eq!(sb.read(".plain"), "v1\n", "{out}");
    // ...a hand-edited one is kept and reported...
    assert_eq!(sb.read(".greeting"), "my own greeting\n");
    assert!(
        out.contains("~/.greeting: edited on this machine; kept"),
        "{out}"
    );
    // ...and a retired path is removed, with a backup.
    assert!(!sb.home.join(".retired").exists());
    // The hook chezmoi already ran does not run again; chezmoi's files stay.
    let plan = sb.ok(&["plan"]);
    assert!(!plan.contains("setup.sh"), "{plan}");
    assert!(plan.contains("~/.greeting"), "{plan}");
    assert_eq!(sb.read(".config/chezmoi/chezmoi.toml"), CHEZMOI_CONFIG);
    sb.ok(&["apply", "--yes", "--hooks"]);
    assert_eq!(sb.read("log"), "always\n");

    // Forcing replaces the hand edit and keeps a copy.
    sb.ok(&["apply", "--yes", "--force"]);
    assert_eq!(
        sb.read(".greeting"),
        "echo hello Ada\nmachine=personal packs=0\n"
    );
    assert_eq!(sb.dotfiles(&["plan"]).status.code(), Some(2));
}

#[test]
fn an_old_layout_checkout_asks_for_a_pull_and_changes_nothing() {
    let sb = Sandbox::new();
    chezmoi_machine(&sb);
    // Before the pull: the checkout is still what chezmoi applied.
    std::fs::remove_dir_all(sb.home.join(".local/share/chezmoi/.dotfiles")).unwrap();
    let out = sb.dotfiles(&["plan"]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("still in the chezmoi layout"), "{err}");
    assert!(!sb.home.join(".config/dotfiles/config.toml").exists());
    assert_eq!(sb.read(".plain"), "v0 from chezmoi\n");
}
