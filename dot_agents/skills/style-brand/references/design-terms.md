# Design terms

What the owner means by "consistent", "clean", "aligned" and the other words
that come up in UI feedback. Read the entry for each word in the ask before you
change anything. Then run the matching prompt from the [prompt
library](prompts.md).

## Where these come from

- **Feedback.** About 900 UI complaints from typed prompts, October 2025 to
  December 2026. Keyword counts put clutter first, then alignment and spacing,
  then navigation. The counts are rough, because one complaint can match
  several themes.
- **Decisions.** The owner settled the points where past feedback disagreed,
  on 2026-12-25. Four came from A/B pairs built from flagged screenshots.
- Lines marked **Decided** are the owner's choice. The other lines are working
  defaults. A project's own design notes can override both.

## Decisions

| Topic | Decided | Not chosen |
|---|---|---|
| Across products | Same system, own logo and one accent | One look everywhere; unrelated looks |
| Rare actions | One "..." menu. Frequent actions stay visible at full strength | Every action shown small; everything hidden |
| Icon or label | Depends on the place, see [Icons](#icons) | One rule for every place |
| Motion | Bold on sites, quiet in apps | Quiet everywhere; expressive everywhere |
| Color in product UI | Neutral surfaces. Color carries meaning | Strict black and white; more brand color |
| Density | Dense data, few controls | Spacious; compact everywhere |
| Scrolling | Each pane scrolls as one piece. The composer stays fixed | Only one list inside a pane scrolls |
| Dropdown in a settings row | The value in a box, as every button has, with no chevron (changed 2026-12-26: "no chevrons anywhere") | An up and down chevron after the value; a bare value with no box |
| Failures and alerts | Table rows | One card per failure |
| Tabs with page actions | Hybrid: underlined tabs, search icon and main button in one row, one line across the full width | Two rows; a grouped switch |
| Help for a setting | Label plus one short line | Label only with an info icon |

The [example page](examples/choices.html) draws the last four, wrong and right.
[See it as an image](examples/choices.jpg).

---

## Consistent

**Means.** The same thing looks and behaves the same everywhere. A person who
learns a control once never learns it again. It has three levels.

| Level | Must match | May differ |
|---|---|---|
| Within one screen | Height, radius, icon size and text style of controls with the same job. Card shape and background. Capitalization | Content |
| Across screens of one product | Page header, tab bar, empty state, table, dialog, and the word for each thing | Layout that serves a different task |
| Across products (**Decided**) | Type, spacing scale, radius, icon set, button and card shapes, tone | Logo and one accent color |

**Feedback.** "some have grey backgrounds; some don't". "why is the
capitalization/bolding different". Button "sizing inconsistency is very
strange".

- **Wrong:** a settings page uses the browser's own select, and the next page
  uses the product's select.
- **Right:** both pages import the same select component.
- **Wrong:** one object is a "tool server" in the menu and an "MCP" on the page.
- **Right:** one name in the menu, the page title, the empty state and the docs.

**Check.** Put both screens side by side. Read the computed height, radius,
font size, color and gap of each matching pair. Each pair is equal, or the
report gives a reason. Prompt: [`consistent`](prompts.md#consistent).

## Clean

**Means.** Every element has a job, and the eye finds the main one first.
Clean is about fewer controls and words. It does not mean an empty screen.

**Feedback.** "too many links on the landing page; keep it focused". "remove
the ask/auto label next to the icon". Also "why is the UI so sparse".

Sort every element into one of four groups (**Decided**):

| The element | Do this |
|---|---|
| Has no job, or repeats another element | Delete it |
| Used on most visits | Keep it visible at full strength |
| Useful but rare | Move it to one "..." menu |
| Is a record the person came to read | Keep it, and use the width for it |

- **Wrong:** grey out an action or show it only on hover to make a row calmer.
- **Right:** keep retry visible. Move copy ID and report to the "..." menu.
- **Wrong:** delete useful records, and leave half the screen blank.
- **Right:** a full-width table of records with one button above it.

**Check.** The count of controls and words went down. The count of useful
records did not. Prompt: [`clean`](prompts.md#clean).

## Aligned

**Means.** Edges that belong together share one line, and equal gaps mean equal
relationships. Nothing touches, overlaps or falls out of its container.

**Feedback.** "whats with the chevrons falling or touch the box". Labels and
lines overlap. A button covers message text. The composer "expands randomly".

| Part | Default |
|---|---|
| Column | One left edge for the title, the text and the controls |
| Row | Text, icon and control share one vertical center |
| Inside a control | The right inset of the icon equals the left inset of the text, often 12px |
| Gaps | From the project's spacing scale. The gap inside a group is smaller than the gap between groups |
| Floating button | Never covers text. Reserve space for it |
| Changing state | Selection, loading and hover do not move or resize anything |

- **Wrong:** a chevron 2px from the border, with the text 34px from the other side.
- **Right:** both sit 12px from their border.
- **Wrong:** the content column is centered in the window while a sidebar is open.
- **Right:** it is centered in the space that remains.

**Check.** Read `getBoundingClientRect()` for the edges you claim are equal.
Test the longest real label, an empty value, 390px and 1440px. Prompt:
[`align`](prompts.md#align).

## Navigation

**Means.** A person knows where they are, what is one click away, and what will
scroll.

**Feedback.** "strange tab experience ... odd separation". "why is only recent
scrolling instead of the full pane". Avoid "nested behaviour in drawers".

- **Tabs** switch views of the same object. **Pages** are different objects.
  A **drawer** is a short look at one record without leaving the list. A
  **dialog** is one decision.
- **Tabs with page actions (Decided).** One row: underlined tabs on the left,
  the search icon and the main button on the right. One line runs under the
  whole row. On a phone the tabs keep the first row and the actions move below.
- **Scrolling (Decided).** The sidebar scrolls as one piece, and so does the
  content. Only the composer stays fixed. No scroll area sits inside another.
- **Wrong:** the tab line stops before the search field, so the header looks cut.
- **Wrong:** a drawer that opens a second drawer, or tabs inside tabs.
- **Right:** open the second object as a page, with a way back.

**Check.** Name the kind of each container. Scroll with the pointer over each
part of the pane. Use Back, Forward and reload. Prompt:
[`navigate`](prompts.md#navigate).

## Clear words

**Means.** Each word tells the person something the screen does not already show.
"Word vomit" is labels, helper text and headings that repeat each other, or
that explain how the system works instead of what the person can do.

**Feedback.** "word vomit; no structure". "run and answer doesn't make sense".

- **Settings (Decided).** A label, then one line of about six words. The line
  states the effect. It does not repeat the label.
- **Elsewhere.** No helper line by default.
- **Wrong:** "Only when tagged. On, it answers only a message that names it, and
  is never asked about one that names no agent."
- **Right:** "Only when tagged. Ignores messages that do not name it."
- **Wrong:** a failure row with the headings "What happened", "Suggested next
  step" and "Where", plus a run ID and an alert ID.
- **Right:** title, cause, time and actions. The IDs go in the "..." menu.

**Check.** Cover each line in turn. If nothing is lost, delete it. A person new
to the product can say what each control does. Prompt:
[`words`](prompts.md#words).

## Icons

**Means.** A familiar picture replaces a word where space is tight, and each
picture has one meaning.

**Decided by place:**

| Place | Show |
|---|---|
| Toolbar, composer, row actions | Icon only, with a tooltip and an accessible name |
| Navigation and settings lists | Icon and label |
| Primary button | Label only |
| Status | Icon and color, plus a word when the color alone is unclear |

**Feedback.** "stick with either", about a control that showed an icon and a
label that said the same thing. "lack of icons". "logos are missing".

- **Wrong:** a row with "Retry" as a word, a check icon and a text link.
- **Right:** three icons of one size from one set.
- **Wrong:** a letter in a box in place of a real service logo.
- **Right:** the official logo file, in its own colors.

**Check.** Every group uses one style. Hover each icon and read the tooltip.
Prompt: [`icons`](prompts.md#icons).

## Color and type

**Means.** Color answers a question: what do I press, what is selected, what is
wrong. Type size and weight show what to read first.

**Feedback.** "random colours". Also "lack of colours; branding". Both are the
same problem: color without meaning, or meaning without color.

**Decided for product UI:**

- Surfaces are black, white and grey.
- The accent marks the current selection, focus and, where the project uses it,
  the primary action.
- Green, amber and red mean status only.
- Third-party logos keep their own colors.

- **Wrong:** a blue border on a card because the card looked plain.
- **Right:** a neutral card, with a red icon because the run failed.

**Check.** Say what each color on the screen means. If two colors mean the same
thing, or one color means two things, fix it. Check contrast in light and dark.
Prompt: [`color`](prompts.md#color).

## Generic, or "AI slop"

**Means.** The owner's own definition: an "overload of words, components", and
"legacy UI choices over modern defaults". The example given was dropdowns drawn
as "little squares without indication of what should be dropped".

| Reject | Use |
|---|---|
| A value that looks like plain text, or a menu that opens somewhere else | The value in a box with an edge, and no chevron. The menu opens at the control and marks the current choice |
| The browser's own select, date picker or alert | The product's component, with keyboard and screen reader support kept |
| A menu that opens far from its control | A menu anchored to the control |
| A heading, a subtitle, a badge and a helper line on every block | A title and the content |
| A card around every item | Rows in a table for records of the same kind |
| Gradients, glows and colored borders with no meaning | Plain surfaces and quiet borders |

**Check.** Point at each control from arm's length and say what it does before
you click it. Prompt: [`modern`](prompts.md#modern).

## Records

**Means.** Things of the same kind can be compared line by line.

- **Failures, alerts, runs, members (Decided).** Table rows: status icon, title
  with one line of cause, time, then icon actions in fixed columns.
- **One object with a visual or a setup step.** A card is fine, for example an
  app in a store.
- **Wrong:** a failure shown as two loose columns of labeled text.
- **Right:** the row. Open the record itself for the full story.

**Check.** The same field sits at the same horizontal position in every row.

## Motion

**Means.** On a site, one scene can carry the story. In an app, motion only shows
where something came from or went (**Decided**).

| Surface | Allowed |
|---|---|
| Landing page | One cinematic scene. The text is readable at once, before and without the motion |
| Product UI | Short transitions, about 150 to 250ms, for open, close, move and reorder |
| Both | Real depth for 3D. No loop that never ends beside text. Reduced motion respected |

**Feedback.** "I want proper cubes", about flat shapes posing as 3D. "not only
does it lag but it jumps". Also "remove the animation; focus on text loading
and clarity".

**Check.** Record it. Then turn motion off and confirm the page still makes
sense. Prompt: [`motion`](prompts.md#motion).

## Regressed

**Means.** Something the person approved is gone, or something they removed is
back.

**Feedback.** "why did this come back?". "why did all of our UI changes
regress?". A render was asked about four times after it disappeared.

- **Wrong:** redo the change by hand on the current branch.
- **Right:** find the commit that lost it, restore it, and say why it was lost.

**Check.** Compare the last approved capture with the screen now. Prompt:
[`regress`](prompts.md#regress).
