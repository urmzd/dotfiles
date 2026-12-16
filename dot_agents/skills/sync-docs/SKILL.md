---
name: sync-docs
description: >
  Audit and synchronize project documentation. Enforce clean prose, no em dashes,
  evidence-backed accuracy, current embedded examples, command drift checks,
  claims checked against the code, and cross-reference consistency. Use after
  feature changes, refactors, stale docs, README/AGENTS/llms.txt edits, when
  the user asks to clean up docs, asks whether docs are stale or out of date,
  or wants a weekly docs check. Delegates file-specific structure to owning
  skills.
allowed-tools: Read, Grep, Glob, Bash(git *), Bash(rg *), Bash(fsrc *), Bash(anycontext *), Bash(jq *), Bash(gh pr view *), Bash(gh repo view *), Bash(lsof *), Edit, Write
user-invocable: true
metadata:
  title: Documentation Sync
  category: maintenance
  order: 20
---

# Documentation Sync

Audit whatever documentation the project has, fix drift, and keep cross-references consistent. This skill owns the **audit loop**, not the list of files.

For repos with this skill installed, start with the bundled hygiene gate:

```sh
checker="${CLAUDE_SKILL_DIR:-$HOME/.agents/skills}/sync-docs/scripts/check-doc-hygiene.sh"
"$checker" .
```

If running from the dotfiles checkout before `dotfiles apply`, use the checkout path:

```sh
dot_agents/skills/sync-docs/scripts/executable_check-doc-hygiene.sh .
```

## When to Use

- After implementing a new feature or significant refactor
- When docs haven't been updated in a while
- When the user asks for documentation to be clean, precise, accurate, or up to date
- When adding or editing `dot_agents/skills/*/SKILL.md` or `dot_agents/agents/*.md`
- As a scheduled agent to catch drift
- Before releases to ensure docs match the code

## Principle

Do not enumerate required files here. Different projects carry different docs, and the authoritative rules for each doc type live in the skill that owns it. This skill's job is to:

1. Discover what docs the project actually has
2. Detect drift between docs and code (and between docs and each other)
3. Delegate file-specific fixes to the owning skill
4. Verify cross-references agree

## Audit Loop

### 1. Discover

Glob for documentation artifacts that exist in the repo. Do not assume any specific file is present. Common locations: repo root (`README.md`, `AGENTS.md`, `llms.txt`, community health files), `docs/`, `skills/`, language manifests.

### 2. Detect drift

Generic drift checks that apply to any project:

**Text hygiene.** Tracked text, comments, help output, and docs must not contain em dashes. Use periods, colons, commas, or indexed bullets instead. Check with:

```sh
rg -n "$(printf '\\342\\200\\224')" .
```

**Evidence-backed accuracy.** Every behavior claim, command, install step, and tool name must be checked against the current repo, manifest, CLI help, or authoritative source before editing. If the evidence is missing, flag it instead of guessing.

**Embedded source drift.** If any file uses real `fsrc` markers, run `fsrc run --verify` to detect drift. Update with `fsrc run` if drift is found.

```sh
rg -l '<!--[[:space:]]*fsrc[[:space:]]+src=' . -g '*.md' -g '*.mdx' -g '*.txt' | xargs fsrc run --verify
```

**Command drift.** Extract build, test, lint, and install commands referenced in docs. Confirm they still match the native tooling declared in the manifest. Stale references to a removed runner (e.g. justfile after migration to native tools) is the most common failure mode.

**Dead links.** Extract URLs from docs and spot-check reachability. Internal links should resolve to files that still exist.

**Deleted references.** Grep docs for names of files, modules, or commands that no longer exist in the tree.

**Claims against code.** Most stale docs are a sentence that was true when it was written: a label, a limit, a flag, a "not yet". Check each concrete claim against its source of truth:

| Claim in a doc | Check it against |
|----------------|------------------|
| A command or task target | The Makefile, justfile or `package.json` scripts |
| A CLI subcommand or flag | The command's `-h` output, or its flag definitions |
| A route, permission or error shape | The OpenAPI spec and the route registration |
| A config key or env var | The config structs; `rg` the variable name in code |
| A UI label a guide says to click | The UI's source strings and its route table |
| A version or pin | `go.mod`, `package.json`, `.nvmrc`, the CI workflows |
| A number: limit, default, timeout | The constant in code |
| A list: tools, event types, enum values | The list the code or a test pins |
| "Not yet", "planned", "after #N", "until X lands" | `gh pr view N --json state` or the code |
| An old product or package name | The repo's rename allowlist, if it has one |

