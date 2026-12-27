---
name: reclaim-disk
description: >
  Find what fills the disk and free space without losing work: measure first,
  clear what a tool can rebuild, and ask before anything that may be the only
  copy. Use when the user says "clean up the disk", "clean up disk space",
  "identify space issues", "what is taking up space", "something is taking up
  a lot of space", "running out of space", "clear the cache", "prune docker",
  or when a build fails with "no space left on device". Do NOT use to sort or
  move personal files (use consolidate-files), to remove merged worktrees and
  branches only (use use-worktrees), or for a slow or hot machine with free
  disk (use diagnose-runtime).
allowed-tools: Bash, Read, Grep, Glob
user-invocable: true
metadata:
  title: Reclaim Disk
  category: maintenance
---

# Reclaim Disk

The request to clean up covers what a tool can rebuild. It does not cover the
only copy of anything.

## Steps

1. **Measure.** Record the free space, then size the usual places. Give each
   `du` a time limit and run them in parallel.

   ```bash
   df -h "$HOME" | tail -1
   du -sh ~/.cache ~/Library/Caches ~/.colima ~/go/pkg ~/.cargo ~/github/*/ /private/tmp 2>/dev/null | sort -rh | head -20
   docker system df 2>/dev/null
   ```

2. **Report the table first**: location, size, what it holds, and its class
   from the table below.

3. **Clear class A.** The request already covers it.

4. **Check class B, then clear what passes.** Say what you checked.

5. **Ask about class C**, one short list with sizes.

6. **Report** free space before and after from `df`, what you removed, and what
   you left with the reason.

| Class | What | How |
|---|---|---|
| **A: rebuilds itself** | Package and build caches | `go clean -cache`, `uv cache prune`, `brew cleanup`, `pnpm store prune` |
| **A** | Docker build cache and dangling images | `docker builder prune -f`, `docker image prune -f` |
| **B: check first** | `target/`, `node_modules/` | No process works there. `dotfiles clean --dry-run` lists them, but it does not check for running servers |
| **B** | Agent temp folders (`/private/tmp/claude-*`) | See below |
| **B** | Merged worktrees | `use-worktrees` skill: merged, clean, nothing unpushed |
| **B** | Tagged Docker images | Remove only what a registry or a Dockerfile can give back |
| **C: ask** | Docker volumes | They hold databases |
| **C** | Downloaded models, app data, Messages, Trash, anything in the user's folders | They may be slow or impossible to get back |

## Agent temp folders

These are often the largest item. They are also where a session keeps renders,
clones and downloads that exist nowhere else. For each session folder:

1. Check for a live process (`lsof +D` is slow, so match working directories
   with `lsof -d cwd`) and for files written today. If either is true, leave it.
2. For a git clone inside, look for commits and edits that no remote has.
3. For media and documents, look for a permanent copy by name and hash.
4. Copy what is unique to a permanent folder, check the copy, then delete.

Tell the user before a restart: macOS can empty `/private/tmp`.

## Never

- Never run `docker system prune --volumes`. The shell helper
  `disk_cleanup deep` runs it too.
- Never empty the Trash as a whole. List it first: it holds the user's items
  as well as yours.
- Never delete because "nothing is running". Check the processes.

## Gotchas

- A folder can measure larger than the disk. APFS copies share storage, so
  deleting them frees little. Trust `df`, not the sum of `du`.
- Deleted Docker images can leave their layers in the build cache. Clear that
  too, or the space does not come back.
- `brew services` starts Colima again after a plain `colima stop`.
- Free space can stay flat after a delete while a local Time Machine snapshot
  holds the blocks: `tmutil listlocalsnapshots /`.
- `maintain --last` shows the saved daily check, with the disk state.
