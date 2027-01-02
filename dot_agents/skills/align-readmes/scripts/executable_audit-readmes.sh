#!/usr/bin/env bash
# Fleet README audit. Read-only. Prints one row per repo under ROOT.
# Usage: audit-readmes.sh [ROOT]   (default: ~/github)
set -euo pipefail

ROOT="${1:-$HOME/github}"
MAX_LINES=250

# First sentence on one line, without code marks or the last period, to compare.
first_sentence() { tr -d '`' | sed -E 's/&amp;/\&/g; s/\. .*$//; s/\.$//; s/^[[:space:]]+//; s/[[:space:]]+$//'; }

# The text that follows the h1 in the centered header, tags removed.
readme_tagline() {
  awk '/<\/h1>/ { seen = 1; next }
       seen { gsub(/<[^>]*>/, ""); if ($0 ~ /[^[:space:]]/) { print; exit } }' "$1"
}

{
printf '%s\n' "repo status identity hdr links tagline length badges em_dash tree quick_start skill_2nd license_last"
for dir in "$ROOT"/*/; do
  dir="${dir%/}"
  name="$(basename "$dir")"
  readme="$dir/README.md"
  [ -d "$dir/.git" ] || continue

  remote="$(git -C "$dir" remote get-url origin 2>/dev/null | sed -E 's#.*[:/]([^/]+/[^/]+)$#\1#; s#\.git$##' || true)"
  status="no-remote"; remote_ok="-"; description=""
  if [ -n "$remote" ]; then
    meta="$(gh repo view "$remote" --json nameWithOwner,isArchived,description --jq '"\(.nameWithOwner) \(.isArchived) \(.description // "")"' 2>/dev/null || echo "missing missing ")"
    read -r canonical archived description <<< "$meta" || true
    case "$archived" in
      true) status="ARCHIVED" ;;
      false) status="active" ;;
      *) status="MISSING" ;;
    esac
    # gh follows rename redirects: a remote mismatch means a stale remote URL,
    # a dir mismatch means the checkout folder predates a rename.
    if [ "$canonical" != "$remote" ]; then remote_ok="stale-remote:$canonical"
    elif [ "${canonical#*/}" != "$name" ]; then remote_ok="dir-is:${canonical#*/}"
    else remote_ok="ok"; fi
  fi

  if [ ! -f "$readme" ]; then
    printf '%s\n' "$name $status $remote_ok NO-README - - - - - - - - -"
    continue
  fi

  lines="$(wc -l < "$readme" | tr -d ' ')"
  hdr="$(head -5 "$readme" | grep -q '<h1 align="center">' && echo ok || echo MISSING)"
  top="$(head -40 "$readme")"
  if grep -q '<table align="center">' <<< "$top" && grep -q '<td.*<a href=.*<sub>' <<< "$top"; then links="table"
  elif grep -q '&middot;' <<< "$top"; then links="dots"
  else links="MISSING"; fi
  tagline="-"
  if [ -n "$description" ]; then
    [ "$(readme_tagline "$readme" | first_sentence)" = "$(first_sentence <<< "$description")" ] && tagline="ok" || tagline="DIFFERS"
  fi
  [ "$lines" -le "$MAX_LINES" ] && length="ok" || length="LONG:$lines"
  badges="$(grep -cE '<img src=[^>]*(badge|shields)' "$readme" || true)"
  em="$(grep -c $'—' "$readme" || true)"
  tree="$(grep -cE '├──|└──' "$readme" || true)"
  qs="$(grep -q '^## Quick Start' "$readme" && echo ok || echo MISSING)"
  sections="$(grep '^## ' "$readme" || true)"
  skill="$(echo "$sections" | tail -2 | head -1 | grep -q 'Agent Skill' && echo ok || echo no)"
  lic="$(echo "$sections" | tail -1 | grep -q 'License' && echo ok || echo no)"

  printf '%s\n' "$name $status $remote_ok $hdr $links $tagline $length $badges $em $tree $qs $skill $lic"
done
} | column -t
