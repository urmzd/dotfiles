---
name: migrate-machine
description: >
  Carry a machine set up by urmzd/dotfiles across a change that could break
  it: the move from chezmoi to the dotfiles CLI (v0.41), or any update the
  user wants previewed first. Preflight, preview without touching the machine,
  apply files before hooks, verify, and roll back. Use when the user says
  "move this machine off chezmoi", "migrate my dotfiles", "move my checkout
  to ~/.dotfiles", "update carefully",
  "show me what the update will change first", "the update broke my shell,
  undo it", or when `dotfiles` reports "still in the chezmoi layout" or "needs
  a newer dotfiles CLI". Do NOT use for a routine update with no preview
  (`dotfiles update`; use manage-machine), for installing or removing tools
  (use manage-machine), for editing templates or hooks in the checkout (use
  dotfiles), or for a known shell/nvim/gpg error signature (use
  triage-dotfiles-env).
allowed-tools: Read, Bash(dotfiles *), Bash(git -C *), Bash(command -v *)
---

# Migrate a machine without breaking it

The `dotfiles` CLI applies the checkout to `$HOME`. An update changes three
things in order: the **CLI**, the **checkout**, then the **machine**. Only the
last step can break a shell, and it is the only step that is hard to undo. So:
look before each step, apply files before hooks, and stop at the first result
you cannot explain.

```
CLI (dotfiles self-update) -> checkout (git pull) -> files (apply --no-hooks) -> hooks (apply)
        safe                     safe: nothing applied     backed up              installs software
```

## Rules

- Run one step, read its output, then run the next. Do not chain them.
- Never pass `--force` and never delete anything unless the user says so.
- A step that fails changes nothing later: every command here is safe to run again.
- Exit code 2 means "nothing to do". It is not a failure.

## 1. Which case is this

| Check | Result | Go to |
|---|---|---|
| `command -v dotfiles` | missing | Tell the user to run the bootstrap: `curl -fsSL https://raw.githubusercontent.com/urmzd/dotfiles/main/install.sh \| bash` |
| `dotfiles source-path` | fails with "unrecognized subcommand" | The CLI is older than v0.41. Run `dotfiles self-update`, then check again |
| `ls ~/.config/dotfiles/config.toml` | missing, and `~/.config/chezmoi/chezmoi.toml` exists | **Move off chezmoi** (section 2) |
| `ls ~/.config/dotfiles/config.toml` | exists | **Careful update** (section 3) |

Set `SRC` to the checkout for the commands below: the output of
`dotfiles source-path` (new machines: `~/.dotfiles`; machines set up before
v0.41: `~/.local/share/chezmoi`).

## 2. Move off chezmoi

The first `dotfiles` command on such a machine converts
`~/.config/chezmoi/chezmoi.toml` into `~/.config/dotfiles/config.toml` and
carries over chezmoi's record of written files and scripts already run.
chezmoi's own files are only read.

1. Check the checkout is clean: `git -C "$SRC" status --porcelain` prints nothing. If it prints files, stop and show them to the user.
2. Pull the new layout: `git -C "$SRC" pull --ff-only`. Then `git -C "$SRC" show HEAD:.dotfiles/engine.toml` must print a `format` line.
3. Preview. Nothing is saved: `dotfiles --dry-run plan`. Then `dotfiles --dry-run diff` for the file contents.
4. Read the preview against the table below. Show the user anything that is not expected.
5. Move and write the files, with no hooks: `dotfiles apply --yes --no-hooks`.
6. Run `dotfiles plan`. If it lists hooks, run them: `dotfiles apply --yes`.
7. Verify (section 4).
8. Only after verification, and only if the user wants it: tell them they can delete `~/.config/chezmoi` and the chezmoi binary (`brew uninstall chezmoi`, or `~/.local/bin/chezmoi`). Do not delete them yourself.

| In the preview | Meaning |
|---|---|
| "carried over chezmoi's record of N files" | The move can tell a hand edit from a stale file |
| "N setup hooks already ran under chezmoi and will not run again" | One-time installers stay done |
| Files that change only in comments (`chezmoi` becomes `dotfiles`), and `~/.config/dotfiles/theme.toml` | Expected on the first apply |
| `- ~/.config/dotfiles/chezmoi-bridge` | Expected: the hand-off marker is removed |
| A file marked "edited on this machine" | Kept as it is. See section 5 |
| A hook under "Hooks (n to run)" | Its inputs changed (package selection, catalog). It will install or configure something: tell the user which |
| "Could not render" | A template error. Stop. Do not apply. Report it |

### Move the checkout to ~/.dotfiles (optional)

The move off chezmoi leaves the checkout at `~/.local/share/chezmoi`. That
works: nothing depends on the folder name, and `ccd` follows
`dotfiles source-path`. New machines use `~/.dotfiles`. Move the checkout
only when the user asks. These commands change the machine, so print them for
the user to run.

1. Check the checkout is clean: `git -C "$SRC" status --porcelain` prints nothing.
2. Check every worktree branch is pushed or merged: `git -C "$SRC" worktree list`. Show the user any that is not.
3. Ask the user to close each terminal, editor and agent session that is open inside the checkout.
4. Check that `dotfiles source-path` points to `~/.local/share/chezmoi`.
5. Print this command for the user to run:

   ```sh
   sh <<'SH'
   set -e
   checkout="$HOME/.dotfiles"
   if [ -e "$checkout" ] || [ -L "$checkout" ]; then
     printf '%s\n' "Destination already exists: $checkout" >&2
     exit 1
   fi
   mv "$HOME/.local/share/chezmoi" "$checkout"
   git -C "$checkout" worktree repair
   for worktree in "$checkout"/.worktrees/*; do
     [ -f "$worktree/.git" ] || continue
     git -C "$checkout" worktree repair "$worktree"
   done
   sed -i.bak 's|^source = "~/\.local/share/chezmoi"|source = "~/.dotfiles"|' "$HOME/.config/dotfiles/config.toml"
   SH
   ```

