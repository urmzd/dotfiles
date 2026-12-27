#!/usr/bin/env bash
# Tests the guards that keep agent sessions from exhausting the machine:
#   dot_local/bin/executable_render-gate
#   dot_claude/hooks/executable_stop-dev-servers.sh
# Needs perl and node (both are on the CI runners). Touches only processes it
# started and a temporary folder.
set -uo pipefail

src="$(cd "$(dirname "$0")/../.." && pwd)"
gate="$src/dot_local/bin/executable_render-gate"
hook="$src/dot_claude/hooks/executable_stop-dev-servers.sh"
work="$(mktemp -d)"
started=()
cleanup() {
    [ "${#started[@]}" -gt 0 ] && kill -KILL ${started[@]+"${started[@]}"} 2>/dev/null
    rm -rf "$work"
}
trap cleanup EXIT

failures=0
ok() { echo "  ✓ $*"; }
bad() { echo "  ✗ $*" >&2; failures=$((failures + 1)); }
expect() { # <what> <wanted> <got>
    if [ "$2" = "$3" ]; then ok "$1"; else bad "$1: wanted '$2', got '$3'"; fi
}
for tool in perl node; do
    command -v "$tool" >/dev/null 2>&1 || { echo "  ✗ test-guards needs $tool" >&2; exit 1; }
done

echo "==> render-gate"
export RENDER_GATE_DIR="$work/gate"
unset RENDER_GATE RENDER_GATE_HELD RENDER_SLOTS RENDER_GATE_MAX_WAIT

"$gate" sh -c 'exit 75' 2>/dev/null
expect "keeps the command's exit status" 75 $?
"$gate" no-such-command-here 2>/dev/null
expect "reports a missing command" 127 $?
"$gate" 2>/dev/null
expect "needs a command" 64 $?

# Each fake render logs its start and end; a second start before the first end
# means both ran at once.
render='echo start >>"$0"; sleep 1; echo end >>"$0"'
"$gate" sh -c "$render" "$work/serial" & a=$!
"$gate" sh -c "$render" "$work/serial" 2>"$work/wait.err" & b=$!
wait "$a" "$b"
expect "runs two renders one after the other" "start end start end" "$(tr '\n' ' ' <"$work/serial" | sed 's/ $//')"

RENDER_SLOTS=2 "$gate" sh -c "$render" "$work/both" & a=$!
RENDER_SLOTS=2 "$gate" sh -c "$render" "$work/both" & b=$!
wait "$a" "$b"
expect "runs two at once with RENDER_SLOTS=2" "start start end end" "$(tr '\n' ' ' <"$work/both" | sed 's/ $//')"

expect "lets a render start another render" "inner" "$("$gate" "$gate" echo inner)"

"$gate" sleep 30 & holder=$!
started+=("$holder")
sleep 0.5
expect "gives up waiting after the limit" "ran" "$(RENDER_GATE_MAX_WAIT=1 "$gate" echo ran 2>"$work/late.err")"
grep -q "waiting for a render to finish: $holder sleep 30" "$work/late.err" && ok "names the render it waits for" || bad "names the render it waits for: $(cat "$work/late.err")"
expect "skips the gate with RENDER_GATE=off" "ran" "$(RENDER_GATE=off "$gate" echo ran)"
kill -KILL "$holder"
wait "$holder" 2>/dev/null
expect "frees the slot of a killed render" "" "$("$gate" true 2>&1)"

echo "==> stop-dev-servers"
# Fake servers with real names. TERM is ignored when the last argument says so.
fake='if (process.argv.includes("--hang")) process.on("SIGTERM", () => {}); require("net").createServer().listen(0, "127.0.0.1", () => require("fs").writeFileSync(process.env.READY, "")); setTimeout(() => process.exit(), 60000);'
for f in vite/bin/vite.js astro/bin/astro.mjs render/render.js; do
    mkdir -p "$work/node_modules/$(dirname "$f")"
    printf '%s\n' "$fake" >"$work/node_modules/$f"
done
# An .mjs file has no require().
printf '%s\n' 'import { createRequire } from "node:module"; const require = createRequire(import.meta.url);' "$fake" >"$work/node_modules/astro/bin/astro.mjs"

