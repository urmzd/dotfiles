# Open an existing artifact or folder in the system viewer.
preview() {
  emulate -L zsh
  if [[ $# -ne 1 || -z ${1-} ]]; then
    print -u2 'Usage: preview <file-or-directory>'
    return 2
  fi

  local target=${1:a}
  if [[ ! -f $target && ! -d $target ]]; then
    print -ru2 -- "preview: no file or directory at $target"
    return 1
  fi

  if [[ $OSTYPE == darwin* ]]; then
    command open "$target"
  else
    command xdg-open "$target"
  fi
}
