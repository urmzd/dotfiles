# UI work practices

How to take a UI, design, brand or product ask from a person and deliver what
they meant. Read this before any such ask. The [web design
standard](web-design.md) says what good looks like. This file says how to work
so the result reaches it.

## Where these come from

A review of 689 UI, design and product asks to Claude Code and Codex, from
January to December 2026. About one ask in four (173) needed a correction.
Asks with an objective check (a label, a route, a tab) mostly landed. Asks
that needed taste failed most: brand, logo and animation asks failed 43% of
the time, landing pages 36%.

| Practice | Misses it prevents |
|---|---|
| [1. Echo the ask as a list](#1-echo-the-ask-as-a-list) | 29 dropped items |
| [2. Act, show or answer](#2-act-show-or-answer) | 28 plans instead of work, or work instead of an answer |
| [3. Take principles from a reference, never its skin](#3-take-principles-from-a-reference-never-its-skin) | most of 47 misreads |
| [4. Turn taste words into checks](#4-turn-taste-words-into-checks) | 26 generic or overbuilt looks |
| [5. Remove before you add](#5-remove-before-you-add) | 18 unrequested additions |
| [6. Look where the person looks](#6-look-where-the-person-looks) | 27 unverified "done" claims |
| [7. Keep a decision log](#7-keep-a-decision-log) | 22 regressions |
| [8. Copy names exactly](#8-copy-names-exactly) | misread names and words |
| [9. Fix the pattern, not the instance](#9-fix-the-pattern-not-the-instance) | inconsistent fixes |
| [10. Make marks and motion, do not draw them](#10-make-marks-and-motion-do-not-draw-them) | most brand and animation misses |
| [11. Measure what the person feels](#11-measure-what-the-person-feels) | felt-performance misses |
| [12. Turn a correction into a rule](#12-turn-a-correction-into-a-rule) | "I've asked this several times" |

---

## 1. Echo the ask as a list

**What goes wrong.** People send one message with four to six asks, often with
screenshots. The agent does the first one or two and reports success. The
person comes back with "what work did I request that remains".

**Do this.**

1. Split the message into items. Write each one as a line, in the person's
   words.
2. For each screenshot, say what you think it points at: the element and the
   problem.
3. Mark each item: do now, ask first, or out of scope (with the reason).
4. Show the list in one short block before you start, then work.
5. End with the same list. Give each item a state: done, partly done, not done.
   Say why for anything not done.

**Check.** The final report has one line for every item in the message.

**References.** Atul Gawande, *The Checklist Manifesto* (2009): a short
read-do list catches the steps that experts skip under load.

## 2. Act, show or answer

**What goes wrong.** Two opposite failures. Asked "what do you think?", the
agent changes code or pushes a pull request. Asked to fix something, it writes
a plan file or asks three questions. Asked "show me", it builds the feature in
the product and opens a pull request.

**Do this.** Decide which kind of ask each item is.

| The person says | Kind | You deliver |
|---|---|---|
| fix, remove, change, make it | **Act** | The change, running, with screenshots |
| show me, open it, preview, what would it look like, storybook | **Show** | A throwaway preview, already open on their screen. No product change, no pull request |
| what do you think, should we, is this better, think it through | **Answer** | Your view and one recommendation. No code, no plan file |

1. When a message mixes kinds, answer first, then show, then act.
2. Ask a question only when a wrong guess is costly to undo. Otherwise state
   your guess in one line and carry on.
3. Do not merge or deploy work the person just called not good enough.
4. Open every Show yourself, for example with `open <path or URL>` on macOS.
   After each update, open it again so the person sees the new version. Do
   not tell the person to open or refresh it. If a sandbox blocks the open,
   ask to run it outside the sandbox.
5. Build a Show from the product's real components, in a Storybook story
   when the app can render them alone. A static page that redraws the
   components drifts from the product. Use one only when no component can
   render alone, and say so in the report.
6. Write every path in full, from `/`. A path that starts at a hidden folder
   name is read against the wrong folder.

**Check.** No commit for an Answer. No plan file for an Act. Every Show is
open on the person's screen, with its full path or URL in the report.

**References.** Dust on prototypes over mockups, in [who to
study](who-to-study.md). [Storybook](https://storybook.js.org/docs) for
showing a component in isolation without touching the product.

## 3. Take principles from a reference, never its skin

**What goes wrong.** The person shares screenshots of an app they like. The
agent redraws the product in that app's palette and layout. In one review the
person answered: "that looks all terrible; it changes the colour scheme". In
another, a shared site became five new logos when the ask was one brand
principle.

**Do this.**

1. Write what the person likes, in their words. If they did not say, state
   your guess.
2. Name two or three principles, each with the measurement that makes it
   work. Example: "a setting is one row: label, current value, one button".
3. Write what stays: the product's palette, type, logo, names and components.
4. Build the principle with the product's own tokens and components.
5. Show the reference, the before and the after side by side.
6. Study a product by looking at it. Do not message its bots, sign up, or act
   in it unless asked.

**Check.** The diff changes no color, font or logo token unless the person
asked for it.

**References.** [Jakob's law](https://lawsofux.com/jakobs-law/): people
expect your product to work like the ones they know, so borrow the pattern,
not the look. Nielsen Norman Group, [Maintain consistency and adhere to
standards](https://www.nngroup.com/articles/consistency-and-standards/). The study steps in [who to study](who-to-study.md).

## 4. Turn taste words into checks

**What goes wrong.** "Clean", "modern", "cinematic", "3D", "professional".
The agent reads each word its own way. Results the person called "ugly",
"too much going on", "not actually cinematic", "looks 2D".

**Do this.** Before you build, look the word up in [design
terms](design-terms.md), which has the owner's decisions and examples. Write
what the word means for this screen as checks. State it in one line and carry on, or ask if the cost of a miss is
high.

| Word | Default checks |
|---|---|
| **Consistent** | Matching parts have equal measured height, radius, type, color and gap. One name for each thing. |
| **Clean** | Fewer controls and words than before, with the useful records kept. One accent color with one meaning. One or two type families, at most four sizes. Everything on one grid. Nothing on screen without a job. |
| **Modern** | The product's own components at current platform conventions. Solid surfaces, quiet borders, no decorative gradients or glows. Generous, consistent spacing. |
| **Cinematic** | A storyboard of three to five shots. One subject per viewport. Motion tied to scroll or time, with real depth (a 3D render or video), not layered flat shapes. Nothing competes with the subject. |
| **3D** | Real geometry, light and shadow: a 3D scene, or a pre-rendered video or image sequence. Never SVG gradients that imitate depth. |
| **Professional** | Matches its sibling products. Real content, no placeholders, no promises the product cannot keep. |
| **Focused / centered** | One primary element on the optical center, measured in the browser. Secondary content does not pull the eye away. |

**Check.** The report names the checks and shows that each one passes on the
screenshot.

**References.** Nielsen Norman Group, [Microsoft desirability toolkit product reaction
words](https://www.nngroup.com/articles/desirability-reaction-words/): pin
adjectives down by having people choose words. Adam Wathan and Steve
Schoger, [Refactoring UI](https://www.refactoringui.com/). [Material motion](https://m3.material.io/styles/motion/overview)
for durations and easing.

## 5. Remove before you add

**What goes wrong.** Asked to "clean it up", the agent adds: a drawer, a
dashboard, labels, an early-access button, a new route, a second API. The
person answers "We don't want that" or "That's too much".

**Do this.**

1. Treat "clean up", "simplify" and "fix" as permission to remove, not to add.
2. For every element on the screen, ask: what does the person do or learn
   with it? Remove the ones with no answer.
3. Add nothing the person did not ask for: no new pages, controls, copy,
   calls to action or features. If something seems missing, propose it in
   one line.
4. Never add promises the product cannot keep: waitlists, early access,
   pricing, guarantees.

**Check.** The count of elements on the screen went down or stayed the same.

**References.** Dieter Rams, ["Less, but
better"](https://www.vitsoe.com/us/about/good-design). Karri Saarinen,
every feature should earn its place, in [who to study](who-to-study.md).

## 6. Look where the person looks

**What goes wrong.** The agent says "fixed" or "centered" from the code, or
after a check in a different browser or a different build. The person sees
the old page, a black page in Safari, or cards that still slide left to
right.

**Do this.**

1. Open the same URL and port the person uses. Confirm that server runs your
   commit, not an older build or another branch. For a public site, that is
   the public URL, not a local copy of its build.
2. Capture a phone width and a desktop width, in light and dark. Set the
   phone width with viewport emulation: the chrome-devtools `emulate` tool,
   a Playwright `viewport`, or CDP `Emulation.setDeviceMetricsOverride`. Do
   not use Chrome's `--window-size`: on macOS the viewport stays at least 500
   pixels wide and the image is cropped. Read `window.innerWidth` and confirm it
   matches the width you asked for. An image of the right size can still
   show a cropped wider layout.
3. If a sandbox blocks the browser, for example `net::ERR_ACCESS_DENIED` on
   `127.0.0.1`, ask to run the capture outside the sandbox. Do not drop the
   page from the report.
4. Test the person's browser. If they use Safari, test Safari: Playwright's
   WebKit is not Safari.
5. For motion, record a short video or a strip of frames. One still does not
   prove an animation.
6. Put your capture next to the person's screenshot and compare.
7. Measure what you claim. "Centered" means you read the box positions in
   the browser.
8. Name every state you did not see.

**Check.** The report lists the capture paths and says what was not seen.

**References.** Playwright, [Browsers](https://playwright.dev/docs/browsers)
(its WebKit is built from WebKit sources ahead of Safari and does not drive
branded Safari) and [visual
comparisons](https://playwright.dev/docs/test-snapshots).

## 7. Keep a decision log

**What goes wrong.** The person rejects something. Two turns later it comes
back: eyes on a splash page, a color they removed, a global setting they
said belongs on the agent. One wrong spelling was saved to memory and then
used for a repository name. A shown variant gets lost: a scroll-driven planet
was shown in a local gallery, left in a draft pull request, and never
recorded. The next sessions did not know it existed, and the person asked
four times where it went.

**Do this.**

1. When the person decides or rejects something, write one line: the date,
   the decision and their words.
2. Keep the log in the project's design notes, for example
   `docs/design/decisions.md`. Never keep it only in the conversation: the
   next session cannot read it there.
3. Give every variant you show a row in the log: its name, where it lives,
   and its state (chosen, rejected or pending). Update the row when the
   person decides.
4. Commit the source of every variant you show: the scene, the render
   script, the storyboard. A screenshot or a local preview is not a source.
5. Read the log before every visual change.
6. A rejected element does not come back unless the person asks for it.

**Check.** Any change to a logged item cites the log line. Every variant
shown in the session has a log row and a committed source.

**References.** Michael Nygard, [Documenting architecture
decisions](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions):
the same record, used for design choices.

## 8. Copy names exactly

**What goes wrong.** The person typed a studio name with no space. The agent
added a letter, said the original was wrong, saved its version to memory and
renamed the repository. It took a day to undo.

**Do this.**

1. Copy names, brands and handles exactly as typed.
2. When a word is unclear, ask one question. Do not guess and run with it.
3. Never save a guessed name or spelling to memory.

**Check.** Every name in the diff matches the person's text, letter for
letter.

## 9. Fix the pattern, not the instance

**What goes wrong.** The agent fixes the screen in the screenshot. The same
problem stays on the next screen. Some pickers get icons and some get labels.
Body-part labels leave one place and stay on another.

**Do this.**

1. After a fix, search the codebase for the same component or pattern.
2. Fix every instance, or list the ones left and why.
3. Within one group of controls, use one style. The [place decides
   it](design-terms.md#icons): icon only, label only, or icon and label.
4. Use a table for comparable records, failures and alerts included. A card
   fits a single object with a visual or a setup step.

**Check.** A search for the old pattern returns nothing, or only the listed
exceptions.

**References.** Nielsen, [ten usability
heuristics](https://www.nngroup.com/articles/ten-usability-heuristics/)
(4: consistency and standards). Brad Frost, [Atomic
design](https://atomicdesign.bradfrost.com/chapter-2/). Nielsen Norman Group
on [cards](https://www.nngroup.com/articles/cards-component/), [data
tables](https://www.nngroup.com/articles/data-tables/) and [icon
usability](https://www.nngroup.com/articles/icon-usability/).

## 10. Make marks and motion, do not draw them

**What goes wrong.** Monograms drawn letter by letter read as the wrong
characters. Mascots meant to be 3D come out flat. A "cinematic" page ships
as one still image and a button.

**Do this.**

1. Start a wordmark or monogram from a real typeface. Adjust it, do not draw
   it from nothing.
2. Test a mark at 16, 24 and 48 pixels and in one color before you show it.
3. Reuse the project's existing logo file. Never redraw it by accident.
4. Storyboard motion first: three to five frames with their timing. Get a
   yes before you build.
5. Build depth with real tools: a 3D scene, a rendered video or an image
   sequence.
6. Animate `transform` and `opacity`, hold 60 frames per second, and honor
   reduced motion.
7. Show options in a gallery. A mark or animation merges only after the
   person approves it.

**Check.** The mark reads correctly at 16 pixels. The animation recording
matches the storyboard.

**References.** Chermayeff and Geismar, *Identify* (2011). David Airey, *Logo
Design Love* (2014). Apple, [Motion](https://developer.apple.com/design/human-interface-guidelines/motion).
MDN, [prefers-reduced-motion](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion).

## 11. Measure what the person feels

**What goes wrong.** "Why is it slow?" gets an answer about server size. The
composer still loads after everything else, and the page still jumps.

**Do this.**

1. Walk the person's path and time it: first paint, the first control they
   use, the response to their first input.
2. Load the primary control first. Load everything else after it.
3. Keep loading states the same size and shape as the final layout.
4. Measure input delay and layout shift in the browser before you blame
   infrastructure.

**Check.** The first control responds within 0.1 seconds of input, and
nothing moves after it appears.

**References.** Nielsen Norman Group, [response time
limits](https://www.nngroup.com/articles/response-times-3-important-limits/)
and [skeleton screens](https://www.nngroup.com/articles/skeleton-screens/).
web.dev, [Interaction to Next Paint](https://web.dev/articles/inp) and
[Cumulative Layout Shift](https://web.dev/articles/cls).

## 12. Turn a correction into a rule

**What goes wrong.** The person says a pattern looks wrong. The agent fixes that
screen. A month later a new screen has the same pattern, and the person writes
"I've asked this several times".

**Do this.**

1. Fix every place that has the pattern, not only the one in the screenshot
   (practice 9).
2. Write the rule where the next session reads it: the project's `AGENTS.md`, and
   its UI standards page if it has one. Quote the person's words and the date.
3. Add a check that fails when the pattern comes back, such as a test that
   searches the source. List each exception with its reason.
4. If the rule fits any product, add it to [Product UI rules](product-ui.md) in
   the dotfiles source, not in the deployed copy.
5. Say what you wrote, and where, in the report.

**Check.** The rule is in a file that loads by itself, and the check fails on the
old code.
