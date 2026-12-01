#!/usr/bin/env bash
# Hand-off from chezmoi to the dotfiles CLI.
#
# From v0.41 the dotfiles CLI renders and applies this repo itself. A machine
# set up earlier still runs chezmoi (directly, or through an older
# `dotfiles update`). chezmoi deploys nothing from this tree any more (see
# .chezmoiignore); it only runs this script, which installs the newer CLI
# when needed and lets it take over. The CLI converts the chezmoi config and
# carries over chezmoi's record of applied files on its first command.
#
# Changes nothing when the newer CLI cannot be installed yet. Safe to re-run.
set -u

say() { printf '%s\n' "$*" >&2; }

src="${CHEZMOI_WORKING_TREE:-${CHEZMOI_SOURCE_DIR:-$HOME/.local/share/chezmoi}}"
export PATH="$HOME/.local/bin:$PATH"

# `dotfiles source-path` exists from v0.41, the first CLI with its own engine.
capable() { dotfiles source-path >/dev/null 2>&1; }

if ! capable; then
    say "==> Installing the dotfiles CLI that replaces chezmoi"
    DOTFILES_SOURCE="$src" sh "$src/cli/install.sh" >&2 || true
fi
if ! capable; then
    say "  ! the dotfiles CLI for this checkout could not be installed (its release may still be building)"
    say "    nothing was changed; retry in a few minutes: dotfiles update"
    exit 0
fi

say "==> This machine now uses the dotfiles CLI instead of chezmoi"
export DOTFILES_SOURCE="$src"
# `dotfiles config` moves the chezmoi settings over, asks only what has no
# saved answer, and applies. Without a terminal it takes the defaults.
if [ -t 0 ]; then
    exec dotfiles config
else
    exec dotfiles config --defaults
fi
