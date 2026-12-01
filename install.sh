#!/usr/bin/env bash
# One-shot bootstrap for this dotfiles repo.
# Idempotent: re-running is safe. Each step is gated on whether the tool is already installed.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/urmzd/dotfiles/main/install.sh | bash
#   # or, with a specific GitHub username:
#   curl -fsSL https://raw.githubusercontent.com/urmzd/dotfiles/main/install.sh | bash -s -- <github-user>
#   # with packs (repeatable; git URL, URL//folder, owner/repo, or local folder):
#   curl -fsSL https://raw.githubusercontent.com/urmzd/dotfiles/main/install.sh | bash -s -- \
#       --pack git@github.com:acme/dev-setup.git//backend-engineer
#
# A pack runs code, so only packs from you, your GitHub orgs, or a local
# folder take effect. --allow-dangerous also takes the --pack entries that
# are from anyone else.
#
# It installs Homebrew (macOS), clones the dotfiles to ~/.dotfiles, installs
# the dotfiles CLI (one binary), then runs `dotfiles config`: the setup
# questions, followed by the first apply.
#
# Private (SSH or HTTPS) pack repos work on a fresh laptop: when a pack cannot
# be fetched after the first apply, this runs `dotfiles identity` (gh sign-in,
# SSH key uploaded to GitHub), loads the key into ssh-agent, and applies again
# so the packs are cloned and their Brewfile, catalog, and AGENTS.md install.

set -euo pipefail

GITHUB_USER="urmzd"
PACKS=()
ALLOW_DANGEROUS=0
while [ $# -gt 0 ]; do
    case "$1" in
        --pack) PACKS+=("${2:?--pack needs a value}"); shift 2 ;;
        --pack=*) PACKS+=("${1#--pack=}"); shift ;;
        --allow-dangerous) ALLOW_DANGEROUS=1; shift ;;
        -h | --help) sed -n '2,24p' "$0" 2>/dev/null | sed 's/^# \{0,1\}//'; exit 0 ;;
        -*) printf 'unknown option: %s\n' "$1" >&2; exit 1 ;;
        *) GITHUB_USER="$1"; shift ;;
    esac
done

# Same output vocabulary as .dotfiles/templates/ui.sh (inlined: this file is
# fetched alone with curl, before the repo exists locally).
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
    _c=$'\033[36m'; _g=$'\033[32m'; _b=$'\033[1m'; _d=$'\033[2m'; _o=$'\033[0m'
else
    _c=''; _g=''; _b=''; _d=''; _o=''
fi
ui_section() { printf '%s==>%s %s%s%s\n' "$_c" "$_o" "$_b" "$*" "$_o"; }
ui_step()    { printf '  %s→%s %s\n' "$_c" "$_o" "$*"; }
ui_ok()      { printf '  %s✓%s %s\n' "$_g" "$_o" "$*"; }
ui_skip()    { printf '  %s· %s%s\n' "$_d" "$*" "$_o"; }
ui_warn()    { printf '  ! %s\n' "$*" >&2; }
ui_hint()    { printf '    %s%s%s\n' "$_d" "$*" "$_o" >&2; }

ui_section "Bootstrapping dotfiles"

# ---- 1. Homebrew (macOS only) ---------------------------------------------
if [[ "$(uname -s)" == "Darwin" ]]; then
    if ! command -v brew >/dev/null 2>&1; then
        ui_step "installing Homebrew"
        # Download first (`bash -c "$(curl ...)"` runs an empty script when the
        # download fails) and give it the terminal: under `curl | bash` our
        # stdin is the rest of this script, which the installer must not read.
        brew_installer="$(mktemp)"
        if curl -fsSL --retry 2 https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh -o "$brew_installer" &&
            [ -s "$brew_installer" ]; then
            if { exec 3</dev/tty; } 2>/dev/null; then
                exec 3<&-
                /bin/bash "$brew_installer" </dev/tty || ui_skip "Homebrew install failed; the first apply retries it"
            else
                NONINTERACTIVE=1 /bin/bash "$brew_installer" </dev/null || ui_skip "Homebrew install failed; the first apply retries it"
            fi
        else
            ui_skip "could not download the Homebrew installer; continuing without it"
        fi
        rm -f "$brew_installer"
    else
        ui_skip "Homebrew already installed"
    fi

    # Ensure brew is on PATH for the rest of this script.
    if [[ -x /opt/homebrew/bin/brew ]]; then
        eval "$(/opt/homebrew/bin/brew shellenv)"
    elif [[ -x /usr/local/bin/brew ]]; then
        eval "$(/usr/local/bin/brew shellenv)"
    fi
