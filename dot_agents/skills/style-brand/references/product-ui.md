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
  something finished. A button with a word does something.
- **Show and hide are an eye and a slashed eye**, alone, with no box and no word. They
  only change what is in view. The person said: "should just be the eye or eye with
  the slash; why is there buttons for that?" Give the icon a label for a screen
  reader, and keep the same element when it changes, so focus stays on it.
- **A mark that opens or shows something has one size and two places.** After a heading
  or a line of text it is 8px past the last word. In a row of a box, a list or a table
  it is last, at the right edge, so the marks make one column and the counts another.
  Swapping one mark for another is not done until its place is right too. The person
  said, of a page where they had landed anywhere: "what's with the misalignment here?"
  Measure the edges in the browser before showing a page, and add a check that fails.
- **No chevrons anywhere**, and no browser triangle or ▸. The person said it several
  times, then: "no chevrons anywhere, remove the last arrows". What opens in place ends
  in an eye. A dropdown is its value in a box. More choices beside a button are the ⋮
  menu. A row that leads somewhere is pressable as a whole and needs no mark. Back is a
  left arrow with a shaft, and steps through a set are a left and a right one.
- **Next is on the right**, last in its row and the strongest control there, with Back
  just left of it. On a phone both are at the bottom, within reach of a thumb. On a wide
  screen they are at the top right. Next is never on the left, and never only at the end
  of a scroll. The person said of a reading site: "a next page shouldn't be located on
  the left side of the scroll bar".
- **The whole row can be the target**, and the button is still drawn.
- **One primary action in view.** Taking away is never as loud as adding: Remove
  is last in the ⋮ menu and asks once.

## Showing and hiding

- **Write short facts out.** A model, a status, a count or a list of tools is never
  folded. If the row has no room, it goes in the drawer the row opens.
- **Fold only what is long and rarely needed**: a schema, raw JSON, a form for the
  rare case. A fold holds no fold.

## Setting up and onboarding

The person said of a setup page that listed every step with a Set Up button: "think
of onboarding process; it first asks for the name, and then continues; look at linear
as an example".

- **One question a screen**, never a list of steps that open in place. A heading that
  asks, one line on why, the answer, then the actions.
- **Continue is the main action on every screen.** It saves and moves on. Do not call
  it Save on one screen and Connect on the next.
- **Skip only where the product works without an answer.** Always give a way to leave
  and a way back later.
- **The ways out are quiet.** Back is a left arrow and leaving is a cross, icons alone
  with a label, not two boxed words in the corners. Skip is a word with no edge, as wide
  as Continue. Only Continue is a filled button. The person said of boxed Back and Do
  This Later buttons: "can we improve it to be more modern". Two ways out that read the
  same, such as Skip and Do This Later, need to look different.
- **Look at real screens first**: SaaSFrame shows its onboarding screens without an
  account, for example [Linear's](https://www.saasframe.io/flows/linear-onboarding).
- **Choose, then give.** Pick from a short list on one screen, and ask for what the
  choice takes on the next.
- **Nothing moves but the question.** Heading, Back, the way out and the progress dots
  keep their places. The actions stay in view under a long screen.
- **Give it the whole window**, with no navigation beside it, and give every screen an
  address, so the browser's Back works.
- **End in the product**, on the first piece of real work, not on a summary.
- **A page that needs setting up shows one Set Up button into this flow**, never a list
  of Add buttons. The person asked for a project's page in "the same onboarding style".
  List what is set already under the button, each with Edit or View, all one width, and
  leave out a step with nothing to answer.
- **Work the steps out from what is there**, so a person who comes back starts at what
  is left and nothing is ticked by hand.
- **Making a thing is a guide too.** Its first screen asks the name and Continue makes
  it, so leaving at any point keeps what was answered.
- **Say what a choice costs before it is made**, once, as the label over the rows it is
  true of.

## Names

A person had to ask what a corpus was, how it differed from the library, and about
"artifacts vs corpus", then said: "make it consistent then please".

- **A thing has one name everywhere it is read**: titles, buttons, errors, messages and
  what an agent is told. Pick the word its users would say.
- **A word of the API or the code stays there.** Keep paths, fields and tool names as
  they are, so nothing breaks, and never show them.
- **Define the names in one place**, say in one line under each what it is for, and add
  a test that fails when an old name comes back.

## Lining up

A person sent a phone screenshot of a setup list whose inner rows sat in a second
box, so their buttons ended short of the outer ones: "can we please keep this
aligned useless parts can go away or have the labels above - we need more
consistency".

- **A list keeps one set of columns at every depth**: a mark, the words, a control.
  An indent never moves a control off its edge. What opens under a row starts where
  the row's words do.
- **Marks of different sizes share one centre line.** A picture, a step's icon and a
  bell that start lines one under the other stand in one column, each centred in it. A
  state is a dot on the mark, not a second mark that pushes it over. The person said,
  of a bell beside its dot: "fix this weird alignment here too".
- **Never a box in a box.** Inside a box, use hairlines and space.
- **Buttons in a column are one width.** Set a least width that fits the longest
  word, and check it on a touch screen, where button styles often change.
- **Actions line up too.** A form is its fields, then its actions under them, all one
  width. Two buttons sized by their own words, one under the other, look like a
  mistake. On a phone, run them from the words to the end of the control column.
- **Closed rows are one line and one height.** Show help once the row is open.
- **Say what rows share once, in a label above them**, not on each row.
- **Measure it.** Read the left and right edges of every control in the list at 1280
  and 390 wide, in each open state. More than one value means it is not aligned.

## Files

- **Every file shows what it looks like**, over its name, wherever it is attached,
  picked, changed or handed back: the picture, the first lines, the first rows in
  their columns, or the first page. The person said: "capture.png should also show its
  preview; file previews are a must". A name in a pill is not a preview.
- **The preview's lines start on the name's edge**, with no page drawn inside the
  card. A long name is cut before its type, so `.pdf` is always read.
- **Pressing it opens it there.** A download is beside it once open, and is what
  pressing does only for a file that cannot be shown.
- **Check the awkward ones**: a scan, a wide sheet, a long name, an empty file, and one
  too large to read ahead. A blank frame is worse than the file's kind.

## Less on the page

- **Delete text a person can act without.** A field has one label. Its second line is
  for an error or a fact they cannot guess. A setting has its label and one short line
  ([Decisions](design-terms.md#decisions)).
- **Say each fact once on a page.** Secondary detail goes in the drawer or a tooltip.
- **Count and mark only what someone will act on.** A status on every row is noise.
- **Reserve the space.** Loading, hover and selection never move anything, and a
  selected item does not change weight.
- **When you take something out, take out its code and wording too.**

Some of these came from comparing notes with
[deslop-ui](https://github.com/gwevans/skills/blob/main/skills/deslop-ui/SKILL.md),
read 2026-12-25. It has no licence file, so link to it and do not copy it in. It
wants no labels above headings and badges only for exceptions. Here, a small label
above a group of rows is right, and a store row may say Added.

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
5. Measure the edges of the marks, words and controls in each list, open and closed.
6. Take out every chevron, every box in a box, and every helper line a person would
   not miss.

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
