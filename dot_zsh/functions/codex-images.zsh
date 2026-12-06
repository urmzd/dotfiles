# Opt in to inline images for one fullscreen Codex session.
codex-images() {
  emulate -L zsh
  if [[ -z ${TMUX-} || -z ${TMUX_PANE-} ]]; then
    command codex "$@"
    return $?
  fi

  local pane=$TMUX_PANE previous exit_code
  previous=$(command tmux show-options -pqv -t "$pane" allow-passthrough) || return 1
  command tmux set-option -p -t "$pane" allow-passthrough all || return 1

  {
    command codex -c tui.fullscreen_transcript=true -c 'tui.alternate_screen="always"' "$@"
    exit_code=$?
  } always {
    if [[ -n $previous ]]; then
      command tmux set-option -p -t "$pane" allow-passthrough "$previous"
    else
      command tmux set-option -pu -t "$pane" allow-passthrough
    fi
  }
  return "$exit_code"
}