fi

# ---- 2. git ------------------------------------------------------------------
# The dotfiles are a git checkout. macOS has git once the Command Line Tools
# are in (Homebrew installs them); on Linux, install it when it is missing.
if ! command -v git >/dev/null 2>&1; then
    ui_step "installing git"
    if command -v apt-get >/dev/null 2>&1; then
        sudo apt-get update -qq && sudo apt-get install -y -qq git
    elif command -v dnf >/dev/null 2>&1; then
        sudo dnf install -y -q git
    elif command -v pacman >/dev/null 2>&1; then
        sudo pacman -S --noconfirm --needed git
    elif command -v brew >/dev/null 2>&1; then
        brew install git
    fi
    if ! command -v git >/dev/null 2>&1; then
        printf '  ✗ git is not installed and could not be installed\n' >&2
        printf '    install git, then rerun this installer\n' >&2
        exit 1
    fi
fi

# ---- 3. The checkout ---------------------------------------------------------
# New machines keep it at ~/.dotfiles. A machine set up before v0.41 keeps the
# checkout it has (~/.local/share/chezmoi): nothing depends on the folder name.
# An existing checkout is fast-forwarded; stop rather than apply stale code.
LEGACY_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/chezmoi"
if [ -n "${DOTFILES_SOURCE:-}" ]; then
    SOURCE_DIR="$DOTFILES_SOURCE"
elif [ ! -d "$HOME/.dotfiles" ] && [ -d "$LEGACY_DIR/.git" ]; then
    SOURCE_DIR="$LEGACY_DIR"
else
    SOURCE_DIR="$HOME/.dotfiles"
fi
if [ -d "$SOURCE_DIR/.git" ]; then
    if git -C "$SOURCE_DIR" -c advice.diverging=false pull --ff-only --quiet; then
        ui_ok "updated the existing dotfiles checkout to $(git -C "$SOURCE_DIR" rev-parse --short HEAD)"
    else
        printf '  ✗ could not fast-forward %s (local changes or diverged history)\n' "$SOURCE_DIR" >&2
        printf '    resolve it with: git -C %s status, then rerun this installer\n' "$SOURCE_DIR" >&2
        exit 1
    fi
else
    ui_step "cloning github.com/${GITHUB_USER}/dotfiles into $SOURCE_DIR"
    if ! git clone --quiet "https://github.com/${GITHUB_USER}/dotfiles.git" "$SOURCE_DIR"; then
        printf '  ✗ could not clone github.com/%s/dotfiles\n' "$GITHUB_USER" >&2
        printf '    check the network and the account name, then rerun this installer\n' >&2
        exit 1
    fi
    ui_ok "cloned the dotfiles to $SOURCE_DIR"
fi
export DOTFILES_SOURCE="$SOURCE_DIR"

# ---- 4. The dotfiles CLI -----------------------------------------------------
# One binary renders the templates, writes the files and runs the hooks. Its
# installer downloads the newest release for this platform (checksum verified)
# and builds from the checkout with cargo when no release can be fetched.
BIN_DIR="${HOME}/.local/bin"
mkdir -p "$BIN_DIR"
export PATH="$BIN_DIR:$PATH"
# `dotfiles source-path` exists from v0.41, the first CLI that applies files
# itself; an older binary is replaced.
if dotfiles source-path >/dev/null 2>&1; then
    ui_skip "dotfiles CLI already installed ($(dotfiles version 2>/dev/null))"
