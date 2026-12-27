#!/usr/bin/env bash
# Tests for ~/.local/bin/maintain, on made-up repositories in a temp HOME with
# stand-ins for gh, dotfiles, anycontext, df and osascript. Nothing real is
# read, and no network is used.
set -uo pipefail

src="$(cd "$(dirname "$0")/../.." && pwd)"
work="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$work"' EXIT
export HOME="$work/home" XDG_STATE_HOME="$work/state"
export MAINTAIN_ROOTS="$HOME/code" MAINTAIN_STATUS_SCRIPT="$src/dot_agents/skills/work-status/scripts/executable_status.sh"
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.com GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.com
mkdir -p "$HOME/code" "$work/bin" "$XDG_STATE_HOME"
export PATH="$work/bin:$PATH"
maintain="$src/dot_local/bin/executable_maintain"
report="$XDG_STATE_HOME/dotfiles/maintenance/report.md"

fails=0 count=0
check() { # <label> <command...>
    count=$((count + 1))
    if "${@:2}" >/dev/null 2>&1; then echo "  ✓ $1"; else echo "  ✗ $1" >&2; fails=$((fails + 1)); fi
}
absent() { [ ! -e "$1" ]; }
lacks() { ! grep -q "$1" "$2"; }
stub() { printf '#!/bin/sh\n%s\n' "$2" >"$work/bin/$1"; chmod +x "$work/bin/$1"; }

stub gh 'case "$*" in "run list"*) echo "$FAKE_CI" ;; esac'
stub dotfiles 'case "$*" in doctor*) echo "[{\"check\":\"cli\",\"level\":\"warn\",\"detail\":\"old | version\",\"fix\":\"dotfiles update\"}]" ;; esac'
stub anycontext 'echo "[]"'
stub osascript 'echo "$*" >>"$NOTES"'
stub df 'echo header; echo "disk 100 50 $FAKE_FREE_KB 50% /"'
export NOTES="$work/notes" FAKE_CI="" FAKE_FREE_KB=$((100 * 1048576))
: >"$NOTES"

old=202001010000
# A checkout nobody has touched since 2020, with both kinds of build folder.
make_repo() {
    local d="$HOME/code/$1"
    git init -q -b main "$d"
    printf 'target/\nnode_modules/\n' >"$d/.gitignore"
    echo '{}' >"$d/package.json"
    mkdir -p "$d/target/debug" "$d/node_modules/x" "$d/.github/workflows"
    echo tag >"$d/target/CACHEDIR.TAG"
    echo keep >"$d/.github/workflows/ci.yml"
    git -C "$d" add -A && git -C "$d" commit -qm first
    git -C "$d" update-ref refs/remotes/origin/main HEAD
    git -C "$d" symbolic-ref refs/remotes/origin/HEAD refs/remotes/origin/main
    find "$d/target" "$d/node_modules" "$d/.git/logs/HEAD" -exec touch -t "$old" {} +
}
for name in idle recent edited busy plain named ran outer; do make_repo "$name"; done
touch "$HOME/code/recent/.git/logs/HEAD"
echo change >>"$HOME/code/edited/package.json"
rm "$HOME/code/plain/target/CACHEDIR.TAG" && touch -t "$old" "$HOME/code/plain/target"
(cd "$HOME/code/busy" && exec sleep 60) &
sleepers=($!)
# Started from elsewhere: only the arguments, or only the program file, name the
# checkout.
(cd / && exec tail -f "$HOME/code/named/package.json") >/dev/null &
sleepers+=($!)
# Built here, because macOS may refuse to run a copy of its own programs.
echo 'int main(void) { return (int)sleep(60); }' |
    cc -include unistd.h -x c - -o "$HOME/code/ran/target/debug/server" && find "$HOME/code/ran/target" -exec touch -t "$old" {} +
(cd / && exec -a server "$HOME/code/ran/target/debug/server") &
sleepers+=($!)
trap 'kill "${sleepers[@]}" 2>/dev/null; wait "${sleepers[@]}" 2>/dev/null; rm -rf "$work"' EXIT
# A worktree in use inside an idle checkout that ignores its folder.
echo .claude/ >>"$HOME/code/outer/.git/info/exclude"
git -C "$HOME/code/outer" worktree add -q "$HOME/code/outer/.claude/worktrees/feat" -b feat
touch -t "$old" "$HOME/code/outer/.git/logs/HEAD"
mkdir -p "$HOME/code/outer/.claude/worktrees/feat/node_modules/x"
find "$HOME/code/outer/.claude/worktrees/feat/node_modules" -exec touch -t "$old" {} +
# One worktree deleted long ago, one only away since today.
git -C "$HOME/code/idle" worktree add -q "$work/gone" -b gone && rm -rf "$work/gone"
touch -t "$old" "$HOME/code/idle/.git/worktrees/gone/index"
git -C "$HOME/code/idle" worktree add -q "$work/away" -b away && mv "$work/away" "$work/unmounted"

