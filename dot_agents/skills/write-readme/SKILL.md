---
name: write-readme
description: >
  Structures and writes a project README as a short front page: centered header,
  link table, badges, the hero demo (when a GIF beats a screenshot, how to record
  it, light and dark), section order, length limit, what moves to docs/,
  install.sh one-liner, Quick Start, fsrc code embeds, and the Agent Skill
  section. Use when creating, updating or shortening any project's README.md.
  Do NOT use for AGENTS.md or the skills-vs-docs taxonomy -> use configure-ai
  (configure-ai owns AGENTS.md and the docs taxonomy; write-readme owns README
  structure). For llms.txt generation -> use create-llms-txt.
allowed-tools: Read, Grep, Glob, Bash(git *), Edit, Write
metadata:
  title: README Standards
  category: visual
  order: 1
---

# README Standards

## A README Is a Front Page

A README answers four questions: what is this, what does it look like, how do I get a first result, and where do I read more. Everything a reader looks up later lives in `docs/`.

- **Aim for 200 lines.** Over 250 lines, move material out. Do not add a table of contents: the link table is the navigation.
- **One owner per fact.** Move a section to `docs/`, then link to it. Do not keep a summary copy of a table in both places.

| Material | Goes to |
|----------|---------|
| Configuration fields, environment variables | `docs/reference/configuration.md` |
| Commands, flags, exit codes, output formats | `docs/reference/cli.md` |
| Inputs and outputs of a GitHub Action | `docs/reference/github-action.md` |
| FAQ, troubleshooting | `docs/reference/faq.md` |
| Other install methods, platform tables, build from source | `docs/guides/install.md` |
| A task with several steps (branch protection, deploy, migrate) | `docs/guides/<task>.md` |
| How it works inside | `docs/architecture/` |

`scaffold-docs` owns the folders and the `docs/README.md` index. For a project with a docs site, link to the site.

**Keep anchors that others link to.** Before you move a section, search for links to its heading in this repo and its siblings:

```sh
rg -n '{owner}/{repo}(/blob/main/README\.md)?#' .. --glob '!**/node_modules/**' --glob '!**/CHANGELOG.md'
```

If something links to `#configuration`, keep a short `## Configuration` section that says what the file is and links to the reference.

## Centered Header Template

Every README starts with a centered header block, then a link table:

```html
<p align="center">
  <h1 align="center">{Display Name}</h1>
  <p align="center">
    {Tagline}
  </p>
</p>

<table align="center">
  <tr>
    <td align="center" width="33%"><a href="#quick-start"><b>Start</b></a><br><sub>{Install and get a first result}</sub></td>
    <td align="center" width="33%"><a href="{url}"><b>{Link}</b></a><br><sub>{What the reader finds there}</sub></td>
    <td align="center" width="33%"><a href="{url}"><b>{Link}</b></a><br><sub>{What the reader finds there}</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="{url}"><b>{Link}</b></a><br><sub>{What the reader finds there}</sub></td>
    <td align="center" width="33%"><a href="{url}"><b>{Link}</b></a><br><sub>{What the reader finds there}</sub></td>
    <td align="center" width="33%"><a href="{url}/issues"><b>Report a bug</b></a><br><sub>GitHub issues</sub></td>
  </tr>
</table>
```

- **Tagline:** the first sentence of the GitHub repo description, word for word. The description can add a second sentence. To change the tagline, change both (`update-repo-meta` owns the description).
- **Link table:** two rows of three, so it fits a phone. A small project can use one row of three. Each cell is a bold link and a hint of two to five words.
- **Order:** the first cell is the first thing to do. The last cell is "Report a bug". Between them, link what people use the project for (guides, configuration, a GitHub Action, MCP, API), not its internals.
- Do not use a row of links separated by dots.

## Badges

Centered, immediately below header. Use exactly the set that applies; no more, no less. Maximum **four** badges.

| Badge | When | Template |
|-------|------|----------|
| CI | always | `![CI](https://github.com/{owner}/{repo}/actions/workflows/ci.yml/badge.svg)` |
| License | always | `![License](https://img.shields.io/github/license/{owner}/{repo})` |
| Registry | published libraries only | crates.io / npm / PyPI / pkg.go.dev shield |
| Release | projects with downloadable binaries | `![Release](https://img.shields.io/github/v/release/{owner}/{repo})` |