elif sh "$SOURCE_DIR/cli/install.sh" >/dev/null && dotfiles source-path >/dev/null 2>&1; then
    ui_ok "installed the dotfiles CLI ($(dotfiles version 2>/dev/null)) into $BIN_DIR"
else
    printf '  ✗ could not install the dotfiles CLI\n' >&2
    printf '    see the reason with: sh %s/cli/install.sh\n' "$SOURCE_DIR" >&2
    printf '    (no release for this platform yet? install Rust from https://rustup.rs and rerun; it then builds from source)\n' >&2
    exit 1
fi

# ---- 5. Configure and apply --------------------------------------------------
# `dotfiles config` asks the setup questions that have no saved answer, saves
# them to ~/.config/dotfiles/config.toml, and applies. Every step runs: a
# failed hook is listed at the end and retried by the next apply.
#
# When this script is piped (curl | bash), stdin is the script itself, so the
# first-run questions would read garbage. Reattach stdin to the terminal when
# one exists; otherwise take every default.
has_tty=0
if [ -t 0 ]; then
    has_tty=1
elif { exec 3</dev/tty; } 2>/dev/null; then
    exec 3<&-
    has_tty=2
fi
interactive() { # <command...>: run with the terminal as stdin
    case "$has_tty" in
        1) "$@" ;;
        2) "$@" </dev/tty ;;
        *) return 1 ;;
    esac
}
dotfiles_run() { # <dotfiles args...>
    if [ "$has_tty" -ne 0 ]; then
        interactive dotfiles "$@"
    else
        dotfiles "$@" </dev/null
    fi
}

# First setup only: packs from --pack are saved without the packs question.
if [ "${#PACKS[@]}" -gt 0 ]; then
    DOTFILES_PACKS="$(IFS=,; printf '%s' ${PACKS[*]+"${PACKS[*]}"})"
    export DOTFILES_PACKS
fi
if [ "$ALLOW_DANGEROUS" -eq 1 ]; then
    export DOTFILES_ALLOW_DANGEROUS=1
fi

ui_step "applying github.com/${GITHUB_USER}/dotfiles"
apply_ok=1
if [ "$has_tty" -ne 0 ]; then
    dotfiles_run config || apply_ok=0
else
    ui_skip "no TTY; taking the default for every question"
    dotfiles_run config --defaults || apply_ok=0
fi

if [ "$apply_ok" -eq 0 ]; then
    ui_skip "some steps failed (listed above); everything else was applied"
    ui_skip "they retry on the next: dotfiles apply --hooks"
fi

# ---- 6. packs ---------------------------------------------------------------
# The first apply installs gh and gpg and tries to clone each pack. A private
# pack fails on a fresh laptop (gh signed out, no SSH key on GitHub), which
# only warns. Set up access once, then apply twice: the first apply clones,
# the second renders what the packs contain.

# Re-run on a machine that already had a config: --pack was not seeded by
# the setup questions, so add it now (a no-op when it is already in the list).
if [ "${#PACKS[@]}" -gt 0 ]; then
    rc=0
    allow=()
    [ "$ALLOW_DANGEROUS" -eq 0 ] || allow=(--allow-dangerous)
    dotfiles_run pack add ${allow[@]+"${allow[@]}"} ${PACKS[@]+"${PACKS[@]}"} || rc=$?
    [ "$rc" -eq 0 ] || [ "$rc" -eq 2 ] || ui_warn "could not add packs: ${PACKS[*]}"
fi

# Git packs whose clone is missing, one URL per line. Untrusted ones count
# too: before gh is signed in, the user's orgs are unknown, so an org pack
# looks untrusted until `dotfiles identity` runs. With `trusted`, only the
# packs that take effect (the ones an apply fetches).
missing_packs() {
    if [ "${1:-}" = trusted ]; then
        dotfiles pack list --missing --trusted 2>/dev/null || true
    else
        dotfiles pack list --missing 2>/dev/null || true
    fi
}

