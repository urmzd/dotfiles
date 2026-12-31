#!/usr/bin/env bash
# Render the whole source tree for each machine type and platform without
# touching $HOME, then syntax-check every rendered hook. Catches template
# errors (bad keys, catalog.toml typos, an undefined name) before they reach a
# machine.
#
# Usage: .github/scripts/check.sh            (from the repo root)
#   DOTFILES_BIN=<path>   use this dotfiles binary instead of building cli/
set -euo pipefail

src="$(cd "$(dirname "$0")/../.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# The CLI is the renderer. Build it before HOME changes: cargo lives there.
dotfiles="${DOTFILES_BIN:-}"
if [ -z "$dotfiles" ]; then
    cargo build --quiet --manifest-path "$src/cli/Cargo.toml"
    dotfiles="$src/cli/target/debug/dotfiles"
fi

# Parse with the oldest bash a script can meet: macOS's /bin/bash 3.2 runs
# every `env bash` script on a fresh Mac before Homebrew installs bash 5.
shell=bash
[ "$(uname -s)" = Darwin ] && shell=/bin/bash

# Render with the floor shell too: put a `bash` that is /bin/bash first on PATH
# (what `#!/usr/bin/env bash` finds on a fresh Mac) and disable the switch to a
# newer bash.
export DOTFILES_BASH_FLOOR=1
if [ "$(uname -s)" = Darwin ]; then
    mkdir -p "$work/floor-bin"
    ln -sf /bin/bash "$work/floor-bin/bash"
    export PATH="$work/floor-bin:$PATH"
fi

# An empty HOME: no real config, packs or installed apps leak into a render.
export HOME="$work/home"
mkdir -p "$HOME"
unset XDG_CONFIG_HOME
export DOTFILES_SOURCE="$src"

# Each platform renders on every runner (DOTFILES_OS overrides detection).
# The Linux render reads /proc/meminfo through awk and the macOS render asks
# sysctl for hw.memsize; answer each on the other platform.
mkdir -p "$work/shim"
cat >"$work/shim/sysctl" <<'EOF'
#!/bin/sh
if [ "$*" = "-n hw.memsize" ] && [ "$(uname -s)" != Darwin ]; then
    echo 17179869184
    exit 0
fi
PATH="${PATH#*:}" exec sysctl "$@"
EOF
chmod +x "$work/shim/sysctl"
cat >"$work/shim/awk" <<'EOF'
#!/bin/sh
for arg in "$@"; do
    if [ "$arg" = /proc/meminfo ] && [ ! -r /proc/meminfo ]; then
        echo 17179869184
        exit 0
    fi
done
PATH="${PATH#*:}" exec awk "$@"
EOF
chmod +x "$work/shim/awk"
export PATH="$work/shim:$PATH"

render() { # <config> <os> <arch> <out dir>
    DOTFILES_CONFIG="$1" DOTFILES_OS="$2" DOTFILES_ARCH="$3" "$dotfiles" render "$4" 2>/dev/null ||
        DOTFILES_CONFIG="$1" DOTFILES_OS="$2" DOTFILES_ARCH="$3" "$dotfiles" render "$4"
}

history_rule="$(cat "$src/.dotfiles/templates/recall-history.md")"
[[ "$history_rule" == *'`recall-history`'* && "$history_rule" == *'`anycontext session search`'* ]] ||
    { echo "Missing history skill or search command in the shared rule" >&2; exit 1; }

for machine in personal work; do
    cfg="$work/$machine.toml"
    DOTFILES_CONFIG="$cfg" "$dotfiles" config --defaults --no-apply \
        --set "machine=$machine" --set "name=CI User" \
        --set "email=ci@example.com" --set "work_email=ci@work.example.com" \
        --set "github_username=ci-work" >/dev/null 2>&1 ||
        { echo "  ✗ dotfiles config failed for $machine" >&2; exit 1; }

    for platform in darwin/arm64 linux/amd64; do
        os="${platform%/*}"
        echo "==> $machine ($os)"
        out="$work/$machine-$os"
        render "$cfg" "$os" "${platform#*/}" "$out"
        echo "  ✓ rendered $(find "$out" -type f | wc -l | tr -d ' ') files"

        # Each host must receive the complete shared rule before skill selection.
        for rules in .codex/AGENTS.md .claude/CLAUDE.md .config/opencode/AGENTS.md; do
            [[ "$(cat "$out/home/$rules")" == *"$history_rule"* ]] ||
                { echo "Missing shared history rule in $rules" >&2; exit 1; }
        done

        for guide in PRODUCT.md DESIGN.md ARCHITECTURE.md; do
            [ -s "$src/$guide" ] && grep -Fq "($guide)" "$src/AGENTS.md" ||
                { echo "Missing or unlinked guide: $guide" >&2; exit 1; }
            if [ -e "$out/home/$guide" ]; then
                echo "Repository guide leaked into render: $guide" >&2
                exit 1
            fi
        done

        count=0
        while IFS= read -r script; do
            "$shell" -n "$script"
            count=$((count + 1))
        done < <(find "$out/hooks" -type f)
        echo "  ✓ $count hooks parse"

        DOTFILES_CONFIG="$cfg" DOTFILES_OS="$os" DOTFILES_ARCH="${platform#*/}" \
            "$dotfiles" --format json managed >"$work/managed.json"
        "$src/.github/scripts/lint-shell.sh" "$out" "$work/managed.json"
    done
done

# Packs: render once more with a stacked list (a repo folder, a whole repo,
# and a local folder), so every pack loop in the templates is exercised.
echo "==> work + packs"
# acme is trusted as the machine's own account; stranger/evil is not (and
# is not in allowed_packs), so it must not reach any rendered file.
sed -e 's|^packs = .*|packs = ["git@github.com:acme/dev-setup.git//backend-engineer", "https://github.com/acme/team.git", "~/my-overrides", "stranger/evil"]|' \
    -e 's|^github_username = .*|github_username = "acme"|' \
    -e 's|^allowed_packs = .*|allowed_packs = []|' \
    "$work/work.toml" >"$work/packs.toml"
grep -q 'stranger/evil' "$work/packs.toml"
grep -q '^allowed_packs = \[\]' "$work/packs.toml"
grep -q '^github_username = "acme"' "$work/packs.toml"
render "$work/packs.toml" darwin arm64 "$work/packs"
grep -q 'packs/dev-setup/backend-engineer/gitconfig' "$work/packs/home/.gitconfig"
if grep -rq 'packs/evil' "$work/packs/home"; then
    echo "  ✗ untrusted pack stranger/evil reached a rendered file" >&2
    exit 1
fi
grep -q 'stranger/evil: not from you' "$work/packs/hooks/sync-packs.sh"
echo "  ✓ rendered with 3 trusted packs; the untrusted one is left out"

# Themes: render every built-in theme, so a theme file that breaks a template
# (Ghostty, tmux, Neovim, ui.sh) fails here instead of on a machine.
echo "==> themes"
for theme_file in "$src"/themes/*.toml; do
    theme="$(basename "$theme_file" .toml)"
    sed "s|^theme = .*|theme = \"$theme\"|" "$work/personal.toml" >"$work/theme.toml"
    render "$work/theme.toml" darwin arm64 "$work/theme-$theme"
    grep -q "name = \"$theme\"" "$work/theme-$theme/home/.config/dotfiles/theme.toml"
    echo "  ✓ $theme renders"
done

# The upkeep script deletes build folders, so its limits are tested, with the
# same floor shell.
"$src/.github/scripts/test-maintain.sh"

# Guards: the render gate and the session cleanup hook, run for real.
"$src/.github/scripts/test-guards.sh"
