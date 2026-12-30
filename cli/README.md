# dotfiles CLI

`dotfiles` applies this repo's dotfiles to `$HOME` (it renders the templates, writes the files, and runs the hooks itself) and manages the machine set up from it: pick optional packages with a search-as-you-type list, run their sign-in setup, apply, and update. It lives here, next to the `catalog.toml` and `Brewfile.tmpl` it drives, and ships as binaries attached to every [release](https://github.com/urmzd/dotfiles/releases).

## Install

The bootstrap (`install.sh` in the repo root) installs it. By hand:

```bash
curl -fsSL https://raw.githubusercontent.com/urmzd/dotfiles/main/cli/install.sh | sh
```

The installer downloads the binary for your platform from the newest release that has one (the latest can still be building, or its build can have failed) and verifies it against that release's `.sha256` file. If no binary can be downloaded (no release yet, GitHub down), it builds `cli/` from the dotfiles checkout with cargo. A pinned `DOTFILES_VERSION` never falls back, and a checksum mismatch always stops. `DOTFILES_VERSION` pins a release, `DOTFILES_INSTALL_DIR` changes the target (default `~/.local/bin`), and `DOTFILES_SHA256` overrides the expected checksum. `dotfiles update` and `dotfiles self-update` use the same assets and checksums.

## Usage

```bash
dotfiles package                     # search + toggle optional packages, then apply
dotfiles package add acli twg        # select by id (no ids: pick from the unselected)
dotfiles package remove cursor       # deselect (--uninstall also brew-uninstalls it)
dotfiles package list --selected     # catalog with the current selection
dotfiles package setup               # pending sign-in/installers, e.g. acli auth, twg
dotfiles package update [all|brew|ai]
dotfiles theme [list]                # themes (built-in and from packs), marking the one in effect
dotfiles theme set <name|auto>       # switch Ghostty, Neovim, tmux, and dotfiles output colors, then apply
dotfiles pack [list]                 # packs in stacking order, with what each adds
dotfiles pack add <spec>...          # append: git URL, url//folder, owner/repo, or ~/folder (applies, fetches)
dotfiles pack add                    # pick from the packs your catalogs offer ([[pack]])
dotfiles pack search [words]         # community packs: GitHub repos with the dotfiles-pack topic
dotfiles pack add --allow-dangerous <spec>  # take a pack not from you, your orgs, or a local folder
dotfiles pack remove <spec>...       # drop from the list (clones stay on disk)
dotfiles identity                    # gh sign-in, SSH + GPG keys created and uploaded, signing verified
dotfiles identity --account <name>   # change the GitHub account this machine pushes as
dotfiles doctor                      # health check; every finding comes with its fix
dotfiles plan [--prune]              # desired vs installed: migrations, files, packages
dotfiles apply [--prune] [-y]        # make the machine match the plan
dotfiles apply --force               # also replace files edited on this machine (the edit is backed up first)
dotfiles apply --hooks               # run the every-apply hooks even when nothing else is pending
dotfiles apply --no-hooks            # write files only
dotfiles diff [files]                # show what an apply would change in the files
dotfiles track <files>               # copy files from $HOME into the checkout
dotfiles edit [file]                 # edit one managed file in the checkout (no argument: open the checkout)
dotfiles managed                     # list the files the dotfiles manage
dotfiles source-path                 # print the checkout path
dotfiles render <dir>                # write every rendered file and hook into <dir>, touching nothing else
dotfiles status                      # machine, packages, pending setup, tool versions
dotfiles config                      # re-run the setup questions, keep saved answers, then apply
dotfiles config --defaults           # take the default for every question
dotfiles config --set key=value      # answer one question up front (repeatable)
dotfiles config --no-apply           # save the answers without applying
dotfiles clean                       # remove build artifacts and caches under ~/github
dotfiles tidy                        # sort skill lists, format the CLI, remove junk files in the source
dotfiles update                      # update the CLI, pull the dotfiles, then apply
dotfiles self-update                 # update only this CLI
```

The old forms (`dotfiles packages`, `add`, `remove`, `list`, `setup`) still work as hidden aliases; `dotfiles update ai` now points at `dotfiles package update ai`.

Global flags: `--format json|human` for data commands, `--dry-run` to show changes without writing. Exit codes: `0` ok, `1` error, `2` nothing changed, `130` cancelled.

## How it works

| Piece | Lives in | Role |
|---|---|---|
| Catalog | [`catalog.toml`](../catalog.toml) | Every optional package: Homebrew taps, formulae, casks, setup commands, preset defaults |
| Selection | `packages` in `~/.config/dotfiles/config.toml` | Catalog ids chosen on this machine; local, never committed |
| Install | [`Brewfile.tmpl`](../Brewfile.tmpl) | Renders the selected packages; `dotfiles apply` runs `brew bundle` |
| Setup | `setup` and `check` in the catalog | Interactive steps (browser sign-in, TTY installers) that never run during apply |
| Plan | [`src/state.rs`](src/state.rs) | Desired (selection + required work entries) vs observed (probed each run); installs what is missing, `--prune` removes deselected packages it owns (`~/.local/state/dotfiles/managed.json`) |
| Migrations | [`src/migrate.rs`](src/migrate.rs) | Selection changes shipped in a release, applied on the next `apply`/`update`; each decides from the config whether it already ran |

To offer a new package, add a `[[package]]` entry to `catalog.toml`; no CLI change is needed. Each pack (`dotfiles pack add <git url | url//folder | ~/folder>`) can carry its own `catalog.toml` in the same format: its entries join the picker in pack order (an id already taken is skipped and reported), `required = true` ones install without being picked (and cannot be removed), and the templates read validated copies in `~/.local/share/dotfiles/packs/`, so a broken pack file is reported, never fatal. A catalog's `[[pack]]` entries (`id`, `name`, `description`, `spec`; `//folder` means a folder of the offering pack's repo) are asked once per machine. Only packs from the user, their GitHub orgs, or a local folder take effect; others need `--allow-dangerous` (`Config::trusts`). `DOTFILES_SOURCE` and `DOTFILES_CONFIG` override the checkout and the machine config file; `DOTFILES_NO_HOOKS=1` keeps every apply to files only.

## Development

```bash
cd cli
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

| File | Role |
|---|---|
| `src/main.rs` | clap definitions, exit codes |
| `src/commands.rs` | one function per subcommand |
| `src/catalog.rs` | `catalog.toml` schema |
| `src/config.rs` | paths, the machine config, packs, selection edits via `toml_edit` |
| `src/engine/` | the engine: reads the checkout, renders templates, writes files, runs hooks |
| `src/tidy.rs` | `dotfiles tidy`: sorted skill lists, `cargo fmt`, junk files; `repo_is_tidy` test |
| `src/ui.rs` | human output; mirrors [`.dotfiles/templates/ui.sh`](../.dotfiles/templates/ui.sh) |

Rules: human output goes to stderr through `ui`, stdout is only `--format json` data; package data belongs in `catalog.toml`, not in code; interactive setup never runs during `dotfiles apply`; `update` updates the CLI plus the dotfiles; `self-update` is the binary alone. Not published to crates.io (`publish = false`): it only works with this repo.
