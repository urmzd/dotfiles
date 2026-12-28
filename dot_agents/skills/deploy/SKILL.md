---
name: deploy
description: >
  Take merged work to production and prove that it runs there: find how this
  repository deploys, list everything that would go out, cut or pin the
  release, run the deploy, and check the live version. Use when the user says
  "deploy it", "merge and deploy", "deploy main to production", "deploy the
  latest version", "cut a release", "release it", "pin the new release and
  deploy", "was it deployed?", or "did you deploy?". Being asked is the
  authority for that one deploy. Do NOT use to merge a pull request (use
  land first), to write sr.yaml or release workflows (use sync-release), to
  audit old releases (use release-audit), or to fix a red pipeline (use
  fix-and-retry).
allowed-tools: Bash, Read, Grep, Glob, Edit
user-invocable: true
metadata:
  title: Deploy
  category: workflow
---

# Deploy

Merged is not released, and released is not deployed. This skill closes both
gaps and ends with evidence from the running system.

## Steps

1. **Use the repository's own way.** Look in this order and stop at the first
   match. Never invent a second route.

   | Look for | Then |
   |---|---|
   | A deploy skill in the repo (`.agents/skills/`, `.claude/skills/`, `skills/`) | Follow it, then do steps 2 and 5 from here |
   | `docs/` or `AGENTS.md` text on deploys | Follow it |
   | `.github/workflows/` with deploy, pages or release in the name | Read its trigger: push, tag, or manual |
   | An infrastructure repository that pins a version of this one | The deploy is a pull request there that moves the pin |

2. **List what goes out.** Find the live version, then show every change since:

   ```bash
   gh release list -L 3
   git fetch origin --tags && git log --oneline <live version>..origin/main
   ```

   Asked to deploy one change when others would go with it? Name the others
   and ask before you continue. Otherwise report the list and go on.

3. **Check that it is ready.** The default branch is green, and every platform
   file is attached to the release. A release can exist with one build missing.

   ```bash
   gh run list --branch main -L 5
   gh release view <tag> --json assets -q '.assets[].name'
   ```

4. **Deploy.** Start it, then watch to the end: `gh run watch <id> --exit-status`.
   Keep the previous version at hand, so you can name the rollback.

5. **Prove it.** Read the version from the running system, not from the
   pipeline: a health or version URL, the image tag in use, or the page itself.
   Then try the changed behavior once.

6. **Report** in this shape:

   ```text
   Live: <name> <new version> (was <old version>)
   Proof: <what you checked and what it returned>
   Went out: <n> changes: <list, or the compare link>
   Rollback: <the exact command or pin>
   Not done: <anything skipped>
   ```

## Stop and ask

- The plan destroys or replaces infrastructure, or a migration drops data.
- The live version is newer than the one you would deploy.
- A credential, an approval or a permission is missing. Give the exact command
  for the user to run.

## "Was it deployed?"

Do steps 2 and 5 only. Answer with the live version and what is merged but not
live. Change nothing.

## Gotchas

- A deploy workflow with path filters can skip a commit and still show green.
  Compare the live version, not the run status.
- Sites behind a CDN serve the old page until the cache is cleared. Check with
  a query string, then without one.
- `gh run list` can show a run as cancelled because a newer push replaced it.
  Read the newest run for the workflow.
- When CI cannot run at all, for example with no runner, say so. Apply from a
  laptop only when the user asks for it, and from the merged default branch.
