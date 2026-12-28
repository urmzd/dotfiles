---
name: manage-machine
description: >
  Operate a machine set up by urmzd/dotfiles through its `dotfiles` CLI:
  install or remove optional tools from the package catalog, diagnose a broken
  setup with `dotfiles doctor`, update the CLI, dotfiles, or packages, and add
  company tools to a pack's catalog.toml, and stack packs (company, team, role overlays). Use when the user says "install
  linear", "remove discord", "what can I install", "why is python broken",
  "update everything", "add our VPN for everyone at work", "add the backend-engineer pack", or "is this machine
  healthy". Do NOT use for editing the dotfiles source tree itself (templates,
  hooks, naming; use dotfiles), for moving a machine from chezmoi to the dotfiles
  CLI, or a cautious update with preview and rollback (use migrate-machine), for a project's own toolchain or .envrc
  (use setup-devenv), for colors and themes (use manage-theme), or for a known shell/nvim/gpg error signature (use
  triage-dotfiles-env).
allowed-tools: Read, Edit, Write, Bash(dotfiles *), Bash(command -v *), Bash(git -C *)
---

# Manage a machine with the dotfiles CLI

Every action goes through `dotfiles`; it saves the selection to the machine
config and applies it. Never hand-edit `~/.config/dotfiles/config.toml`
or deployed files, and never run Homebrew or installers directly for catalog
packages: the next apply would not know about them.

Check the CLI first: `command -v dotfiles`. If missing, tell the user to run
`curl -fsSL https://raw.githubusercontent.com/urmzd/dotfiles/main/cli/install.sh | sh`.

## Read before acting

| Need | Command |
|---|---|
| What is installable, and what is selected | `dotfiles package list --format json` (fields: id, name, category, selected, installs, setup, pack, required) |
| Machine health with fixes | `dotfiles doctor --format json` (fields: check, level ok/warn/fail, detail, fix) |
| Machine type, versions, selection | `dotfiles status` |
| Desired vs installed (missing, deselected, migrations, files) | `dotfiles plan --format json` (exit 2 = nothing to do) |
| Full file diff | `dotfiles diff` |

## Do

| Request | Run |
|---|---|
| Install a catalog tool | `dotfiles package add <id>...` (applies; resolve names to ids from the list) |
| Remove one | `dotfiles package remove <id>...` (add `--uninstall` only if the user wants the software gone, not just deselected) |
| Fix what doctor reports | run each finding's `fix`, then rerun `dotfiles doctor` |
| A selected tool is missing | `dotfiles plan`, then `dotfiles apply --yes` (installs are retried every apply; nothing is ever marked done) |
| Update everything | `dotfiles update` (CLI, then pull dotfiles and apply) |
| Stack a pack (company, team, role) | `dotfiles pack add <git url//folder | git url | ~/folder>` (confirm the spec with the user; it applies) |
| See the packs and what each adds | `dotfiles pack list --format json` |
| Add a pack a catalog offers | `dotfiles pack add` (no specs: picker; needs a terminal) |
| Find community packs | `dotfiles pack search [words] --format json` (GitHub topic `dotfiles-pack`) |
| A pack is "ignored: not from you or your orgs" | Show the user the repo. Run `dotfiles pack add --allow-dangerous <spec>` only when the user says so: a pack runs code in every shell |
| Update installed packages | `dotfiles package update` (`brew` or `ai` to narrow) |
| Make the machine match the plan | `dotfiles apply --yes` (`--hooks` also re-runs the every-apply hooks; `--no-hooks` writes files only; `--force` replaces files edited on this machine, after backing them up) |
| Also uninstall deselected packages | `dotfiles apply --yes --prune` (only ones the CLI installed; confirm with the user first) |

Exit code 2 means nothing changed, not failure.

An apply keeps files that were hand-edited on this machine and lists them in
its report. Do not pass `--force` unless the user agrees to replace them. The
previous version of every replaced file is saved under
`~/.local/state/dotfiles/backups/`.

## Upkeep

`maintain --last` prints the daily report, and `maintain` checks again now
without changing anything. Each row names the next step: a skill to load or a
command to run. Work through the rows only when the user asks for it.

## Hand to the user (interactive)

These need a TTY, a browser, or a password. Do not run them; print the exact
command and say why:

- `dotfiles package setup [<id>]`: sign-ins listed in a package's `setup`
- `dotfiles identity`: GitHub login, SSH and GPG keys
- `dotfiles config`: re-asks the setup questions
- `dotfiles package` with no arguments: the interactive picker

## A tool that is not in the catalog

- **Personal, or useful to anyone:** add a `[[package]]` entry to
  `catalog.toml` in the checkout (`dotfiles source-path`), following the
  entries around it, then `dotfiles package add <id>`. That edits the repo, so
  the `dotfiles` skill's conventions apply.
- **Company, team, or role-specific:** add it to that pack's `catalog.toml`
  (`dotfiles pack list --format json` gives each pack's folder), never to
  this repo. Same format. `required = true` installs it for everyone on the pack;
  leave it off to make it opt-in. Then run `dotfiles doctor`: it reports a bad
  file (ids must be new; id, name, description, category are required). If the
  pack is a git repo, commit and push there so teammates get it.

Entry fields: `brew`/`cask`/`tap` (macOS), `apt`/`dnf`/`pacman` (Linux),
`npm`, `uv`, or `script` (installer URL, with optional `script_args` and
`script_env`) with `check` (shell test that passes once installed); `setup`
for sign-in commands.

```toml
[[package]]
id = "internal-cli"
name = "internal-cli"
description = "Deploys and logs from the terminal"
category = "work"
script = "https://tools.example.com/internal-cli/install.sh"
check = "command -v internal-cli"
setup = ["internal-cli login"]
```

## Gotchas

- A new shell is needed after PATH changes (`exec zsh`); an old terminal can
  report a stale Python or a missing command after a successful apply.
- Pack catalog changes reach templates on the apply after they are
  validated; `dotfiles package add` validates first, so it installs right away.
- Required pack packages cannot be removed with `dotfiles package remove`;
  change the pack, or `dotfiles pack remove` it.
- Packs stack in list order: later env.zsh and gitconfig settings win, and a
  catalog id already taken by the dotfiles catalog or an earlier pack is skipped.