- Run the examples. Start the program locally and run each documented command or request, then compare the output with the doc. Pick a free port first (`lsof -iTCP:<port> -sTCP:LISTEN`): a port in use can belong to another session's server.
- Remove dated history from user docs: "Before #N this used...", "What has been checked" records, test logs. They describe the past, not what a reader can do. They belong in pull requests or the changelog.
- Record each finding as `file:line | the doc says | the code says (file:line) | fix`.
- For a large docs tree, split the sweep by area (for example guides and reference) across read-only subagents on `model: sonnet`, with the table above as the brief. Check a sample of their findings yourself before you edit.

**Agent resource drift.** If the repo has `dot_agents/`, validate every skill and agent, then confirm local source resources are managed by anycontext:

```sh
for file_path in dot_agents/skills/*/SKILL.md dot_agents/agents/*.md; do
  anycontext manage validate "$file_path"
done
anycontext manage add "$(pwd)/dot_agents" --all-tools
anycontext status
# If local shared-store resources are still unmanaged, adopt them by name:
# anycontext manage add <name> --all-tools
for name in $(find dot_agents/skills -mindepth 2 -maxdepth 2 -name SKILL.md | sed 's#dot_agents/skills/##; s#/SKILL.md##'); do
  anycontext manage verify --accept --name "$name"
done
for name in $(find dot_agents/agents -maxdepth 1 -name '*.md' | sed 's#dot_agents/agents/##; s#.md$##'); do
  anycontext manage verify --accept --name "$name"
done
anycontext sync --fast
```

### 3. Delegate specifics

File-specific structural rules live in the owning skill. When a file looks stale or incomplete, open the relevant skill for the authoritative checklist rather than duplicating rules here:

| Artifact | Owning skill |
|----------|--------------|
| General documentation cleanup | `clean-docs` |
| Where a doc lives, `docs/` layout, ADR/RFC templates | `scaffold-docs` |
| `README.md` | `write-readme` |
| `AGENTS.md` | `configure-ai` |
| `llms.txt` | `create-llms-txt` |
| Community health files, required layout | `check-project` |
| Language/build-system docs | `scaffold-<lang>` |

### 4. Cross-reference consistency

The same facts often appear in several docs. When they disagree, pick one source of truth and propagate. The README title/description is usually the source of truth for identity; the manifest is the source of truth for version and package name.

Facts to cross-check when more than one doc mentions them: project name, tagline/description, install command, quickstart command, primary build/test commands, license.

### 5. Fix or flag

- Fix drift that is unambiguous (fsrc refresh, stale command names, dead internal links, a wrong label or number with code evidence)
- Flag drift that needs judgment (architectural changes, new features without docs, description rewrites)
- Report what was fixed and what needs human review
- In a public repo, report the flagged list in the session or in a private place the user names. Never put it in a pull request body, an issue or a doc: it is a work list. Check with `gh repo view --json visibility`.

## CI Integration

Repos that use `fsrc` should verify it in CI so drift is caught at PR time rather than by this skill. See `setup-ci` for the workflow pattern.

## Weekly Check

Run the check once a week, on a schedule (a cloud scheduled task or `/loop`) or by hand:

1. **Scope it to what changed.** List code changed since the last check: `git log --since=<last check> --name-only --format= -- . ':!docs' ':!*.md'`. Use 7 days when there is no earlier check. Grep the docs for the commands, flags, routes, config keys, labels and constants those files define.
2. **Run the audit loop** above on the docs that name them, with the claims table.
3. **Run the gates**: the hygiene checker, the docs site build in strict mode (if the repo has one), and any test the repo has for docs (for example a rename allowlist test).
4. **Fix only drift with evidence.** Each fix cites the code line that proves it.
5. **Open one draft pull request** on a branch named `docs/drift-YYYY-MM-DD`. Open none when nothing drifted. Never merge it.
6. **Report** what was fixed, with the pull request URL, and what needs judgment, under the public-repo rule in Fix or flag.