# The signed-in gh account and its orgs, whose packs are trusted (same file
# the sync-packs hook refreshes; written here so the next apply sees it).
refresh_owners() {
    local owners="$HOME/.local/share/dotfiles/github-owners" user orgs
    command -v gh >/dev/null 2>&1 || return 0
    user="$(gh api user --jq .login 2>/dev/null)" || return 0
    [ -n "$user" ] || return 0
    orgs="$(gh api user/orgs --paginate --jq '.[].login' 2>/dev/null || true)"
    mkdir -p "$(dirname "$owners")"
    printf '%s\n%s\n' "$user" "$orgs" >"$owners"
}

# A passphrase-protected key is unusable in the BatchMode ssh the pack sync
# uses until ssh-agent holds it; on macOS --apple-use-keychain also saves the
# passphrase so later applies (and the daily pack update) need no prompt.
load_ssh_key() {
    local key="$HOME/.ssh/github" fpr
    [ -f "$key" ] && [ -f "$key.pub" ] || return 0
    if [ -z "${SSH_AUTH_SOCK:-}" ]; then
        eval "$(ssh-agent -s)" >/dev/null || return 0
        started_agent=1
    fi
    fpr="$(ssh-keygen -lf "$key.pub" 2>/dev/null | awk '{print $2}')" || fpr=""
    if [ -n "$fpr" ] && ssh-add -l 2>/dev/null | grep -qF "$fpr"; then
        return 0
    fi
    ui_step "loading $key into ssh-agent (enter its passphrase if asked)"
    if [ "$(uname -s)" = Darwin ]; then
        interactive ssh-add --apple-use-keychain "$key" || interactive ssh-add "$key" || true
    else
        interactive ssh-add "$key" || true
    fi
}

started_agent=0
missing="$(missing_packs)"
if [ -n "$missing" ]; then
    ui_section "Packs"
    printf '%s\n' "$missing" | while IFS= read -r url; do ui_step "not fetched yet: $url"; done
    if [ "$has_tty" -eq 0 ]; then
        ui_warn "packs need GitHub access, which needs a terminal"
        ui_hint "run in a terminal: dotfiles identity && dotfiles apply --hooks && dotfiles apply --hooks"
    else
        ui_step "setting up GitHub access for the packs (opens a browser to sign in)"
        rc=0
        interactive dotfiles identity || rc=$?
        if [ "$rc" -ne 0 ] && [ "$rc" -ne 2 ]; then
            ui_warn "dotfiles identity did not finish; trying the packs anyway"
        fi
        refresh_owners
        load_ssh_key
        ui_step "applying again to fetch and install the packs"
        dotfiles_run apply --yes --hooks || true
        dotfiles_run apply --yes --hooks || apply_ok=0
        still="$(missing_packs trusted)"
        ignored="$(dotfiles pack list --untrusted 2>/dev/null || true)"
        if [ -n "$ignored" ]; then
            printf '%s\n' "$ignored" | while IFS= read -r spec; do
                [ -n "$spec" ] || continue
                ui_warn "$spec: not from you or your GitHub orgs; ignored"
                ui_hint "it would run code on this machine; review it, then: dotfiles pack add --allow-dangerous $spec"
            done
        fi
        if [ -z "$still" ]; then
            ui_ok "packs fetched and applied"
        else
            printf '%s\n' "$still" | while IFS= read -r url; do ui_warn "still cannot fetch $url"; done
            ui_hint "check this account can read it: git ls-remote <url>"
            ui_hint "org with SAML SSO: authorize the SSH key at https://github.com/settings/keys (Configure SSO)"
            ui_hint "then: dotfiles apply --hooks && dotfiles apply --hooks"
        fi
    fi
    if [ "$started_agent" -eq 1 ]; then
        ssh-agent -k >/dev/null 2>&1 || true
    fi
fi

ui_ok "done; open a new terminal to load the new shell config"
ui_skip "next: dotfiles identity (GitHub sign-in, SSH + GPG keys), dotfiles package (optional apps), dotfiles doctor"
