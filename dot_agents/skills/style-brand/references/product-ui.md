# Product UI rules

Rules for app screens, settings, stores and setup flows. Each one started as a
correction a person gave on a real product screen, most of them more than once.
They add to the [web design standard](web-design.md). A project's own standards
win where they differ.

## Controls

- **A control looks like one before anyone touches it.** A verb in a row is a
  button with an edge. A way back or "See all" is underlined. Muted words that
  only change under a pointer read as a caption, and nobody presses a caption.
  The person said: "set up without buttons? looks like wording".
- **The button says which way it goes.** Set Up starts something, Change opens
  something finished, Hide closes what is open and is the quieter of the two.
- **No small arrows on controls.** No chevron, no browser triangle and no ▸ beside
  a name. What opens in place ends in a small Show or Hide button. A menu's
  button is its words alone. Keep a right arrow only for a link to another page.
- **The whole row can be the target**, and the button is still drawn.
- **One primary action in view.** Taking away is never as loud as adding: Remove
  is last in the ⋮ menu and asks once.

## Showing and hiding

- **Write short facts out.** A model, a status, a count or a list of tools is never
  folded. If the row has no room, it goes in the drawer the row opens.
- **Fold only what is long and rarely needed**: a schema, raw JSON, a form for the
  rare case. A fold holds no fold.

## Lists of facts

- **Never a run of names.** `file_read, web_fetch, shell` is noise. Draw each as a
  pill, in words a person would say, with the mark of the service it belongs to.
  Keep the raw name on hover. Where the raw name is what someone approves, show it.
- **Group by consequence.** Tools and permissions go under Can read, Can write and
  Destructive, in that order, each with a short line on what it means. Leave out
  an empty group.
- **Take the group from the system that enforces it**, never from the name. If the
  API does not say, add it to the API. Something unknown counts as a write.
- **More than about six of anything needs headings.**

## Rows and stores

- **A row is a mark, a name, a line or two, where it stands, one verb, then ⋮.** Use
  one row component for the same kind of thing on every page.
- **A store is a list of things to add.** Its row says Add or Connect, then Added.
  The row opens a drawer with everything else, and the drawer's main action stays
  on its bottom edge.
- **Every store in a product looks the same.** Compare a new one with the oldest one
  before you call it done.

## Pages and tabs

- **Tabs are the kinds of thing a person keeps.** A place that only adds to one of
  them is a page opened from it, with a path back in its header. It is not a tab.
- **One place, one name**: in its title, the control that opens it, search, messages
  and docs.
- **A header is a title or tabs, with no line of explanation under it.**
- **Everything ends at the same two edges.** Do not cap a list narrower than the
  header's actions. Narrow the whole page for a form or a guide.

## Before you call it done

1. Look at it at 1280 and 390 wide, in light and dark.
2. Put it beside its nearest sibling page. The same kind of thing looks and works
   the same on both. If not, move both to one component.
3. Point at each thing that can be pressed, without moving the pointer over it. If
   you have to guess, it needs an edge or an underline.
4. Read each list aloud. If it is a run of code names, group it and use words.
5. Take out every arrow, box in a box and helper line a person would not miss.

## Component libraries

People share lists of libraries and ask if they help. Find the job first. Most
"make it look premium" asks are about grouping, alignment or a missing button, and
no library fixes those.

1. Use the project's own component if it has one. A second set of buttons, motion
   or tokens is a new inconsistency.
2. If it has none, copy one component's source in and restyle it to the project's
   tokens. Do not add a whole library for one effect.
3. Read the licence file and the added dependencies before you copy. Motion is
   about 1 MB unpacked on npm.
4. Decorative text, backgrounds and card effects belong on a landing page, never
   on a screen where someone works.

Checked 2026-12-25 through web search, not by opening each site. Read the licence
again before use.

| Library | Good for | Licence, as reported |
|---|---|---|
| [affectUI](https://affectui.com) | Study for agent activity, steps and approvals | MIT for the free set, paid Pro. The npm package `affectui` looks like another project. Do not install it by name |
| [Motion Primitives](https://motion-primitives.com) | Small state changes. In beta | MIT. Needs Motion |
| [Animate UI](https://animate-ui.com) | Animated versions of shadcn parts | MIT. Needs Motion |
| [Cult UI](https://www.cult-ui.com) | Landing page pieces, added through the shadcn CLI | MIT |
| [React Bits](https://reactbits.dev) | Animated text and backgrounds on a landing page | MIT with Commons Clause, which limits resale |
| [Aceternity UI](https://ui.aceternity.com) | Landing page effects | Its own licence, not a standard open source one |
| [Libraries.dev](https://libraries.dev) | Avatars, thinking indicators, voice visuals | Not verified |
