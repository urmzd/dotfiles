mod adopt;
mod catalog;
mod commands;
mod config;
mod doctor;
mod engine;
mod identity;
mod init;
mod migrate;
mod state;
mod theme;
mod tidy;
mod ui;

use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// Manage urmzd/dotfiles: pick optional packages, run their setup, apply, update.
#[derive(Parser)]
#[command(name = "dotfiles", version, about, propagate_version = true)]
struct Cli {
    /// Output format for commands that emit data
    #[arg(long, global = true, default_value = "human", value_enum)]
    format: Format,

    /// Show what would change without writing or applying
    #[arg(long, global = true)]
    dry_run: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    Human,
    Json,
}

#[derive(Subcommand)]
enum Command {
    /// Optional packages: pick (default), add, remove, list, setup, update
    #[command(visible_aliases = ["packages", "pkg"])]
    Package {
        #[command(subcommand)]
        action: Option<PackageCmd>,
        /// Picker only: save the selection without applying
        #[arg(long)]
        no_apply: bool,
    },
    /// Packs (company, team, personal overlays): list, add, remove
    Pack {
        #[command(subcommand)]
        action: Option<PackCmd>,
    },
    /// Color theme for Ghostty, Neovim, tmux, and dotfiles output: list, set
    Theme {
        #[command(subcommand)]
        action: Option<ThemeCmd>,
    },
    /// GitHub identity: gh sign-in, SSH and GPG keys, signed test commit
    Identity {
        /// GitHub account this machine pushes as; saved as github_username
        #[arg(long)]
        account: Option<String>,
    },
    /// Make the machine match the desired state: migrations, files, hooks, packages
    Apply {
        /// Skip the confirmation
        #[arg(short, long)]
        yes: bool,
        /// Also uninstall packages deselected since this CLI installed them
        #[arg(long)]
        prune: bool,
        /// Take in listed packs not from you or your GitHub orgs (they run code)
        #[arg(long)]
        allow_dangerous: bool,
        /// Replace files edited on this machine (the edited version is backed up)
        #[arg(long)]
        force: bool,
        /// Run the every-apply hooks even when nothing else is pending
        #[arg(long, conflicts_with = "no_hooks")]
        hooks: bool,
        /// Write the files only: run no hooks and install no packages
        #[arg(long)]
        no_hooks: bool,
    },
    /// Compare desired and installed state: files, packages, migrations
    Plan {
        /// Include uninstalls of deselected packages
        #[arg(long)]
        prune: bool,
    },
    /// Show pending file changes in full
    Diff {
        /// Limit to these files (~/.zshrc)
        targets: Vec<String>,
    },
    /// Ask the setup questions that have no saved answer, then apply
    Config {
        /// Take the default for every question instead of asking
        #[arg(long)]
        defaults: bool,
        /// Answer one question up front: --set machine=work (repeatable)
        #[arg(long, value_name = "KEY=VALUE")]
        set: Vec<String>,
        /// Save the answers without applying
        #[arg(long)]
        no_apply: bool,
    },
    /// List the managed files (paths under $HOME)
    Managed,
    /// Print where the dotfiles checkout lives
    SourcePath,
    /// Render every managed file and hook into a directory; touches nothing else
    Render {
        /// Directory to fill with home/, modify/ and hooks/
        out: std::path::PathBuf,
    },
    /// Selection, machine type, and installed tool versions
    Status,
    /// Health check; every finding comes with the command that fixes it
    Doctor,
    /// Open the dotfiles source in $EDITOR, or the source of one managed file
    Edit {
        /// A managed file (~/.zshrc); omit to open the whole checkout
        target: Option<String>,
    },
    /// Start managing files from $HOME: copy them into the checkout
    Track {
        /// Files under $HOME (~/.config/foo/config.toml)
        #[arg(required = true)]
        files: Vec<String>,
    },
    /// Remove regenerable build artifacts and caches under ~/github
    Clean {
        /// Skip the confirmation
        #[arg(short, long)]
        yes: bool,
    },
    /// Tidy the dotfiles source: sort skill lists, format the CLI, remove junk files
    Tidy,
    /// Update everything: this CLI, then pull the dotfiles and apply
    Update {
        /// Old `dotfiles update <target>` form; points at `dotfiles package update`
        #[arg(hide = true)]
        legacy_target: Option<String>,
        /// Set by the CLI when it restarts itself after updating
        #[arg(long, hide = true)]
        resume: bool,
    },
    /// Update only this CLI to the latest release
    SelfUpdate,
    /// Print the version
    Version,

