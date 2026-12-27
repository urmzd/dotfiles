#!/usr/bin/env bash
# SessionEnd hook: stops the dev servers that a Claude Code session started and
# left running. Claude Code stops its own background tasks on exit, but a
# server started with `nohup ... &` outlives them (8 held 5.6 GB, 2026-12-25).
#
# Stops a process only when all of these hold:
#   - it is a dev server by name (vite, astro dev, next dev, ...). An open port
#     is not enough: a video render serves its own pages too.
#   - its CLAUDE_PID is this session's, or a Claude process that no longer
#     exists. A closed terminal or a crash may never fire SessionEnd.
#   - it is not in a container. There, CLAUDE_PID is a number of the container's
#     own, which says nothing about the processes here.
#   - it has no terminal, so a server you started in a pane is left alone.
#   - KEEP_DEV_SERVER is not set. Use `KEEP_DEV_SERVER=1 pnpm dev` to keep one.
#
# STOP_DEV_SERVERS_ONLY=<text> limits it to commands that contain the text. The
# tests use it, so they never touch a real server.
#
# Contract: https://code.claude.com/docs/en/hooks#sessionend
# It never fails, so it cannot delay an exit.
set -uo pipefail

input="$(cat 2>/dev/null || true)"
# /clear and /resume end the conversation, not the program. The servers keep
# the same CLAUDE_PID, so the real exit still finds them.
reason="$(printf '%s' "$input" | tr '\n' ' ' | sed -n 's/.*"reason"[[:space:]]*:[[:space:]]*"\([a-z_]*\)".*/\1/p')"
case "$reason" in clear | resume) exit 0 ;; esac

# The runtime, its options, then the program it runs. Only that program's name
# counts: a render that writes to .../vite is not a server.
run='^([^ ]*/)?(node|bun|deno|[Pp]ython[0-9.]*) ((-r|--require|--import|--loader|-C|--conditions) [^ ]+ |-[^ ]+ )*'
server="$run"'[^ ]*/((vite|webpack-dev-server|live-server|http-server)(\.m?js)?( |$)|(astro|next|nuxt|nuxi|storybook|wrangler|webpack|react-router)([/.][^ ]*)? (dev|serve)( |$))|^next-server|'"$run"'-m http\.server( |$)'
one_off='/vite(\.js)?( -[^ ]+( [^- ][^ ]*)?)* (build|optimize)( |$)'

# The environment of one process, one VAR=value per line. Empty when the
# system hides it (another user's process, or an Apple binary).
env_of() {
    if [ -r "/proc/$1/environ" ]; then
        tr '\0' '\n' <"/proc/$1/environ"
    else
        ps -Eww -o command= -p "$1" | tr ' ' '\n'
    fi 2>/dev/null
}

# The process table a process belongs to. Empty on a system that has only one.
table_of() { readlink "/proc/$1/ns/pid" 2>/dev/null; }

pids=()
cmds=()
while read -r pid tty cmd; do
    case "$tty" in '?' | '??') ;; *) continue ;; esac
    [[ "$cmd" =~ $server ]] || continue
    [[ "$cmd" =~ $one_off ]] && continue
    case "$cmd" in *"${STOP_DEV_SERVERS_ONLY:-}"*) ;; *) continue ;; esac
    [ "$(table_of "$pid")" = "$(table_of self)" ] || continue
    vars="$(env_of "$pid")"
    owner="$(sed -n 's/^CLAUDE_PID=\([0-9][0-9]*\)$/\1/p' <<<"$vars" | head -1)"
    [ -n "$owner" ] || continue
    grep -q '^KEEP_DEV_SERVER=.' <<<"$vars" && continue
    [ "$owner" = "${CLAUDE_PID:-}" ] || ! kill -0 "$owner" 2>/dev/null || continue
    kill -TERM "$pid" 2>/dev/null || continue
    echo "Stopped dev server $pid: $cmd"
    pids+=("$pid")
    cmds+=("$cmd")
done < <(ps -axww -o pid=,tty=,args= 2>/dev/null)

[ "${#pids[@]}" -gt 0 ] || exit 0

# A hung server ignores TERM. Check again in 5 seconds, in a process group of
# its own so the exit does not wait for it or take it down.
set -m
(
    sleep 5
    i=0
    while [ "$i" -lt "${#pids[@]}" ]; do
        [ "$(ps -ww -o args= -p "${pids[$i]}" 2>/dev/null)" = "${cmds[$i]}" ] && kill -KILL "${pids[$i]}"
        i=$((i + 1))
    done
) </dev/null >/dev/null 2>&1 &
exit 0
