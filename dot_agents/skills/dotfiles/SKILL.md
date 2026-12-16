---
name: dotfiles
description: "Conventions for the dotfiles source tree as applied by the `dotfiles` CLI: file naming, Jinja templates, hooks, modify scripts, ignore and remove lists, the edit loop, and syncing agent skills and subagents through anycontext. Use when modifying dotfiles, adding new managed files, writing templates or hooks, or checking a change before a pull request. Do NOT use for installing tools, running doctor, or updating a machine through the `dotfiles` CLI; use manage-machine. Do NOT use for moving a machine off chezmoi or carrying it across an update with preview and rollback; use migrate-machine."
allowed-tools: Read, Grep, Glob, Bash(dotfiles *), Bash(anycontext *)
---

# Dotfiles Source Conventions

The `dotfiles` CLI reads the checkout, renders the templates, writes the files into `$HOME`, and runs the hooks. Find the checkout with `dotfiles source-path`. Never hard-code its location: new machines use `~/.dotfiles`, older ones keep `~/.local/share/chezmoi`.

## File Naming

| Prefix or suffix | Meaning |
| --- | --- |
| `dot_` | Maps to `.`: `dot_zshrc` becomes `~/.zshrc` |
| `private_` | Owner-only permissions (0600 files, 0700 directories) |
| `executable_` | Executable file |
| `empty_` | Keep the file even when it renders empty |
| `literal_` | Stop parsing prefixes (a target really named `dot_x`) |
| `modify_` | Modify script, see below |
| `run_before_`, `run_after_` | Hook that runs on every apply |
| `run_once_before_`, `run_once_after_` | Hook that runs once per distinct rendered content |
| `run_onchange_before_`, `run_onchange_after_` | Hook that re-runs when its rendered content changes |
| `.tmpl` | Render as a template first |

- A hook must say when it runs: `before_` or `after_`.
- Names that start with `.` are never deployed.
- The CLI stops with an error on `create_`, `encrypted_`, `exact_`, `external_`, `readonly_`, `remove_`, and `symlink_`.

## Templates

Templates are **Jinja** (the `minijinja` crate), not Go templates.

```jinja
{% if os == "darwin" %}macOS-specific{% endif %}
{% include "ui.sh" %}
{{ email | default("") }}
{## a comment: two hashes, because ${#array[@]} is everyday bash ##}
```

- **Variables:** the config keys (`name`, `email`, `machine`, `packages`, and others), detected values (`os`, `arch`, `home`, `source_dir`, `is_macos`, `is_linux`, `is_work`, `is_personal`, `has_homebrew`), and computed values (`packs`, `catalog`, `skills`, `theme`).
- **Partials** live in `.dotfiles/templates/`. Pull one in with `{% include "ui.sh" %}`. Read a raw file with `{{ include("path") }}`, relative to the checkout.
- **Undefined names are errors**, in output and in `if`. Write `{{ x | default("") }}` for a key that may be missing.
- **Loops do not leak values.** To collect across a loop, use `{% set ns = namespace(items=[]) %}` and `{% set ns.items = ns.items + [x] %}`.
- **Functions:** `look_path`, `stat`, `join_path`, `output`, `env`. Filters: `quote`, `squote`, `sha256sum`, `b64enc`, `to_json`, `to_toml`.
- `.dotfiles/ignore` is also a template: one target path or glob per line.

## Hooks

- Every hook starts with `{% include "bash-modern.sh" %}` and `{% include "ui.sh" %}`, and prints only through `ui_*` helpers.
- A once or on-change hook re-runs when its **rendered** content changes, so a bumped version pin triggers it.
- A failed once or on-change hook is not recorded, so the next apply retries it.
- `dotfiles apply --hooks` runs the every-apply hooks when nothing else is pending. `--no-hooks` or `DOTFILES_NO_HOOKS=1` skips them.

## Modify Scripts

A `modify_` script reads the live file on stdin and prints the new content. Print nothing to leave the file alone. Merge into co-owned config files and let live values win: never overwrite them.

## Ignore and Remove

- `.dotfiles/ignore` lists targets to skip, for example skills of deselected skill packs.
- `.dotfiles/remove` is a plain list of target paths to delete.

## Edit Loop

1. Edit the file in the checkout, or run `dotfiles edit <file>` (no argument opens the whole checkout).
2. Run `dotfiles diff` (optionally `dotfiles diff ~/.zshrc`) to preview.
3. Run `dotfiles render <dir>` to write every rendered file and hook into `<dir>` and read the output.
4. Run `dotfiles apply`. It asks first; `--yes` skips the question.
5. Run `dotfiles track <file>` to start managing an existing file from `$HOME`.

An apply keeps files that were hand-edited on the machine and warns. `--force` replaces them. The previous version of every replaced or removed file is saved to `~/.local/state/dotfiles/backups/<run>/`. Make an edit permanent by putting it in the checkout.

## Checks Before a Pull Request

```sh
.github/scripts/check.sh   # render personal and work machines, bash -n every hook, lint shell
cd cli && cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Agent Resources

- **Agents** live in `dot_agents/agents/*.md` and define how to think.
- **Skills** live in `dot_agents/skills/*/SKILL.md` and define what to do.
- Both deploy to `~/.agents/`. Edit the checkout, not the deployed copies.
- The `run_after_sync-agent-resources.sh.tmpl` hook adopts, verifies, and links them with `anycontext` on every apply.

```sh
anycontext manage validate dot_agents/skills/<name>/SKILL.md
anycontext manage validate dot_agents/agents/<name>.md
anycontext status
```

After editing a skill or agent: run `dotfiles apply`, then `anycontext status`.

## Gotchas

- Do not edit deployed copies under `~/.agents/skills/` or `~/.agents/agents/`; the next apply replaces them.
- When a new skill exists in `dot_agents/skills/` but appears unmanaged, adopt it with `anycontext manage add <name> --all-tools`.
- Use `private_` for sensitive configs. Do not manage SSH keys, API keys, or tokens.
- On a fresh Mac, `#!/usr/bin/env bash` hooks run under `/bin/bash` 3.2 until Homebrew installs bash 5. Check rendered hooks with `/bin/bash -n`; 3.2 misparses a heredoc inside `$(...)`.