launch() { # <env assignments> -- <script> [args]; sets $launched
    local vars=()
    while [ "$1" != -- ]; do vars+=("$1"); shift; done
    shift
    local script="$1"
    shift
    rm -f "$work/ready"
    # A session of its own, so it has no terminal even when a person runs this.
    env -u CLAUDE_PID -u KEEP_DEV_SERVER ${vars[@]+"${vars[@]}"} READY="$work/ready" \
        perl -MPOSIX -e 'fork and exit; setsid; open my $f, ">", shift; print $f $$; close $f; exec @ARGV' \
        "$work/pid" node "$work/node_modules/$script" "$@" </dev/null >/dev/null 2>&1
    for _ in $(seq 1 100); do [ -e "$work/ready" ] && break; sleep 0.1; done
    launched="$(cat "$work/pid")"
    started+=("$launched")
    [ -e "$work/ready" ] || bad "test server did not start: $script"
}
# A killed process stays in the table until its parent collects it, and kill -0
# still finds it. In a container that can take seconds, so read its state.
state() { case "$(ps -o stat= -p "$1" 2>/dev/null)" in '' | *Z*) echo stopped ;; *) echo running ;; esac; }

# A live process stands in for this session's Claude, one for another live
# session, and an ended one for a crash.
sleep 60 & mine=$!
sleep 60 & other=$!
started+=("$mine" "$other")
sh -c 'exit 0' & gone=$!
wait "$gone"

launch CLAUDE_PID="$mine" -- vite/bin/vite.js --port 5190; vite=$launched
launch CLAUDE_PID="$mine" -- astro/bin/astro.mjs dev --port 4321; astro=$launched
launch CLAUDE_PID="$mine" -- vite/bin/vite.js --hang; hung=$launched
launch CLAUDE_PID="$gone" -- vite/bin/vite.js; crashed=$launched
launch CLAUDE_PID="$other" -- vite/bin/vite.js; theirs=$launched
launch CLAUDE_PID="$mine" KEEP_DEV_SERVER=1 -- vite/bin/vite.js; kept=$launched
launch CLAUDE_PID="$mine" -- vite/bin/vite.js build; build=$launched
launch CLAUDE_PID="$mine" -- render/render.js; video=$launched
# A server's name in another argument does not make a server.
launch CLAUDE_PID="$mine" -- render/render.js --out "$work/out/vite"; named=$launched
launch CLAUDE_PID="$mine" -- vite/bin/vite.js --mode production build; modebuild=$launched
launch CLAUDE_PID="$mine" -- vite/bin/vite.js --mode production; modeserver=$launched
launch -- vite/bin/vite.js; manual=$launched
# As in a container: a process table of its own, where $gone is another session.
inside=""
if unshare --user --map-root-user --pid --fork true 2>/dev/null; then
    rm -f "$work/ready"
    env CLAUDE_PID="$gone" READY="$work/ready" setsid unshare --user --map-root-user --pid --fork \
        sh -c 'node "$0" --contained; :' "$work/node_modules/vite/bin/vite.js" </dev/null >/dev/null 2>&1 &
    for _ in $(seq 1 100); do [ -e "$work/ready" ] && break; sleep 0.1; done
    inside="$(ps -axww -o pid=,args= | awk '/ --contained$/ && $2 ~ /node$/ { print $1; exit }')"
    started+=("$inside")
fi

# STOP_DEV_SERVERS_ONLY keeps the hook away from real servers on this machine.
run_hook() { printf '{"hook_event_name":"SessionEnd","reason":"%s"}' "$1" | CLAUDE_PID="$mine" STOP_DEV_SERVERS_ONLY="$work" "$hook"; }

for reason in clear resume; do
    run_hook "$reason" >/dev/null
    expect "leaves servers alone on /$reason" running "$(state "$vite")"
done

begin=$SECONDS
run_hook prompt_input_exit >"$work/hook.out"
expect "exits 0" 0 $?
[ $((SECONDS - begin)) -le 3 ] && ok "does not delay the exit" || bad "took $((SECONDS - begin))s"
sleep 1
expect "stops this session's vite" stopped "$(state "$vite")"
expect "stops this session's astro dev" stopped "$(state "$astro")"
expect "stops a server whose session crashed" stopped "$(state "$crashed")"
expect "leaves another live session's server" running "$(state "$theirs")"
expect "leaves a KEEP_DEV_SERVER server" running "$(state "$kept")"
expect "leaves a build" running "$(state "$build")"
expect "leaves a build with options before the command" running "$(state "$modebuild")"
expect "leaves a program that only names a server in an argument" running "$(state "$named")"
expect "stops a server with options" stopped "$(state "$modeserver")"
expect "leaves a video render that serves pages" running "$(state "$video")"
expect "leaves a server no session started" running "$(state "$manual")"
if [ -n "$inside" ]; then
    expect "leaves a server in a container" running "$(state "$inside")"
else
    echo "  - not tested here: a server in a container (needs Linux user namespaces)"
fi
for _ in $(seq 1 80); do [ "$(state "$hung")" = stopped ] && break; sleep 0.1; done
expect "force-stops a server that ignores TERM" stopped "$(state "$hung")"

if [ "$failures" -gt 0 ]; then
    echo "  ✗ $failures guard test(s) failed" >&2
    exit 1
fi