    // Old top-level forms, kept working but hidden: use `dotfiles package ...`.
    #[command(hide = true)]
    Add(AddArgs),
    #[command(hide = true)]
    Remove(RemoveArgs),
    #[command(hide = true)]
    List(ListArgs),
    #[command(hide = true)]
    Setup(SetupArgs),
}

#[derive(Subcommand)]
enum PackageCmd {
    /// Search and toggle optional packages, then apply (same as `dotfiles package`)
    Pick {
        /// Save the selection without applying
        #[arg(long)]
        no_apply: bool,
    },
    /// Select packages by id (no ids: pick from the unselected ones)
    Add(AddArgs),
    /// Deselect packages by id (no ids: pick from the selected ones)
    Remove(RemoveArgs),
    /// List the catalog with the current selection
    List(ListArgs),
    /// Run pending setup (sign-in, interactive installers) for selected packages
    Setup(SetupArgs),
    /// Update installed packages, then apply
    Update {
        #[arg(value_enum, default_value = "all")]
        target: UpdateTarget,
    },
}

#[derive(Args)]
struct AddArgs {
    ids: Vec<String>,
    /// Save the selection without applying
    #[arg(long)]
    no_apply: bool,
}

#[derive(Args)]
struct RemoveArgs {
    ids: Vec<String>,
    /// Also brew uninstall what the packages installed
    #[arg(long)]
    uninstall: bool,
    /// Save the selection without applying
    #[arg(long)]
    no_apply: bool,
}

#[derive(Args)]
struct ListArgs {
    /// Only selected packages
    #[arg(long)]
    selected: bool,
}

#[derive(Args)]
struct SetupArgs {
    /// Limit to these ids (default: every selected package)
    ids: Vec<String>,
    /// Rerun setup even when its check already passes
    #[arg(long)]
    force: bool,
}

#[derive(Subcommand)]
enum ThemeCmd {
    /// Available themes (built-in and from packs), marking the one in effect (default)
    List,
    /// Switch theme and apply; `auto` follows the last pack theme, else cyberdream
    Set { name: String },
}