Personal sites, curricula, and archives ship with CI + License only. Do not add badges that link to empty or placeholder resources.

```html
<p align="center">
  <a href="...ci.yml"><img src="...badge.svg" alt="CI"></a>
  &nbsp;
  <a href="LICENSE"><img src="...license.svg" alt="License"></a>
</p>
```

## Demo Image

**Position:** immediately after badges, before any `##` section. One hero image per README.

**Source:** `showcase/` directory, always. Never `assets/`, `doc/`, or a repo-root image. The `showcase/` name is pinned by `style-brand`.

**Format:** `.gif` for recordings (terminal or app), `.png` for static screenshots, `.svg` only for vector diagrams.

**Width:** 80%.

```html
<p align="center">
  <img src="showcase/demo.gif" alt="{What happens in it, in one sentence}" width="80%">
</p>
<p align="center"><em>{Where it was recorded, and what was edited}</em></p>
```

Projects without a visual output (libraries with no CLI, curricula, archives) skip the demo. Do not synthesize a demo for a project that has nothing to show.

### GIF or still

Pick the medium by what sells the project:

| The value is | Use |
|---|---|
| One screen that explains itself (a dashboard, a report, a rendered output) | `.png` |
| A sequence: typing, streaming output, agents or jobs working, a before and after | `.gif` |

When in doubt, describe the hero in one sentence. If the sentence has a verb that happens over time ("asks", "streams", "fixes"), record a GIF.

### Recording a demo

- **Record the real thing.** Drive the actual app with real inputs. Never show fixture or offline output a reader would mistake for the product, and never stage results. If a run goes wrong, record it again; do not edit it.
- **Say what is real.** The caption names where it was recorded and what was edited, for example "Real models on a local preview. Idle pauses shortened."
- **Keep it short.** 10 to 30 seconds, about 1200 px wide, under 5 MB, looping. Open on a readable starting state and hold the result for about 4 seconds at the end.
- **Shorten idle time only.** Cap gaps where nothing changes (about 1 second). Do not speed up the action itself.
- **Script it in the repo.** The capture is a committed script behind a `make` target (or `anyshot.toml` for terminal demos), so anyone can record it again. Re-record it in the same change as a redesign. A demo of an old UI misleads more than no demo.
- **Alt text says what happens**, not "Demo".

### Terminal demos

