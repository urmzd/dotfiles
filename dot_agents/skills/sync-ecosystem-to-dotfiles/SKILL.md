---
name: sync-ecosystem-to-dotfiles
description: >
  Take a drift report from sync-ecosystem and apply its fixes to the dotfiles
  checkout (create/edit skill dirs, assets, scripts), then run dotfiles apply so the
  canonical skill store and deployed copies stay in sync. Use when you maintain agent
  skills in the dotfiles checkout and have a pending drift report to merge back, or to promote a skill
  from a project repo into the canonical store. Do NOT use to generate a drift report or
  audit a repo; run sync-ecosystem first for that.
allowed-tools: Read, Grep, Glob, Bash(dotfiles *), Bash(git *), Edit, Write
user-invocable: true
metadata:
  title: Sync Ecosystem to Dotfiles
  category: maintenance
  order: 31
---

# Sync Ecosystem to Dotfiles

This is the dotfiles-specific tail of the `sync-ecosystem` workflow. The base skill audits a repo against ecosystem conventions and emits a drift report. This skill takes that report and applies it to the canonical skill source in the dotfiles checkout, then redeploys.

## When to Use

- You ran `sync-ecosystem <repo>` and have a drift report to apply.
- You maintain your agent skills in the dotfiles checkout and need the deployed copies under `${CLAUDE_SKILL_DIR:-$HOME/.agents/skills}/` to follow.
- A new or stale skill needs to be promoted from a project repo into the canonical store.

If you don't use the dotfiles CLI, stop here. The portable audit lives in `sync-ecosystem`; you can substitute your own deploy step.

## Prerequisites

```sh
dotfiles version          # CLI present
dotfiles source-path      # print the checkout path
```

The canonical skill source lives under `<checkout>/dot_agents/skills/`. Deployed copies under `${CLAUDE_SKILL_DIR:-$HOME/.agents/skills}/` are overwritten on every `dotfiles apply`, so never edit them directly.

## Workflow

1. **Receive the drift report.** Typically produced by running `sync-ecosystem <repo-path>` first. The report lists missing artifacts, content drift, and canonical-store coverage issues per skill.

2. **For each finding, decide the target file.**

   | Finding type | Target |
   |--------------|--------|
   | Skill in repo but not in canonical store | New dir under `<checkout>/dot_agents/skills/<name>/` |
   | Stale canonical skill (frontmatter / body drift) | Existing `<checkout>/dot_agents/skills/<name>/SKILL.md` |
   | Asset / script drift inside a skill | Matching file under that skill's `assets/` or `scripts/` |
   | Required ecosystem doc missing | Owner skill in the checkout (e.g. `community-health/assets/`) |

3. **Apply edits in the source, never in `~/.agents/skills/`.** Use `Edit` / `Write` against the checkout paths. Preserve frontmatter formatting and the rest of the file.

4. **Redeploy.** After every batch of edits:

   ```sh
   dotfiles apply
   anycontext sync --fast    # if installed; refreshes the deployed skill index
   ```

5. **Verify.** Re-run the relevant `sync-ecosystem` audit against the original repo. The findings you just merged should now be clear.

## Gotchas

- **Edit the source, not the deployed copy.** `~/.agents/skills/<name>/SKILL.md` is the deployed copy of the checkout file. A later `dotfiles apply` replaces it (the old version goes to a backup), so edits there do not last.
- **Frontmatter sensitivity.** Skill loaders are strict about YAML. After editing frontmatter, run `dotfiles apply` and reload your agent so the change actually takes effect.
- **Don't auto-promote drafts.** Skills that live only in a project repo because they're in-progress should stay there until the user signals they're ready for the canonical store.
- **One commit per logical change.** When the checkout is itself a git repo, commit per skill batch so the change history matches the drift report.

## Hand-off Back

After applying the report, hand control back to the user with a short summary: which skills were created, which were edited, what `dotfiles apply` reported, and any items deferred for human review.