#[derive(Subcommand)]
enum PackCmd {
    /// The packs, in order, with what each contributes (default)
    List {
        /// Print only the git URLs of listed packs that are not cloned yet
        #[arg(long, conflicts_with = "untrusted")]
        missing: bool,
        /// With --missing: only the packs that take effect (the trusted ones)
        #[arg(long, requires = "missing")]
        trusted: bool,
        /// Print only the listed packs that are ignored as untrusted
        #[arg(long)]
        untrusted: bool,
    },
    /// Append packs: a git URL, URL//folder (one folder of a repo), or a local folder.
    /// No specs: pick from the packs your catalogs offer
    Add {
        specs: Vec<String>,
        /// Also take packs not from you, your GitHub orgs, or a local folder (they run code)
        #[arg(long)]
        allow_dangerous: bool,
    },
    /// Find community packs: GitHub repos with the `dotfiles-pack` topic
    Search {
        words: Vec<String>,
        /// Also offer packs not from you or your GitHub orgs (they run code)
        #[arg(long)]
        allow_dangerous: bool,
    },
    /// Remove packs from the list (their clones are left on disk)
    Remove {
        #[arg(required = true)]
        specs: Vec<String>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
pub enum UpdateTarget {
    /// Homebrew packages, AI coding CLIs, then apply
    All,
    /// brew update + upgrade, then apply
    #[value(alias = "packages")]
    Brew,
    /// The selected AI coding CLIs (Homebrew ones upgraded, installers re-run)
    Ai,
}

/// Exit codes (cli-standards): 0 ok, 1 error, 2 no-op, 130 interrupted.
pub enum Outcome {
    Done,
    NoChange,
}

static DRY_RUN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether `--dry-run` was given: nothing may be written.
pub fn dry_run() -> bool {
    DRY_RUN.load(std::sync::atomic::Ordering::Relaxed)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    DRY_RUN.store(cli.dry_run, std::sync::atomic::Ordering::Relaxed);
    let ctx = commands::Ctx {
        format: cli.format,
        dry_run: cli.dry_run,
    };
    let result = match cli.command {
        Command::Package { action, no_apply } => match action {
            None => commands::packages(&ctx, no_apply),
            Some(PackageCmd::Pick { no_apply }) => commands::packages(&ctx, no_apply),
            Some(PackageCmd::Add(a)) => commands::add(&ctx, a.ids, a.no_apply),
            Some(PackageCmd::Remove(r)) => commands::remove(&ctx, r.ids, r.uninstall, r.no_apply),
            Some(PackageCmd::List(l)) => commands::list(&ctx, l.selected),
            Some(PackageCmd::Setup(s)) => commands::setup(&ctx, s.ids, s.force),
            Some(PackageCmd::Update { target }) => commands::update(&ctx, target),
        },
        Command::Add(a) => commands::add(&ctx, a.ids, a.no_apply),
        Command::Remove(r) => commands::remove(&ctx, r.ids, r.uninstall, r.no_apply),
        Command::List(l) => commands::list(&ctx, l.selected),
        Command::Setup(s) => commands::setup(&ctx, s.ids, s.force),
        Command::Pack { action } => match action {
            None => commands::pack_list(&ctx, commands::PackFilter::All),
            Some(PackCmd::List {
                missing,
                trusted,
                untrusted,
            }) => commands::pack_list(
                &ctx,
                match (missing, trusted, untrusted) {
                    (true, true, _) => commands::PackFilter::MissingTrusted,
                    (true, false, _) => commands::PackFilter::Missing,
                    (_, _, true) => commands::PackFilter::Untrusted,
                    _ => commands::PackFilter::All,
                },
            ),
            Some(PackCmd::Add {
                specs,
                allow_dangerous,
            }) => commands::pack_add(&ctx, specs, allow_dangerous),
            Some(PackCmd::Search {
                words,
                allow_dangerous,
            }) => commands::pack_search(&ctx, words, allow_dangerous),
            Some(PackCmd::Remove { specs }) => commands::pack_remove(&ctx, specs),
        },
        Command::Theme { action } => match action {
            None | Some(ThemeCmd::List) => theme::list(&ctx),
            Some(ThemeCmd::Set { name }) => theme::set(&ctx, &name),
        },
        Command::Identity { account } => identity::run(&ctx, account),
        Command::Apply {
            yes,
            prune,
            allow_dangerous,
            force,
            hooks,
            no_hooks,
        } => commands::apply(
            &ctx,
            commands::Apply {
                yes,
                prune,
                allow_dangerous,
                force,
                hooks: match (hooks, no_hooks) {
                    (true, _) => commands::Hooks::Always,
                    (_, true) => commands::Hooks::Never,
                    _ => commands::Hooks::WhenPending,
                },
            },
        ),
        Command::Plan { prune } => commands::plan(&ctx, prune),
        Command::Diff { targets } => commands::diff(targets),
        Command::Config {
            defaults,
            set,
            no_apply,
        } => commands::config(&ctx, defaults, set, no_apply),
        Command::Managed => commands::managed(&ctx),
        Command::SourcePath => commands::source_path(),
        Command::Render { out } => commands::render(out),
        Command::Status => commands::status(&ctx),
        Command::Doctor => doctor::run(&ctx),
        Command::Edit { target } => commands::edit(target),
        Command::Track { files } => commands::track(&ctx, files),
        Command::Clean { yes } => commands::clean(&ctx, yes),
        Command::Tidy => tidy::run(&ctx),
        Command::Update {
            legacy_target: Some(target),
            ..
        } => Err(anyhow::anyhow!(
            "`dotfiles update` updates the CLI and dotfiles; for packages run: dotfiles package update {target}"
        )),
        Command::Update {
            legacy_target: None,
            resume,
        } => commands::update_all(&ctx, resume),
        Command::SelfUpdate => commands::self_update(),
        Command::Version => {
            println!("dotfiles v{}", env!("CARGO_PKG_VERSION"));
            Ok(Outcome::Done)
        }
    };
    match result {
        Ok(Outcome::Done) => ExitCode::SUCCESS,
        Ok(Outcome::NoChange) => ExitCode::from(2),
        Err(err) if commands::is_interrupt(&err) => {
            ui::skip("cancelled; nothing changed");
            ExitCode::from(130)
        }
        Err(err) => {
            ui::fail(&format!("{err:#}"));
            ExitCode::FAILURE
        }
    }
}
