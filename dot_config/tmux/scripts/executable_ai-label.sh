#!/usr/bin/env bash
# Label tmux windows and panes with a short summary of what each one does.
#
#   ai-label.sh daemon         loop for the life of the tmux server (tmux.conf)
#   ai-label.sh window <id>    relabel one window now (prefix + A)
#
# Each tick captures the tail of every pane in a window and asks a small
# Claude model (claude -p) for one label per pane and one for the window.
# Labels go into user options: @ai_window_label on the window and
# @ai_pane_label on each pane. tmux.conf shows them in the status line and
# the pane borders. Window names (#W) never change, so targeting by name
# stays stable. A window is sent again only when its content changed.
#
# Options (set -g in tmux.conf):
#   @ai_label_enabled   on | off   checked every tick (default on)
#   @ai_label_interval  seconds    time between ticks (default 120)
#   @ai_label_model     model      model alias for claude -p (default haiku)
set -u

command -v claude >/dev/null 2>&1 || exit 0

opt() { # <option> <default>
    local v
    v=$(tmux show -gqv "$1" 2>/dev/null)
    printf '%s' "${v:-$2}"
}

# Keep labels short and inert inside tmux formats (no #, comma, or braces).
clean() {
    printf '%s' "$1" | tr -cd 'A-Za-z0-9 :/._+-' | sed 's/^ *//; s/ *$//' | cut -c1-28
}

read -r -d '' PROMPT <<'EOF' || true
You label tmux panes so a person can tell them apart at a glance.
Input: each pane starts with "=== pane <id> | <command> | <directory>",
followed by the last lines on its screen.
For each pane, write a label of 1 to 4 words that names the task and its
state. Examples: "cargo tests failing", "editing lexer.rs", "claude: auth
refactor", "claude waiting", "dev server :3000", "idle shell".
Then write a label of 1 to 3 words for the work the whole window shares.
Output only these lines, with a tab after the id, and nothing else:
window<TAB><window label>
<pane id><TAB><pane label>
EOF

label_window() { # <window id> [force]
    local wid=$1 force=${2:-} panes p blob hash out line id label
    panes=$(tmux list-panes -t "$wid" -F '#{pane_id}' 2>/dev/null) || return 0
    blob=""
    for p in $panes; do
        blob="$blob
=== pane $p | $(tmux display -p -t "$p" '#{pane_current_command} | #{pane_current_path}')
$(tmux capture-pane -p -J -t "$p" -S -80 2>/dev/null | grep -v '^[[:space:]]*$' | tail -n 30 | cut -c1-200)"
    done

    # Digits are left out of the hash so clocks and spinners do not count as change.
    hash=$(printf '%s' "$blob" | tr -d '0-9' | shasum | cut -c1-16)
    if [ -z "$force" ] && [ "$hash" = "$(tmux show -wqv -t "$wid" @ai_label_hash 2>/dev/null)" ]; then
        return 0
    fi

    # Run outside tmux and without user settings, so agent hooks do not fire.
    out=$(cd / && printf '%s\n' "$blob" | env -u TMUX -u TMUX_PANE \
        claude -p --model "$(opt @ai_label_model haiku)" \
        --setting-sources "" --tools "" --strict-mcp-config \
        --no-session-persistence "$PROMPT" 2>/dev/null) || return 0

    while IFS= read -r line; do
        id=${line%%[[:space:]]*}
        label=$(clean "${line#"$id"}")
        [ -n "$label" ] || continue
        case "$id" in
            window) tmux set -w -t "$wid" @ai_window_label "$label" ;;
            %*) tmux set -p -t "$id" @ai_pane_label "$label" 2>/dev/null ;;
        esac
    done <<EOF
$out
EOF
    tmux set -w -t "$wid" @ai_label_hash "$hash"
}

daemon() {
    local pid w
    pid=$(tmux show -gqv @ai_label_pid 2>/dev/null)
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
        exit 0
    fi
    tmux set -g @ai_label_pid $$
    while tmux list-sessions >/dev/null 2>&1; do
        if [ "$(opt @ai_label_enabled on)" = on ]; then
            for w in $(tmux list-windows -a -F '#{window_id}' 2>/dev/null); do
                label_window "$w"
            done
        fi
        sleep "$(opt @ai_label_interval 120)"
    done
}

case "${1:-}" in
    daemon) daemon ;;
    window) label_window "${2:?usage: ai-label.sh window <window id>}" force ;;
    *) echo "usage: ai-label.sh daemon | window <window id>" >&2; exit 2 ;;
esac