echo "==> maintain"
"$maintain" >"$work/out" 2>&1
check "a plain check saves nothing" absent "$report"
check "a plain check removes nothing" test -d "$HOME/code/idle/target"
check "doctor warnings are reported, with | escaped" grep -Fq 'cli: old \| version' "$work/out"
check "enough disk is not a finding" lacks '^| disk' "$work/out"

"$maintain" --scheduled >"$work/out" 2>&1
check "the scheduled run saves the report" test -s "$report"
check "records of deleted worktrees are dropped" grep -q 'Dropped 1 records.*idle' "$report"
mv "$work/unmounted" "$work/away"
check "a worktree that was only away still works" git -C "$work/away" status
check "builds stay while there is disk" test -d "$HOME/code/idle/target"
check "the first findings notify" grep -q 'maintain --last' "$NOTES"

: >"$NOTES"
"$maintain" --scheduled >/dev/null 2>&1
check "unchanged findings do not notify again" test ! -s "$NOTES"

export FAKE_FREE_KB=$((5 * 1048576)) FAKE_CI="Release"
"$maintain" --scheduled >/dev/null 2>&1
check "a small build folder is not worth removing" test -d "$HOME/code/idle/target"
export MAINTAIN_MIN_BUILD_MB=0
: >"$NOTES" && rm "$XDG_STATE_HOME/dotfiles/maintenance/findings.tsv"
"$maintain" --scheduled >/dev/null 2>&1
check "low disk is reported" grep -q '5 GB free' "$report"
check "a red default branch is reported" grep -q 'idle main is red: Release' "$report"
check "changed findings notify" test -s "$NOTES"
check "an idle Rust build is removed" absent "$HOME/code/idle/target"
check "idle node_modules is removed" absent "$HOME/code/idle/node_modules"
check "the removal is in the report" grep -q 'Removed ~/code/idle/target' "$report"
check "source files stay" test -f "$HOME/code/idle/package.json"
check "a recent commit protects builds" test -d "$HOME/code/recent/target"
check "an uncommitted edit protects builds" test -d "$HOME/code/edited/target"
check "a running process protects builds" test -d "$HOME/code/busy/target"
check "a process that names the checkout protects builds" test -d "$HOME/code/named/target"
check "a program run from target/ protects builds" test -d "$HOME/code/ran/target"
check "a worktree in use inside an idle checkout keeps its node_modules" test -d "$HOME/code/outer/.claude/worktrees/feat/node_modules"
check "the idle checkout around it is still cleaned" absent "$HOME/code/outer/node_modules"
check "a target/ no tool made is kept" test -d "$HOME/code/plain/target"

: >"$NOTES"
FAKE_FREE_KB=$((6 * 1048576)) "$maintain" --scheduled >/dev/null 2>&1
check "another amount of free space is not a new finding" test ! -s "$NOTES"
check "the report has the new amount" grep -q '6 GB free' "$report"

stub gh 'case "$*" in "run list"*) case "$PWD" in */recent) exit 1 ;; esac; echo "$FAKE_CI" ;; esac'
"$maintain" >"$work/out" 2>&1
check "one unreadable repository does not hide a red one" grep -q 'idle main is red: Release' "$work/out"
check "the unreadable one is still reported" grep -q '| ci | this check could not run' "$work/out"
MAINTAIN_ROOTS="$work/none" "$maintain" >"$work/out" 2>&1
check "no repositories is not a failed check" lacks '| \(ci\|work\) | this check could not run' "$work/out"

stub gh 'case "$*" in "pr list"*) [ -n "$(git remote)" ] && [ "$PWD" != "$BROKEN" ] || { echo "no git remotes found" >&2; exit 1; } ;; esac'
"$maintain" >"$work/out" 2>&1
check "a repository with no remote is not a failed check" lacks '| work | this check could not run' "$work/out"
git -C "$HOME/code/recent" remote add origin "$work/none"
BROKEN="$HOME/code/recent" "$maintain" >"$work/out" 2>&1
check "a remote that cannot be read is one" grep -q '| work | this check could not run' "$work/out"

export MAINTAIN_TEMP_ROOT="$work/temp" && mkdir -p "$work/temp/claude-501"
"$maintain" >"$work/out" 2>&1
check "a small agent temp folder is not a finding" lacks 'agent temp folder' "$work/out"
stub du 'kill -ALRM $$' # what the time limit does to it
"$maintain" >"$work/out" 2>&1
check "an agent temp folder too large to measure is a finding" grep -q 'claude-501 could not be measured' "$work/out"
rm "$work/bin/du"

stub anycontext 'exit 1'
"$maintain" >"$work/out" 2>&1
check "a check that cannot run says so" grep -q '| skills | this check could not run' "$work/out"
check "--last prints the saved report" grep -q 'Maintenance report' <("$maintain" --last)
touch -t "$old" "$report"
"$maintain" --last >/dev/null 2>"$work/err"
check "--last warns when the job has stopped" grep -q 'more than 2 days old' "$work/err"
"$maintain" --nope >/dev/null 2>&1
check "an unknown option exits 2" test $? -eq 2
check "--help explains the repairs" grep -q 'Safe repairs' <("$maintain" --help)

echo "  $((count - fails)) of $count checks pass"
exit "$((fails > 0))"
