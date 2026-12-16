---
name: sync-release
description: >
  Owns release-pipeline conventions: sr.yaml schema, the sr CLI verbs (init/plan/prepare/
  release) and urmzd/sr action, typed publishers (cargo/npm/pypi/docker/go/custom),
  monorepo workspace discovery, version_files/stage_files mapping, and post-release
  patterns. Language-specific build targets live in scaffold-rust, scaffold-go,
  scaffold-python, scaffold-node. Use when writing or editing sr.yaml, choosing a
  publisher, or wiring the sr action. Do NOT use for GitHub Actions workflow file
  structure, ci.yml/release.yml naming, concurrency, workflow_call, or the App-token
  checkout; use setup-ci for those.
allowed-tools: Read, Grep, Glob
metadata:
  title: Release Workflow
  category: development
  order: 2
---

# Release Workflow

Universal release conventions. For language-specific build matrices, publish steps, and sr.yaml templates, see the corresponding `scaffold-*` skill.

## Release Philosophy

- Target accessibility: build for multiple platforms (Linux, macOS, Windows)
- Users should be able to install with one command (install.sh)
- GitHub Actions where applicable (sr, fsrc, anyshot expose actions)
- Every release automatically updates changelog, creates GitHub release, uploads artifacts

## sr.yaml Standard Config

Canonical filename: `sr.yaml` (not `.urmzd.sr.yml`). Use `sr init` to generate a fully-commented config.

```yaml
git:
  tag_prefix: "v"
  floating_tag: true
  sign_tags: false
  v0_protection: true

commit:
  types:
    minor:
      - feat
    patch:
      - fix
      - perf
      - refactor
    none:
      - docs
      - revert
      - chore
      - ci
      - test
      - build
      - style

changelog:
  file: CHANGELOG.md

channels:
  default: stable
  branch: main
  content:
    - name: stable

packages:
  - path: .
    version_files: []
    stage_files: []
    # publish:
    #   type: cargo       # or npm, pypi, docker, go, custom
    #   workspace: true   # iterate workspace members
```

## Version Files

`version_files` (bumped by sr) are language-specific. See the relevant `scaffold-<lang>` skill for the canonical values for that ecosystem. sr auto-discovers workspace members where the ecosystem supports it (Cargo, uv, pnpm/npm).

### Lock files (sr v9+)

When sr bumps a manifest, it also rewrites the matching lock file and stages it in the same `chore(release)` commit. The rewrite edits the lock as TOML/JSON: no `cargo update`, `uv lock`, `poetry lock` or `npm install`, and no network access.

| Lock | What sr rewrites |
|------|------------------|
| `Cargo.lock` | `[[package]]` entries with no `source` (workspace crates) |
| `uv.lock` | `[[package]]` entries whose `source` is `editable`, `virtual` or `directory` |
| `poetry.lock` | `[[package]]` entries with `[package.source] type = "directory"` |
| `package-lock.json` | root `version` plus `packages` entries for workspace members |
| `pnpm-lock.yaml`, `yarn.lock` | nothing (they store no member versions); staged unchanged |

Registry entries and hashes are never touched. Intra-workspace requirements also follow the bump: Cargo path deps that carry a `version`, and npm sibling ranges such as `^1.0.0`.

- **Discovery.** A lock is synced only when it is discovered from a bumped manifest: sr looks for the ecosystem's lock names in the manifest's directory and each parent up to the repo root. The manifest must therefore be bumped (listed in `version_files` or auto-discovered as a workspace member), and the lock must sit beside it or in an ancestor directory. A lock anywhere else is not synced.
- **`stage_files`.** It only stages paths; it never syncs them. Discovered locks are staged automatically, so listing them in `stage_files` is redundant. Keep `stage_files` for other generated files that must ride in the release commit.
- **Format pins.** Each rewrite is pinned to a verified format (`Cargo.lock` v4, `uv.lock` v1 rev 2, `poetry.lock` 2.x, `package-lock.json` v3). A newer format fails the release instead of committing a half-updated lock: upgrade sr or relock with an older tool.
- **No post-release lock commit.** Do not add a CI step that re-runs `cargo update -w`, `uv lock`, `npm install --package-lock-only` or similar after `sr prepare`/`sr release` and commits the result. sr's release commit already carries the synced lock.

