---
name: consolidate-files
description: >
  Bring scattered files, folders, notes or repositories into one place and one
  naming scheme: list what exists, agree on a move plan, move without loss,
  and repair every reference to the old path. Use when the user says
  "consolidate them", "put them where they belong", "organize my downloads",
  "clean up this folder", "move these into documents", "rename them
  consistently", "merge these two folders", "one place for everything", or
  "archive the old ones". Do NOT use to free disk space (use reclaim-disk), to
  merge pull requests (use land), or to restructure the docs of one repository
  (use sync-docs or scaffold-docs).
allowed-tools: Bash, Read, Grep, Glob, Edit, Write
user-invocable: true
metadata:
  title: Consolidate Files
  category: workflow
---

# Consolidate Files

Moves are easy. The damage comes from overwritten names, broken paths and
"duplicates" that were not the same.

## Steps

1. **List everything in scope**: path, size, date, and what the item is. Read
   the folder's own `README`, `AGENTS.md` or index first. It may already define
   the layout.

2. **Follow the layout that exists.** Look at how the target folder names
   things and copy that. Propose a new scheme only when there is none.

3. **Write the plan as a table**: from, to, and why. Mark each row move, merge,
   duplicate, or ask. Show it when it has more than ten rows or renames a
   folder that other things use. Otherwise continue.

4. **Find who uses the old paths.** Search scripts, configs, notes and running
   processes for each folder that moves:

   ```bash
   rg -l --hidden -F "<old path>" <folders that could use it>
   lsof -d cwd 2>/dev/null | grep -F "<old path>"
   ```

   If another session or app is using it, wait for a gap or ask.

5. **Move, never overwrite.** `mv -n` keeps an existing file. In a git
   repository, use `git mv`. For a synced folder (iCloud, Google Drive), let
   the files download first.

6. **Repair references** found in step 4, then update the index.

7. **Verify and report.** File count and total size match before and after.
   Report a short table of what went where, then what needs an answer.

## Rules

- **A duplicate is a matching hash**, not a matching name or size. Keep the
  copy in the better place, and move the other to the Trash.
- **Never delete in this skill.** The Trash is the last stop, and the user
  empties it.
- **Unknown stays visible.** Name it `unknown` in the scheme and list it as a
  question. Do not guess a date, a person or a place.
- **Secrets do not get filed.** Recovery codes, keys and client files go to the
  password manager (`manage-secrets`), with no value printed.
- **One owner for each fact.** When two notes merge, keep one and link to it.

## Repositories

- Rename: change the remote, the local folder, the links and the package names
  in one pass. A clean switch is better than two names.
- Archive: confirm that every branch is on the remote, put the reason in the
  README, then archive. Remove the local clone last.

## Gotchas

- `mv` across disks is a copy and a delete. An interrupted move leaves half in
  each place. Compare before you continue.
- macOS file systems ignore case by default. `Photos` and `photos` are the same
  folder, so a rename that changes only case needs a middle name.
- Agent memory and skills hold file paths too. Search `~/.claude`, `~/.codex`
  and `~/.agents` when a well-known folder moves.