Record with [anyshot](https://github.com/urmzd/anyshot) 0.26 or later. Every repo uses the same look: theme `dracula`, font `MonaspiceNe Nerd Font`, size 16.

- **Show an input, then the result it makes.** Three commits, then the release they plan. An empty marker, then the filled README. A `--help` screen or a list of commands is not a demo.
- **Fill the window.** Set `cols` to the longest line plus a few, 60 to 100. Set `rows` to the last line plus one. Empty space makes the text small.
- **Put setup in `hidden = true` steps at the start:** the prompt, `PATH`, and the move into the sample project.
- **Use a sample project that a committed script makes,** with fixed names and dates, so every recording is the same. Never record a real home folder, and never commit to the repo while you record.
- **No title card.** The first frame is the result: anyshot opens a terminal GIF on its last frame. Hold the end for 4 to 5 seconds.
- **Turn off pagers.** `git log` opens one and hides the rest of the demo.
- **Record the current name and version.** After a rename or a release that changes the output, record again.

Then look at it. Put the first, a middle and the last frame side by side and read them at README width:

```sh
n=$(ffprobe -v error -count_packets -show_entries stream=nb_read_packets -of csv=p=0 showcase/demo.gif)
ffmpeg -v error -y -i showcase/demo.gif -vf "select='eq(n,0)+eq(n,$((n/2)))+eq(n,$((n-1)))',scale=660:-2,tile=3x1:padding=8" -fps_mode passthrough -frames:v 1 frames.png
```

Check that columns line up, no setup command shows, no old name shows, and the text is readable without a click.

### Web demos

For web apps, anyshot's web scenes emit a frame only at each `snapshot`, which turns streaming into a slideshow. Drive the browser with Playwright, record a CDP screencast (`Page.startScreencast`) with the frame timestamps, and encode with ffmpeg. Set `Emulation.setDeviceMetricsOverride` on the screencast's own CDP session: the screencast ignores Playwright's viewport and otherwise records the bare window at 1x. Then check the frame size.

```sh
# GIF from the recorded MP4: shared palette, small and sharp
ffmpeg -i demo.mp4 -vf "fps=12,scale=1200:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" showcase/demo.gif
```

### Light and dark

When the UI has both themes, capture both and let GitHub pick: `showcase/demo-light.gif` and `showcase/demo-dark.gif`, and the same for gallery images.

```html
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="showcase/demo-dark.gif">
    <img src="showcase/demo-light.gif" alt="..." width="80%">
  </picture>
</p>
```

A project website plays the same recording as an MP4 (about a third the size of the GIF): `muted loop playsinline`, a poster set to the last frame, and under `prefers-reduced-motion` no autoplay, with controls shown.

## Output Gallery

For projects with multiple visual outputs (3-col, 30% width). Each image shows a different capability, not three views of the same page, and real data from the recorded session, not an empty state. Use `<picture>` per image when the hero has light and dark takes.

```html
<p align="center">
  <img src="..." width="30%"> &nbsp; <img src="..." width="30%"> &nbsp; <img src="..." width="30%">
</p>
<p align="center"><em>Label 1 &middot; Label 2 &middot; Label 3</em></p>
```

## Prose Style

- **No em-dashes**. Do not use U+2014. Use a period, a colon, or **bold indexing** (`**Term**`) instead. Em-dashes read as AI-generated and break the visual rhythm of terse documentation.
- **No emojis** unless the user explicitly requests them. This includes section headers, bullet prefixes, and callouts.
- **Imperative voice** in instructions (`Run the build` not `You can run the build`).
- **No trailing summaries** ("In summary..." / "This means..."). If the point needs a summary, the prose above is too long.

Apply this rule to READMEs, AGENTS.md, CHANGELOG entries, and any markdown a subagent generates from this skill.

## Standard Section Order

Header → Link table → Badges → Demo → Quick Start → Features → Examples → Documentation → Agent Skill → License

- **Optional sections** go between Examples and Documentation. Use one only when it answers a common task, for example `Use with AI`, `Configuration`, `Deploy` or `Development`. Keep each to about 15 lines and end it with a link.
- **Agent Skill is always the second-to-last section, directly before License.** Move it there even in existing READMEs where it appears elsewhere.

## Sections

### Quick Start

Always "Quick Start" (never "Quickstart" or "Getting Started"). Show the minimal path from install to first result. Every code block should be runnable as-is.

Start with **one** install command. For CLI tools and binaries, use the `install.sh` one-liner. For libraries, use the package manager:

| Language | Install Command |
|----------|----------------|
| Rust | `cargo add {crate}` |
| Go | `go get github.com/{owner}/{repo}` |
| Python | `uv add {package}` |
| Node | `npm install {package}` |

If the project needs a runtime, toolchain or service that the command does not install, say so in one sentence above it, for example "You need Rust and ffmpeg." Put other install methods in `docs/guides/install.md` and link to it below the code.

**CLI projects** -- shell commands that produce visible output:

```markdown
## Quick Start

\```sh
curl -fsSL https://raw.githubusercontent.com/{owner}/{repo}/main/install.sh | sh

{command} --help
{command} {typical-usage}
\```
```

**Library projects** -- install command followed by a minimal working code snippet. Use fsrc referencing an actual file in `examples/`:

```markdown
## Quick Start

\```sh
{install-command}
\```

<!-- fsrc src="examples/basic/main.{ext}" fence="auto" -->
<!-- /fsrc -->

See [`examples/`](examples/) for more.
```

If the Quick Start code does not exist as a standalone file, create it first in `examples/basic/` then embed it. This prevents documentation drift.

### Features

Bullet list of key capabilities. Keep it scannable; 3-8 items, one or two sentences each.

### Examples

If the project has an `examples/` directory, add a section linking to it:

```markdown
## Examples

| Example | Description |
|---------|-------------|
| [`basic`](examples/basic/) | Minimal usage |
| [`{feature}`](examples/{feature}/) | {One-line description} |

See [`examples/`](examples/) for all runnable examples.
```

### No Architecture or Ecosystem Sections

Every README sells its own project as if it were the only one. A reader should be able to install, run and ship with it without knowing it belongs to a larger stack.

- No `## Architecture`, `## Where this sits`, `## Composition` (as a stack map), `## Related` or `## Ecosystem` sections.
- No layer diagrams or "X is layer N of M" framing. No tables of which sibling project owns which concern.
- No internal package tours (`pkg/foo does...`). That belongs in AGENTS.md.
- Mention a sibling project only where the reader must act on it: an install requirement, an import in Quick Start, or a dependency the user configures.
- Link architecture, design and ecosystem docs from **Documentation** as one line each. Do not summarize them.
- Content that tells the reader how to configure or extend the project goes in `docs/`, written as what the reader does, not how the system is layered.

### Agent Skill

Every repo with a skill includes:

```markdown
## Agent Skill

This repo's conventions are available as portable agent skills in [`skills/`](skills/).
```

## No Project Structure

READMEs must NOT include directory trees, file tables, or "Key Directories" sections. Project structure is discoverable via `tree` and `ripgrep`/`ag`. Writing it out is duplicative and goes stale. AGENTS.md handles structural context for AI agents.

## fsrc for Code Examples

Use [fsrc](https://github.com/urmzd/fsrc) markers to keep code examples in sync with actual source files. This prevents documentation drift.

```markdown
<!-- fsrc src="example.yml" fence="auto" -->
<!-- /fsrc -->
```

When fsrc runs (locally or in CI), it replaces the content between markers with the referenced file. Use this for:

- Workflow examples (`example.yml`, `ci.yml`)
- Configuration snippets (`pyproject.toml`, `biome.json`)
- Code samples that exist as actual files in the repo

Prefer fsrc over copy-pasting code into the README. If the code doesn't exist as a standalone file, create one in an `examples/` directory and embed it.

## install.sh Pattern

For CLI tools with cross-platform release binaries, include an `install.sh` at the repo root:

```sh
#!/usr/bin/env sh
set -eu

REPO="{owner}/{repo}"
INSTALL_DIR="${{INSTALL_DIR:-$HOME/.local/bin}}"
VERSION="${{VERSION:-}}"

# Detect platform
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)
case "$ARCH" in
  x86_64|amd64) ARCH="amd64" ;;
  aarch64|arm64) ARCH="arm64" ;;
  *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
esac

# Resolve version
if [ -z "$VERSION" ]; then
  VERSION=$(gh api "repos/$REPO/releases/latest" --jq '.tag_name')
fi

# Download and install
BINARY="{binary-name}-${OS}-${ARCH}"
URL="https://github.com/$REPO/releases/download/$VERSION/$BINARY"
echo "Installing $BINARY ($VERSION) to $INSTALL_DIR..."
mkdir -p "$INSTALL_DIR"
curl -fsSL "$URL" -o "$INSTALL_DIR/{binary-name}"
chmod +x "$INSTALL_DIR/{binary-name}"

# PATH hint
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add $INSTALL_DIR to your PATH: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac

echo "Installed {binary-name} $VERSION"
```

Adjust binary naming to match your release artifact convention (see `scaffold-rust` and `scaffold-go` for naming).

## Documentation Links

List the docs a reader needs next, each with what it answers. Link `docs/README.md` for the rest:

```markdown
## Documentation

| Document | What it covers |
|----------|----------------|
| [Configuration](docs/reference/configuration.md) | Every field and its default |
| [Commands](docs/reference/cli.md) | Flags, JSON output and exit codes |
| [Contributing](CONTRIBUTING.md) | Set up, test and open a pull request |

[All documentation](docs/README.md)
```

Only link docs that exist. Do not create placeholder links.

## llms.txt

Every repo should have `llms.txt` at root per the [llms.txt specification](https://llmstxt.org/) (see `create-llms-txt` skill for format).

## Documentation Philosophy

- **README.md** human-facing documentation; stays at root
- **[AGENTS.md](https://agents.md/)** AI-facing project context; stays at root
- `skills/<name>/SKILL.md` = agent instructions
- `llms.txt` = LLM discovery ([spec](https://llmstxt.org/))
- **All other documents belong in `docs/`**. The root allowlist and the `docs/` layout are owned by `scaffold-docs`
