---
name: style-brand
description: >
  Design, refine or critique anything a person looks at: websites, product UI,
  agent workspaces, single screens and components, logos, motion and brand
  identity. Holds the shared design standard, the practices that stop common
  misses on UI asks, what words like consistent, clean and aligned mean, with
  examples, a prompt library (fix, clean, consistent, align, navigate, words,
  icons, color, modern, regress, think, show, study, sweep, brand, motion,
  landing, speed, review), the mishaps to check for, and the designers we study. Use for any UI, design, brand or landing page ask: when
  building or changing a page or screen, reviewing a UI or a screenshot, fixing
  alignment, spacing, clutter or inconsistent controls, checking action priority
  and color roles, keeping related sites on one brand, or studying a design or
  portfolio reference. Also covers terminal themes and demo assets.
metadata:
  title: Visual Identity
  category: visual
  order: 0
---

# Visual Identity

## Which reference to read

| The work | Read |
|---|---|
| Any UI, design or brand ask, before anything else | [UI work practices](references/ui-work-practices.md) |
| The ask uses a word such as consistent, clean, aligned, modern or "AI slop" | [Design terms](references/design-terms.md), with [wrong and right examples](references/examples/choices.jpg) |
| The user named a prompt (`/style-brand fix ...`) | [Prompt library](references/prompts.md) |
| A website, landing page or docs site | [Shared web design standard](references/web-design.md) |
| Product UI: an app screen, dashboard, settings, store, setup flow or component | The standard, then [Product UI rules](references/product-ui.md) |
| A list of component libraries, or "would this library help?" | [Component libraries](references/product-ui.md#component-libraries) |
| A logo, favicon, app icon, install manifest or link preview | [Logo, icons, install and link previews](references/site-icons-and-previews.md) |
| An interface where people direct and review agent work | The standard, then [AI workspace design](references/ai-workspace-design.md) |
| The user shared a link, or you need precedent | [Who to study](references/who-to-study.md) |
| Design education, history, or evidence for a design rule | [Design foundations](references/design-foundations.md) |
| A terminal theme or a demo capture | The sections at the end of this file |

The web design standard applies to every screen, product UI included. Do not
read only the AI workspace reference for product UI. It adds to the standard
and does not replace it.

Apply the [web verification checklist](references/web-design.md#verification-before-calling-it-finished)
whenever you build, change, or review a web interface, including when you use
a named prompt.

## Prompts by name

When the first word of the arguments is a prompt name from the [prompt
library](references/prompts.md), load that prompt, fill it with the rest of
the arguments and the attached screenshots, and follow it. With no name, work
through the order below.

## Order of work

1. **Echo the ask.** List every item in the message, in the user's words, and
   mark each one act, show or answer. See [UI work
   practices](references/ui-work-practices.md) 1 and 2.
2. **Read the decision log** in the project's design notes, and the session's
   earlier corrections. Nothing the user rejected comes back. Every variant
   you show gets a log row and a committed source (practice 7).
3. **Find the project's own design first.** Look for design notes, a brand
   guide, a tokens file and the logo files. Open a sibling in a family of
   sites or apps and identify the approved shared roles and tokens. Products
   of one owner share type, spacing, radius, icons and component shapes. Each
   keeps its own logo file and accent. Approved project notes override this.
4. **Read the reference** from the table above. For each taste word in the ask,
   state its meaning from the [design terms](references/design-terms.md) in one
   line.
5. **Name the job of the screen** and the person's next action. List the text
   and controls you plan to put on it, each with what the person does or
   learns from it. Drop the ones with no answer. For a visual cleanup, inspect
   reading order, shared alignment edges and component roles. Fix the parent
   layout or component when the same issue repeats.
6. **Build when requested** within the brief and the project's architecture.
7. **Look where the user looks.** Open the URL the user uses, confirm it runs
   your commit, and capture it at a phone width and a desktop width, in light
   and dark when both exist. Test the user's browser. When the review uses
   supplied captures, inspect those captures directly. Check the screenshot
   against the mishap list below.
8. **Report against the list** from step 1, with the screenshots. Name any
   state you did not see.
9. **Write corrections down.** When the user corrects a pattern, follow [UI work
   practices](references/ui-work-practices.md) 12 so they never say it twice.

Keep project-specific fonts, palette, content decisions and approved
exceptions in that project's design notes. Standardize the method and quality
bar, not the appearance of every brand.

## Mishaps to check for

These are corrections people gave on real work. Clutter, then alignment, then
navigation came up most. Check each one on the screenshot, not in the code.

- **Unearned text and controls.** Extra labels, helper lines, tags, badges and
  buttons that nobody asked for. Ask of every element: what does the person do
  or learn with this? If there is no answer, remove it. Do not swap it for a
  different element.
- **Broken alignment.** A chevron that touches its box, a button that covers
  text, or a layout that moves when its state changes. Measure the edges.
- **Navigation that looks cut or nested.** A tab line that stops early, a drawer
  in a drawer, or one list that scrolls inside a pane that does not.
- **Controls that do not say what they do.** A box with a value and no sign
  that it opens, or a menu that opens far from its control.
- **A control that looks like a caption.** Plain muted words such as "Set up" at
  the end of a row. Give a verb an edge and a way back an underline.
- **Small arrows that fold.** Chevrons and disclosure triangles beside a name.
  Write short facts out. A dropdown in a settings row keeps its up and down chevron
  ([Decisions](references/design-terms.md#decisions)). Show and hide are an eye and a
  slashed eye, never a word in a button.
- **Setup as a list.** Every step on one page, each with its own Set Up button. Ask one
  question a screen and move on with Continue.
- **A run of raw names.** Tools, permissions or tags as comma-separated code
  names. Use pills in words, grouped by what they can do.
- **Words where a familiar icon would do.** Use icons alone in toolbars and row
  actions, with an accessible name. Use icon and label in navigation. Use one
  icon set at one size per context. Never put two icons that mean the same thing side by side.
- **Missing structure.** Comparable records belong in a table, failures and
  alerts included. A single object with a visual or a setup step can be a card. Nothing should float without a container or
  an alignment line it shares with its neighbors.
- **Sibling sites that drift.** Different type, spacing, component shapes, stroke
  weights or tone across related products. Only the logo and accent may differ.
- **Animation ahead of clarity.** A clean, static page beats a moving one. Fix
  blur and legibility before adding motion. Logos and icons are vector files.
- **Fonts that silently fall back.** Check the computed font family in the
  browser. A correct stylesheet does not prove the font loaded.
- **Inconsistent controls.** Chevrons, icon sizes and button heights that
  differ between similar controls, or content that overflows its button.
- **Copying a reference.** A link the user shares is something to study. See
  [who to study](references/who-to-study.md) for how.
- **Drawn instead of made.** Letters drawn from nothing, and SVG gradients
  that imitate 3D. Start from a typeface, a real 3D render or a video.
- **Rejected work that comes back.** An element, color or label the user
  removed reappears. Check the decision log before each change.
- **A different build than the user's.** The preview serves another branch or
  a stale server. Confirm the commit on the URL the user opens.

The theme and terminal examples below are optional examples, not website
defaults.

## Theme & Font

| Element | Choice |
|---------|--------|
| Theme | <your theme> (example: Cyberdream, 256-color) |
| Font | <your font> (example: MonaspiceNe Nerd Font, 16pt) |

Example palette (Cyberdream -- substitute your own):

| Color | Hex |
|-------|-----|
| Background | `#16181a` |
| Foreground | `#ffffff` |
| Red | `#ff6e5e` |
| Green | `#5eff6c` |
| Yellow | `#f1ff5e` |
| Blue | `#5ea1ff` |
| Magenta | `#bd5eff` |
| Cyan | `#5ef1ff` |
| Selection | `#3c4048` |

## anyshot Demo Template

Terminal demos are recorded with a consistent template using whatever recorder you prefer (this portfolio uses [anyshot](https://github.com/urmzd/anyshot)):

```toml
[output]
dir = "./showcase"
formats = [{ output_type = "gif" }, { output_type = "png" }]

[[scenes]]
type = "terminal"
name = "demo"
theme = "dracula"
cols = 100
rows = 24
frame_duration = 80

[[scenes.interactions]]
type = "type"
text = "export PS1='> '"
hidden = true

[[scenes.interactions]]
type = "key"
key = "enter"
hidden = true

[[scenes.interactions]]
type = "wait"
duration = 500
hidden = true

# Demo commands go here
[[scenes.interactions]]
type = "type"
text = "<command>"
speed = 50

[[scenes.interactions]]
type = "key"
key = "enter"

[[scenes.interactions]]
type = "wait"
duration = 2000
```

## anyshot Demo Capture

anyshot automates demo capture with `anyshot.toml` config:

- **Scene types:** web (Chrome DevTools), terminal (PTY→SVG→PNG), screen (xcap)
- **Output formats:** png, gif
- **Standard output dir:** `showcase/` (default: `./anyshot-output`)
- **Naming:** `demo.png`, `demo.gif`, `demo-<feature>.png`
- **CI integration:** invoke your recorder via a reusable action (this portfolio uses `urmzd/anyshot@v0`)

## Asset Directory Convention

`showcase/` directory: `demo.png` or `demo.gif` (hero, 80% width), `demo-<feature>.png` (feature captures), `example_results/` (gallery, 30% width each).

## Demo Priority

anyshot (automated) > manual screenshots

## Branding Consistency

Your chosen theme + font applied consistently across (example: Cyberdream + MonaspiceNe):
- Terminal demos (anyshot)
- GitHub Actions branding (`icon` + `color`)
- github-metrics SVGs