## CLI Commands

Three verbs form the release pipeline: `plan` previews, `prepare` writes bumped files to disk, `release` reconciles everything.

```text
sr init         Create sr.yaml (use --merge to add new fields non-destructively)
sr plan         Terraform-style diff: planned version, tag, artifacts, publish targets
sr prepare      Bump version files + write changelog (no commit/tag/push -- for CI build steps between plan and release)
sr release      Reconcile: commit, tag, push, GitHub release, upload artifacts, publish
sr config       Validate and display resolved configuration
sr migrate      Show the full version-by-version migration guide
sr completions  Generate shell completions
sr update       Update sr to the latest version
```

AI-assisted commit, PR, and review authoring live in dedicated agent skills (`commit`, `pr`, `review`). The sr CLI is release-engineering only.

### Upgrading sr

Run `sr migrate` for the full breaking-change guide. v8 turned sr into a release-state reconciler: shell hooks removed (builds live in CI), typed publishers (`cargo`/`npm`/`docker`/`pypi`/`go`/`custom`) replace `hooks.post_release`, literal paths replace globs in `artifacts`/`stage_files`, and monorepos collapse to one global version (no more `-p <pkg>`). v9 made lock sync mandatory (see [Lock files](#lock-files-sr-v9)); action inputs, outputs, CLI verbs and the `sr.yaml` schema are unchanged. From v9.0.1, publisher output (`cargo publish`, `npm publish`, `uv publish`, etc.) goes to stderr so the action's JSON outputs stay parseable.

## Release Pipeline

```text
push to main
  → ci.yml (fmt → lint → test)
  → release.yml:
      fsrc (sync embedded sources) [if markers exist]
      → sr release (bump + lock sync → changelog → commit → tag → GitHub release)
      → build / publish [language and registry specific; see scaffold-* skills]
      → anyshot (post-release demo capture) [if anyshot.toml exists]
```

## sr Action Usage

```yaml
- uses: urmzd/sr@v9
  id: sr
  with:
    github-token: ${{ steps.app-token.outputs.token }}
```

**Inputs** `mode` (`plan`/`prepare`/`release`, default `release`), `dry-run` (deprecated alias for `mode: plan`), `github-token` (default `github.token`), `git-user-name` (default `sr-releaser[bot]`), `git-user-email`, `artifacts` (literal paths, space-separated), `channel`, `prerelease`, `stage-files` (literal paths), `sign-tags`, `draft`, `sha256` (checksum verification).

**Outputs** `released` (bool), `version`, `previous-version`, `tag`, `bump` (major/minor/patch), `floating-tag`, `commit-count`, `json` (full release metadata).

## Post-Release Patterns

- **Demo capture** anyshot then commit generated assets
- **File embedding** fsrc then commit

Apply only what the repo declares.

## Typed Publishers

sr runs registry uploads via `publish:` on each package, no shell hooks. Each publisher queries its registry to skip already-published versions, so re-runs are idempotent.

```yaml
packages:
  - path: .
    publish:
      type: cargo        # or npm, pypi, docker, go, custom
      workspace: true    # iterate workspace members in declaration order
```

| Type | Command | Notes |
|------|---------|-------|
| `cargo` | `cargo publish` (per workspace member when `workspace: true`) | Reads `[workspace].members` |
| `npm` | `npm publish` / `pnpm publish -r` / `yarn workspaces foreach` | Auto-detects tool by lockfile; set `access: public` for scoped packages. Private packages are skipped |
| `pypi` | `uv publish` | `workspace: true` iterates `[tool.uv.workspace].members` |
| `docker` | `docker buildx build --push` | Configure `image`, `platforms`, `dockerfile` |
| `go` | No-op (Go modules publish via git tag) | sr already cuts the tag |
| `custom` | Your `command`; optional `check` to skip when already published | Receives `SR_VERSION` / `SR_TAG` env |

### Registry auth

No registry token is stored: not as a GitHub secret, and not in 1Password for CI. The job that runs `sr release` trades a GitHub OIDC token for a short-lived upload token (trusted publishing). The only CI secret is `SR_RELEASER_PRIVATE_KEY`, which `urmzd/infra` writes into each repo's `release` environment (see `setup-ci`).

```
urmzd/infra (Terraform) ──▶ urmzd/<repo>: environment "release" (main only) + SR_RELEASER_PRIVATE_KEY

release.yml, job with environment: release and id-token: write
  ├─ sr-releaser token ──▶ commit, tag, GitHub release, binaries for install.sh
  ├─ OIDC ───────────────▶ crates.io, PyPI, npm
  └─ GITHUB_TOKEN ───────▶ ghcr.io/urmzd/<image>
```

| Registry | What the release job needs | Publisher |
|---|---|---|
| crates.io | A `rust-lang/crates-io-auth-action` step. Pass its `token` output to the sr step as `CARGO_REGISTRY_TOKEN`. | `cargo` |
| PyPI | `astral-sh/setup-uv`, then `sr prepare`, `uv build`, `sr release`. `uv publish` does the exchange. | `pypi` |
| npm | Node 24 (npm 11) and pnpm 11. Both do the exchange. Do not set `registry-url` or `NODE_AUTH_TOKEN`. | `npm` |
| GHCR | `docker/login-action` with `GITHUB_TOKEN` and `packages: write` | `docker` |
| Go | Nothing. The tag is the release. | `go` |

Rules:

- Publish from the `urmzd` account on every registry. Do not create a registry organization for a project.
- Put the publish in the repo's own `release.yml`, in the job with `environment: release` and `id-token: write`. Do not move it into a reusable workflow in another repo: PyPI refuses that publisher.
- Bind every trusted publisher to the same three values: repo `urmzd/<repo>`, workflow `release.yml`, environment `release`. A run from another branch, workflow or environment then gets no upload token. linear-gp is the one exception: its environment is `crates-io`.
- Never add `CARGO_REGISTRY_TOKEN`, `NPM_TOKEN`, `PYPI_TOKEN` or `UV_PUBLISH_TOKEN` as a GitHub secret. npm and uv use a stored token instead of OIDC when one is set.
- Give `id-token: write` to the publishing job only, never at workflow level. Every job with it can mint an upload token.
- Keep caches out of the publishing job: no `Swatinem/rust-cache`, `actions/cache`, or `cache:` on `setup-node` and `setup-uv`. A poisoned cache runs code in the job that holds the upload token.
- Pin every action in the publishing job to a commit SHA (`setup-ci`, "Pinned Actions"). A moved tag runs code in that job.

#### First publish of a new name

Each registry needs the trusted publisher once per package name. Do it before the first release that publishes the name, or the release job fails.

**PyPI** (no token):

1. Open <https://pypi.org/manage/account/publishing/> and add a pending publisher: the `name` from `pyproject.toml`, owner `urmzd`, the repo, `release.yml`, `release`.
2. Merge to `main`. The first release creates the project.

**crates.io** (the crate must exist before it can trust a workflow):

1. On <https://crates.io/settings/tokens>, create a token with scope `publish-new`, the crate name as its crate scope, and a 1-day expiry.
2. Store it with the clipboard, never as an argument: `op item create --vault Private --category "API Credential" --title crates-io-bootstrap credential="$(pbpaste)"`.
3. From a clean checkout of `main`, publish once: `CARGO_REGISTRY_TOKEN=op://Private/crates-io-bootstrap/credential op run -- cargo publish -p <crate>`. Repeat for each new crate in a workspace, leaf crates first.
4. On crates.io, open the crate, then Settings, then Trusted Publishing. Add GitHub: owner `urmzd`, the repo, `release.yml`, `release`.
5. On the same page, turn on "Require trusted publishing for all new versions".
6. Revoke the token on crates.io. Delete the item: `op item delete crates-io-bootstrap --vault Private`.

**npm** (the package must exist before it can trust a workflow):

1. Check that `repository.url` in `package.json` is exactly `https://github.com/urmzd/<repo>`. npm refuses the OIDC publish when it differs.
2. Sign in with 2FA: `npm login`.
3. From a clean checkout of `main`, in the package directory: `pnpm publish --access public` (`npm publish --access public` without pnpm).
4. Trust the workflow: `npx -y npm@latest trust github <name> --repo urmzd/<repo> --file release.yml --env release --allow-publish --yes`. sr runs a direct publish, so `--allow-publish` is required. npm 11.12 and older do not have that flag.
5. On npmjs.com, set the package's Publishing access to "Require two-factor authentication and disallow tokens". Trusted publishing still works.
6. Sign out: `npm logout`.
7. Merge the next release within 2 days. npm deletes a trusted publisher that has not published by then.

#### Lifecycle

| When | Do |
|---|---|
| A new package name | The first publish above. |
| Every release | Nothing by hand. Read the registry's publish email; one you did not expect means a compromise. |
| A package leaves the workspace | Keep "Require trusted publishing" (crates.io) or "disallow tokens" (npm) on. Remove its trusted publisher. |
| A repo, `release.yml` or the `release` environment is renamed | Change every trusted publisher of that repo first, or publishing stops. |
| A suspected compromise | Remove the trusted publisher. Yank (crates.io) or deprecate (npm, PyPI) the version. Rotate the sr-releaser key in `urmzd/infra`. |
| Every quarter | Run the audit below. Fix every crate it flags. |

Audit crates.io (prints crates that still accept a token, and the latest versions a token published):

```sh
UA='registry-audit (urmzd)'
uid=$(curl -s -A "$UA" https://crates.io/api/v1/users/urmzd | jq .user.id)
for c in $(curl -s -A "$UA" "https://crates.io/api/v1/crates?user_id=$uid&per_page=100" | jq -r '.crates[].name'); do
  curl -s -A "$UA" "https://crates.io/api/v1/crates/$c" |
    jq -r '"\(.crate.name)\t\(.versions[0].num)\ttrustpub_only=\(.crate.trustpub_only)\tlatest_by=\(if .versions[0].trustpub_data then "trusted publishing" else "token" end)"'
  sleep 1
done | grep -E 'trustpub_only=false|latest_by=token'
```

### Pre-release validation

Run tests, lints, and pre-flight scripts as ordinary CI steps before `sr release`. Fail the job there, not inside sr.

### Build strategy

`sr release` does not compile. Pick the shape that matches what you ship:

| Scenario | CI shape | `artifacts` in sr.yaml |
|----------|----------|------------------------|
| Pure library (no binaries) | single job: `sr release` | n/a |
| Single-platform binary | build then `sr release` in one job | literal path(s) to the built binary |
| Multi-platform binaries | `sr prepare` → build matrix → `sr release` (three jobs, artifacts flow via `actions/upload-artifact`) | literal paths for every target |

Multi-platform: `sr prepare` bumps version files and syncs lock files so matrix builds embed the right version (carry the bumped manifests and locks to the build jobs together); the final `release` job downloads all matrix artifacts, commits, tags, uploads, and publishes.

## Monorepo Support

One global version across all packages: sr auto-discovers workspace members from `[workspace].members` (Cargo), `[tool.uv.workspace].members` (uv), or `pnpm-workspace.yaml` / `package.json` `workspaces`. Independent per-package versioning is no longer supported; use separate repos if packages must diverge.
