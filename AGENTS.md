[dotfiles] Dotfiles Management & Agent Skills Registry

Read [PRODUCT.md](PRODUCT.md) for goals and boundaries.
Use [DESIGN.md](DESIGN.md) for user-facing behavior and [ARCHITECTURE.md](ARCHITECTURE.md) for ownership and verification.
Update the relevant file when a decision changes.

## Project Overview

Cross-platform dotfiles applied by the `dotfiles` CLI (Rust, in `cli/`). Targets macOS (primary) and Linux, with Homebrew on macOS and apt, dnf or pacman on Linux for package management. Also serves as the source-of-truth for a portable agent skills catalog and a small set of subagents (architect, curator, debugger, guardian, ideator, strategist, technical-documentation-architect, writer). The catalog is **cross-project**: once installed via [`anycontext`](https://github.com/urmzd/anycontext), the same skills and subagents are available to any tool (claude-code, codex, gemini, copilot) from any project, not just this repo.

## Build & Apply

```bash
dotfiles apply         # Deploy dotfiles to $HOME (asks first; --yes skips the question)
dotfiles diff          # Preview pending changes
dotfiles track <file>  # Track a new file
dotfiles edit <file>   # Edit the checkout, then apply
dotfiles plan          # Show what an apply would do (exit code 2: nothing to do)
```

## File Naming Conventions

| Prefix/Suffix | Meaning |
|---|---|
| `dot_` | Maps to `.` (e.g., `dot_zshrc` -> `~/.zshrc`) |
| `private_` | Owner-only permissions (0600 files, 0700 directories) |
| `executable_` | Executable file |
| `empty_` | Keep the file even when it renders empty |
| `literal_` | Stop parsing prefixes (a target really named `dot_x`) |
| `modify_` | A script: reads the live file on stdin, prints the new content. Printing nothing leaves the file alone |
| `run_before_` / `run_after_` | Hook that runs on every apply, before or after the files |
| `run_once_before_` / `run_once_after_` | Hook that runs once per distinct rendered content |
| `run_onchange_before_` / `run_onchange_after_` | Hook that re-runs when its rendered content changes |
| `.tmpl` | Rendered as a Jinja template first (see [Code Style](#code-style)) |

A hook must say when it runs (`before_` or `after_`). Names that start with `.` in the checkout are never deployed. The prefixes `create_`, `encrypted_`, `exact_`, `external_`, `readonly_`, `remove_`, and `symlink_` are not supported: the CLI stops with an error.

This is the canonical reference for file naming. `CONTRIBUTING.md` and other docs should link here rather than duplicating the table.

## Key Directories

These paths are **source paths** inside the checkout (`dotfiles source-path` prints where it is). After `dotfiles apply` they are deployed to the locations in the "Deployed at" column, which is where they are picked up by tools and other projects.

| Source path | Deployed at | Contents |
|-----------|-------------|----------|
| `dot_agents/skills/` | `~/.agents/skills/` | Portable agent skills (following [Agent Skills Spec](https://agentskills.io/specification)) |
| `dot_agents/agents/` | `~/.agents/agents/` | Subagent definitions (architect, curator, debugger, guardian, ideator, strategist, technical-documentation-architect, writer) |
| `dot_config/` | `~/.config/` | Tool configs (Neovim, Ghostty, Tmux, direnv) |
| `dot_zsh/` | `~/.zsh/` | Zsh functions and customizations |
| `dot_codex/` | `~/.codex/` | Codex CLI config: workspace-write "Auto" base + `writer`/`reviewer`/`plan`/`guardian` profile overlays, with `/agent` subagents for `writer`, `reviewer` and `guardian` in `dot_codex/agents/` |
| `dot_gemini/` | `~/.gemini/` | Legacy Gemini CLI settings, kept as Antigravity CLI (agy) first-run migration seed; agy config lives in `~/.gemini/antigravity-cli/` (`settings.json` merged: auto mode + terminal sandbox baseline, plus allow rules for the chrome-devtools MCP on `127.0.0.1` and `localhost`); `config/mcp_config.json` merged: the chrome-devtools MCP, because anycontext writes MCP servers only to the legacy `settings.json` |
| `dot_config/opencode/` | `~/.config/opencode/` | OpenCode instructions; native install, update, and status managed by dotfiles; portable agents rendered by anycontext |
| `dot_copilot/` | `~/.copilot/` | GitHub Copilot CLI config (`settings.json`: model, effort, theme) |
| `.dotfiles/` | (not deployed) | Engine files: `templates/` (partials such as `ui.sh` and `bash-modern.sh`), `ignore` (target paths to skip, a template), `remove` (target paths to delete), `engine.toml` (`format = 1`, the source-tree layout version) |
| `catalog.toml` | (not deployed) | Optional packages, skill packs (`skills`), and `[[bundle]]` groups with their presets. Selected per machine at `packages` in the machine config; rendered by `Brewfile.tmpl`; templates read skill packs as the variable `skills`; managed with the `dotfiles` CLI in `cli/` |
| `themes/` | (not deployed) | Color themes (Ghostty, Neovim, tmux, dotfiles output); `cyberdream.toml` is the default and the base others merge onto; resolved in Rust by `theme::resolve` in `cli/src/theme.rs`, and templates read the result as the variable `theme`; format in `themes/README.md` |
| `pack-template/` | (not deployed) | Starter template for a pack (company, team, or role overlay); one repo can hold a folder per role |
| `cli/` | (not deployed) | Rust source for the `dotfiles` CLI; built and attached to every release by `release.yml` |
| (not tracked) | `~/.config/packs/<repo>/` or local folders | Optional packs, stacked in order from `packs` (git URL, `url//folder`, or local path); fetched by `run_after_sync-packs.sh.tmpl` (never fatal) and resolved in Rust by `Pack::parse` in `cli/src/config.rs`, so templates read the variable `packs`. Each pack's optional `catalog.toml` joins the package catalog (validated copies only, built in `cli/src/engine/data.rs`) and templates read it as `catalog`. Never add pack files to this repo |

## Discovering Structure

Use `tree` for directory layout and `ripgrep`/`ag` for finding files and patterns. Do not rely on static file listings; discover the current state from the filesystem.

## Using Skills and Subagents in Other Projects

Once `dotfiles apply` has run on the host, skills live at `~/.agents/skills/` and subagents at `~/.agents/agents/`. They are not bound to this repo. From any project:

```bash
anycontext manage list                   # Inspect what's installed
anycontext manage link <name> claude-code # Link a skill/agent to claude-code
anycontext manage link <name> codex       # ...or codex, gemini, etc.
anycontext sync --fast                    # Re-discover and re-link everything
```

The `guardian` subagent and the `orchestrate-agents` skill are designed to work together for multi-agent fleets: `orchestrate-agents` drives the tmux panes, `guardian` supervises them.

## Code Style

- Shell scripts: POSIX-compatible where possible, bash/zsh when needed. **bash 3.2 is the floor**: `#!/usr/bin/env bash` finds macOS's `/bin/bash` 3.2 on a fresh Mac. Every `run_` and `modify_` template starts with `{% include "bash-modern.sh" %}` right after the shebang, which re-runs the script under Homebrew's bash 5 when present, but scripts must still work on 3.2. No associative arrays, `mapfile`, `${x,,}`, `|&`, `&>>`, `[[ -v`, or heredocs inside `$(...)` (3.2 misparses them; use `IFS= read -r -d '' var <<'EOF' || true`). Guard array expansions under `set -u` (`${a[@]+"${a[@]}"}`; 3.2 aborts on empty arrays). Never pipe a download into a shell (`curl | sh`, `sh -c "$(curl ...)"`): a failed download runs an empty script that "succeeds"; use `fetch_and_run <url> <shell>` from `ui.sh`. `.github/scripts/lint-shell.sh` enforces all of this in CI.
- Templates: Jinja (the `minijinja` crate), not Go templates. Use `{% if os == "darwin" %}` guards for platform-specific blocks. An undefined name is an error: write `{{ x | default("") }}` for a key that may be missing. Detected variables are `os`, `arch`, `home`, `source_dir`, `is_macos`, `is_linux`, `is_wsl`, `is_work`, `is_personal`, `has_homebrew`. Machine config keys are variables too (`name`, `email`, `packages`, ...), and the computed ones are `packs`, `catalog`, `skills`, `theme`.
- Script output: every `run_` script includes `{% include "ui.sh" %}` and prints only through its `ui_*` helpers (one `ui_section`, quiet when nothing changed, a `ui_hint` with the next step under every warning or failure). No raw `echo` status lines or emoji.

## Testing

```bash
.github/scripts/check.sh        # Render personal + work machines, bash -n every hook, test the guards (same as CI)
.github/scripts/test-guards.sh  # Only the render gate and the session cleanup hook
dotfiles plan                   # Dry-run before applying
dotfiles render <dir>           # Write every rendered file and hook into <dir>; touches nothing else
.github/scripts/test-maintain.sh  # Only the daily upkeep check; check.sh runs it too
```

The `dotfiles` CLI is a Rust crate in `cli/` (see `cli/README.md`):

```bash
cd cli && cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings && cargo test
```

CI (`.github/workflows/ci.yml`) runs `check.sh` on macOS and Linux plus the `cli/` checks for every PR; `release.yml` runs CI again, then `sr` tags, bumps `cli/Cargo.toml`, writes `CHANGELOG.md`, and a matrix attaches `dotfiles-<target>` binaries with `.sha256` files to the release.

## Commit Guidelines

- Use conventional commits: `feat:`, `fix:`, `chore:`, `docs:`
- Scope by tool/area: `feat(nvim):`, `fix(zsh):`, `chore(brew):`

## Security

- Never commit secrets, API keys, or tokens
- Use `private_` prefix for sensitive config files
- Use `.tmpl` with machine config values or environment variables for secrets
- SSH keys are NOT managed by the dotfiles (only `~/.ssh/config`)