6. Verify: `dotfiles source-path` prints `~/.dotfiles`, and `git -C ~/.dotfiles worktree list` shows the new paths.
7. Tell the user that AI tools remember projects by path. Claude Code keeps memory in `~/.claude/projects/<path key>/`: copy the old key's `memory/` folder to the new key. Codex asks to trust the new path again.

A machine that still runs `chezmoi apply` or an older `dotfiles update` moves
over by itself: the checkout carries a hand-off script that starts
`dotfiles config`. If that printed "could not be installed", the new CLI
release is still building. Nothing was changed. Run `dotfiles update` again
in a few minutes.

## 3. Careful update

1. Start clean: `dotfiles doctor` has no failing check, and `dotfiles plan` exits 2. If the plan lists work, that work is from before this update: show it and ask whether to apply it first.
2. Check the checkout: `git -C "$SRC" status --porcelain` prints nothing.
3. Note where it is now: `git -C "$SRC" rev-parse HEAD`. Keep this commit as `BEFORE`.
4. Update the CLI only: `dotfiles self-update`.
5. See what is coming: `git -C "$SRC" fetch`, then `git -C "$SRC" log --oneline HEAD..@{u}`. Summarize it for the user.
6. Pull. This changes the checkout only: `git -C "$SRC" pull --ff-only`.
7. Preview: `dotfiles plan`, then `dotfiles diff`. Explain each file and each hook that will run.
8. Write the files, with no hooks: `dotfiles apply --yes --no-hooks`.
9. Run the hooks: `dotfiles apply --yes --hooks`.
10. Verify (section 4).

`dotfiles update` does steps 4, 6, 8 and 9 in one command with no preview. Use
it when the user does not ask for one.

## 4. Verify

| Check | Pass |
|---|---|
| `dotfiles plan` | Exit 2, or only files the user chose to keep |
| `dotfiles doctor` | No failing check. Run each finding's `fix`, then run it again |
| `zsh -ic exit` (hand to the user if it needs a terminal) | Exits 0 with no error text: the shell config loads |
| `git -C "$SRC" log -1 --oneline` | The commit the user expects |
| `dotfiles status --format json` | `last_update` shows the move; `backups` is where replaced files went |

Tell the user to open a new terminal: PATH changes do not reach an old one.

## 5. When something is wrong

| Symptom | Do |
|---|---|
| "needs a newer dotfiles CLI (source format N)" | `dotfiles self-update`. If it is already the newest, the release is still building: nothing was applied, retry in a few minutes |
| "still in the chezmoi layout; pull the new one first" | `git -C "$SRC" pull --ff-only`, then retry |
| "edited on this machine; kept" | `dotfiles diff ~/<file>`. To keep the edit for good, put it in the checkout (`dotfiles edit ~/<file>` opens the source). To drop it, ask the user, then `dotfiles apply --yes --force` (the edited copy is backed up) |
| A hook failed | Read its hint, fix the cause, then `dotfiles apply --yes --hooks`. A failed hook is never marked done |
| "could not fast-forward" or `git pull` fails | The checkout has local commits or changes. Show `git -C "$SRC" status` and ask the user. Do not reset it |
| "Could not render" / "undefined value" | A bug in the checkout. Roll the checkout back (below) and report the file and line |
| The shell is broken after an apply | Roll back (below) |

### Roll back

Every apply saves the previous version of each file it replaced or removed in
`~/.local/state/dotfiles/backups/<run>/` (newest name is the last run; the
last 10 runs are kept). These commands change the machine, so print them for
the user to run, with the real values filled in:

| To undo | Command |
|---|---|
| The files of the last apply | `cp -Rp ~/.local/state/dotfiles/backups/<run>/. "$HOME"/` |
| An update of the checkout | `git -C "$SRC" reset --hard <BEFORE>` (the `from` of `last_update` in `dotfiles status --format json`), then `dotfiles apply --yes` |
| A CLI release | `DOTFILES_VERSION=v<older> sh "$SRC/cli/install.sh"` |
| The move off chezmoi (before chezmoi's files were deleted) | Restore the files as above, `git -C "$SRC" reset --hard v0.40.0`, remove `~/.config/dotfiles/config.toml` and `~/.local/state/dotfiles/engine.json`, then `chezmoi apply` |

Hooks install software; rolling back files does not uninstall it. Say so.

## 6. Shipping a change that existing machines must survive

For whoever changes the checkout (the `dotfiles` skill has the conventions):

- **A new config key:** give it a default in `cli/src/engine/data.rs`, so a machine that never answered still renders. Ask for it in `cli/src/init.rs` only when no answer is saved.
- **A change to saved answers:** add a step to `cli/src/migrate.rs`. It must decide from the config itself whether it already ran.
- **A file that moves or goes away:** list the old target in `.dotfiles/remove`.
- **A template that needs a new CLI feature:** release the CLI first. Raise `format` in `.dotfiles/engine.toml` in a later commit. An older CLI then refuses the checkout and asks for `dotfiles self-update`, instead of applying it wrongly.
- **Before the pull request:** `.github/scripts/check.sh` renders every machine type for macOS and Linux. Run `dotfiles render <dir>` on the old and the new commit and compare the two folders when the change should not alter output.
