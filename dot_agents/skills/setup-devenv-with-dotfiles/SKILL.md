---
name: setup-devenv-with-dotfiles
description: >
  Dotfiles-specific dev environment helpers: writing pinned-version installer hooks
  (run_onchange_after_install-<tool>.sh.tmpl), maintaining the dot_envrc.project.example
  template, and the dotfiles diff/apply loop. Use when wiring a new pinned vendor installer
  (gcloud, aws-cli, Cortex) for the portfolio or scaffolding a dotfiles-tracked project
  envrc. Do NOT use for portable per-language version-manager or vanilla-direnv patterns;
  those live in setup-devenv.
allowed-tools: Read, Grep, Glob, Bash(dotfiles *), Edit, Write
user-invocable: false
metadata:
  title: Dev Env with Dotfiles
  category: cli
  order: 1
---

# Dev Env with Dotfiles

Personal-portfolio extensions to `setup-devenv`. This skill assumes a home directory managed by the `dotfiles` CLI and stays focused on the dotfiles-specific plumbing the portable skill deliberately omits.

## When to Use

- Adding a pinned-version installer for a tool that ships only via a vendor script (gcloud, aws-cli, Snowflake Cortex, etc.).
- Updating the canonical `dot_envrc.project.example` template that new projects copy.
- Standardizing how `~/.local/bin` is wired up across projects.

If you're not on the dotfiles CLI, use `setup-devenv` directly. Substitute Brewfile / Nix / your own dotfile manager.

## Pinned Installer Pattern

```text
$(dotfiles source-path)/run_onchange_after_install-<tool>.sh.tmpl
```

Skeleton:

```bash
#!/usr/bin/env bash
{% include "bash-modern.sh" %}
set -euo pipefail
{% include "ui.sh" %}
ui_section "<Tool>"

<TOOL>_VERSION="<pin>"
INSTALL_DIR="$HOME/.local/share/<tool>/${<TOOL>_VERSION}"
BIN_PATH="${INSTALL_DIR}/<tool>"
BIN_LINK="$HOME/.local/bin/<tool>"

# Guard must test the actual install path, not a bin/ subdir, or the script
# re-downloads on every `dotfiles apply`.
if [ -x "${BIN_PATH}" ]; then
  exit 0
fi

mkdir -p "${INSTALL_DIR}"
curl -fsSL "<download-url>" -o "${BIN_PATH}"
chmod +x "${BIN_PATH}"

ln -sf "${BIN_PATH}" "${BIN_LINK}"
```

Conventions:

- **Pin the version at the top in ALL_CAPS.** Bumping is a one-line diff.
- **Install to `~/.local/share/<tool>/<version>/`.** Versioned subdirs let you roll back without re-downloading.
- **Symlink into `~/.local/bin/<tool>`.** Keeps `$PATH` stable.
- **Templates are Jinja, not Go templates.** Write `{% include "ui.sh" %}` and `{% if is_macos %}`. Undefined names are errors. The `dotfiles` skill lists the rules.
- **Mirror the structure of existing scripts** like `run_onchange_after_install-cloud-clis.sh.tmpl` or `run_onchange_after_install-cortex.sh.tmpl`. Consistency makes the directory scannable.

## Project envrc Template

The canonical project envrc lives at:

```text
$(dotfiles source-path)/dot_envrc.project.example
```

When a new project needs `.envrc`, copy this file into the project root, strip the per-language idioms that don't apply, and `direnv allow`. The portable patterns the file demonstrates (`layout python`, `use fnm`, `PATH_add bin`, `dotenv`, `source_up`) are documented in `setup-devenv`; this skill owns the file itself.

## Apply Loop

After editing any of the above:

```bash
dotfiles diff
dotfiles apply
```

Run `dotfiles diff` first so you can confirm the rendered output matches expectations before overwriting the home directory. Run `dotfiles render <dir>` to read the rendered hook itself. Run `dotfiles apply --hooks` to re-run hooks that run on every apply.

## Gotchas

- **Don't run installers eagerly.** `run_onchange_after_install-*.sh.tmpl` re-runs only when its content changes. If the version pin doesn't change, the CLI skips it; this is intentional. A failed hook is not recorded, so the next apply retries it.
- **No secrets in templates.** Use `manage-secrets` (1Password) or `.env` references. Templated installer scripts end up in git history.
- **Version subdirs over `latest` symlinks.** A `latest` symlink obscures which version a script actually saw.
