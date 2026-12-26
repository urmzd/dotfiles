# UI prompt library

Ready prompts for UI, design and brand work. Each one carries the [UI work
practices](ui-work-practices.md) so the agent works in the right shape.

## How to use them

- **By name:** `/style-brand <name> <details>` in Claude Code, `$style-brand
  <name> <details>` in Codex. The agent loads the prompt below and fills it
  with your details.
- **By hand:** copy a prompt, replace the `<angle brackets>`, and attach
  screenshots.

The words in these prompts have fixed meanings. Read their entries in [design
terms](design-terms.md) first.

Every prompt works better with these four lines of context:

```text
Product and page: <product, URL or route>
What I like: <what works now, or in a reference>
What stays: <palette, type, logo, layout parts that must not change>
Done means: <what I should see when it is right>
```

| Name | Use when | Kind |
|---|---|---|
| [`fix`](#fix) | Something on a screen is wrong and you have a screenshot | Act |
| [`clean`](#clean) | A screen is cluttered or "not clean" | Act |
| [`consistent`](#consistent) | Two screens or products should match and do not | Act |
| [`align`](#align) | Things are off center, uneven, cut off or overlapping | Act |
| [`navigate`](#navigate) | Tabs, sidebar, drawers or scrolling feel strange | Show, then Act |
| [`words`](#words) | The screen has too much text, or labels do not make sense | Act |
| [`icons`](#icons) | Icons are missing, mixed, or repeat a label | Act |
| [`color`](#color) | Colors look random, or the screen has no character | Act |
| [`modern`](#modern) | It looks generic, dated or like "AI slop" | Show, then Act |
| [`regress`](#regress) | Approved work is gone, or removed work is back | Act |
| [`think`](#think) | You want an opinion or a design direction, no code | Answer |
| [`show`](#show) | You want to see options before anything changes | Show |
| [`study`](#study) | You like another product's UI and want its lessons | Answer, then Show |
| [`sweep`](#sweep) | One fix should apply everywhere | Act |
| [`brand`](#brand) | A logo, wordmark, mascot or brand system | Show |
| [`motion`](#motion) | An animation, splash or "cinematic" page | Show, then Act |
| [`landing`](#landing) | A product or project site that should impress without selling | Show, then Act |
| [`speed`](#speed) | The UI feels slow, laggy or jumpy | Act |
| [`review`](#review) | A second agent checks someone else's UI change | Answer |

---

## fix

```text
Fix what these screenshots show: <screenshots>.
<what is wrong, in my words>

1. List every item in this message as a numbered line, and say what you see in
   each screenshot. Then start.
2. Fix only what is listed. Add nothing new.
3. Search for the same problem on other screens and fix it there too, or list
   where it remains.
4. Open the page I use (<URL>), confirm it runs your commit, and capture phone
   and desktop, light and dark. Put each capture next to my screenshot.
5. Report the list again with done, partly done or not done for each item.
```

## clean

```text
Clean up <screen or URL>. Clean means every element has a job and the main one
is found first. It does not mean an empty screen.
What bothers me most: <for example "too many buttons in the header">

1. List every element on the screen with what a person does or learns from it.
2. Sort each one: delete (no job, or a repeat), keep visible (used on most
   visits), move to one "..." menu (useful but rare), or keep as data.
3. Do not grey out an action or hide it until hover.
4. Keep the useful records and give them the width. Do not add any element,
   page, label or button. The one exception is the "..." menu in step 2.
5. Keep the palette, type and logo.
6. Show before and after at phone and desktop width, in light and dark, with
   the count of controls, words and records for each.
```

## consistent

```text
Make <screen or product A> consistent with <screen or product B>.
The one that is right: <A, B, or "you decide and say why">
What looks different to me: <for example "button heights and card backgrounds">

1. Capture both at the same size and theme, side by side.
2. Make a table of matching parts: page header, buttons, inputs, menus, cards,
   tables, empty states, dialogs, icons, and the word used for each thing.
   Give the measured height, radius, font size, color and gap for each side.
3. Mark each difference: a mistake, or a real difference in the task.
   Between two products, the logo and one accent color may differ. Type,
   spacing, radius, icons and component shapes must match.
4. Fix mistakes in the shared component or token, not on one page.
5. Search for other uses of the old version and move them too.
6. Report the table again with the new values, and the captures.
```

## align

```text
Fix the alignment and spacing on <screen>.
What looks off: <for example "the chevron touches the box">

1. Say what each screenshot shows: the element, its neighbor and the edge that
   should match.
2. Measure before you edit: read the box positions in the browser and list the
   edges and gaps that should be equal, with their values.
3. Fix the parent layout or the shared component. Do not nudge one element
   with a negative margin.
4. Test the longest real label, an empty value, an open menu, and a loading
   state. Nothing overlaps, clips, or moves when the state changes.
5. Check 390, 768 and 1440 wide. Report the measurements before and after.
```

## navigate

```text
The navigation on <screen> feels wrong: <for example "only one list scrolls"
or "the tabs look cut off">.

1. Draw the current structure as a tree: pages, tabs, drawers, dialogs, and
   each area that scrolls.
2. Mark what breaks these rules: tabs switch views of one object, a page is a
   different object, a drawer is a short look at one record, a dialog is one
   decision. Nothing nests inside its own kind.
3. The sidebar scrolls as one piece, and so does the content. Only the composer
   stays fixed.
4. Put tabs, the search icon and the main button in one row, with one line
   across the full width.
5. Show me the new tree and a preview before you move any page. Keep old links
   working.
6. Then build it. Test Back, Forward, reload, keyboard and a phone.
```

## words

```text
Cut and fix the words on <screen>.
Words that make no sense to me: <list, or "find them">

1. List every piece of text: titles, labels, helper lines, badges, buttons,
   empty states and errors. Say what each one tells the person.
2. Delete a line that repeats another line or a visible control.
3. For each setting, keep a label and one line of about six words that states
   the effect. Do not explain how the system works.
4. Use one name for each thing. Check the menu, page title and docs.
5. Move IDs and technical details to the "..." menu or the record's own page.
6. An error says what happened and what to do next, once.
7. Report old text, new text and the word count before and after.
```

## icons

```text
Fix the icons on <screen or product>.

1. List each group of controls and what it shows now: icon, label or both.
2. Apply the rule for its place. Toolbar, composer and row actions: icon only
   with a tooltip. Navigation and settings lists: icon and label. Primary
   button: label only.
3. Use one icon set, one size and one stroke width in each group. One picture
   has one meaning in the whole product.
4. Use the official logo file for each outside service. Never a letter in a
   box, and never a redrawn logo.
5. Give every icon-only control an accessible name. Check hover and keyboard
   focus.
6. Capture each group before and after.
```

## color

```text
Fix the color on <screen or product>. <"random colors" or "no character">

1. List every color on the screen and what it means. Read the values in the
   browser.
2. Remove a color with no meaning. Surfaces stay neutral. The accent marks
   selection, focus and the primary action where the project uses it so.
   Green, amber and red mean status only. Outside logos keep their colors.
3. If the screen has no character, fix type, spacing and the real logo first.
   Do not add gradients, glows or colored borders.
4. Change tokens, not single elements.
5. Check text contrast in light and dark, and show both.
```

## modern

```text
<screen> looks <generic, dated or like "AI slop">. Make it look made for this
product.
Example of what bothers me: <element or screenshot>

1. List the signs you see: too many words, too many components, a value
   that looks like plain text, a chevron, a browser default control, a menu far from its control,
   a card around everything, decoration with no meaning.
2. For each sign, name the replacement from the product's own components.
   Dropdowns show the value in a box with no chevron, open at the control, and mark the
   current choice.
3. Remove before you restyle. Do not add effects to look modern.
4. Show me two versions that differ in one way only, next to the current
   screen. Wait for my pick.
5. Build the pick in the shared component. Keep keyboard and screen reader
   support, and check it.
```

## regress

```text
<what is gone or came back> on <screen>. It was right on <date, link or
screenshot, or "I do not remember">.

1. Find the approved version: the decision log, merged pull requests, review
   captures and git history. Show it to me.
2. Confirm which commit my URL runs. Say if it is only an old build.
3. Find the commit that lost it and say why: a bad merge, a rewrite, a branch
   that never merged, or a stale base.
4. Restore the original code. Do not rebuild it from memory.
5. Check the same commit for other lost work and list it.
6. Add a line to the decision log and, where the project has them, a test or
   screenshot check. Show the approved capture next to the screen now.
```

## think

```text
What do you think about <screen, flow or idea>? Do not change code and do not
write a plan file.

Give me: what works, what does not and why, and one recommendation with the
trade-off. Use screenshots of the current state as evidence. If a picture
would help, make a throwaway mockup and give me the link.
```

## show

```text
Show me what <change> would look like before you change the product.

1. Build a throwaway preview on a local URL: a Storybook story that renders
   the real components. Use a static page only when no component can render
   alone, and tell me. Do not open a pull request and do not edit product
   code.
2. Use the product's own components, palette and type.
3. Give me two or three options side by side, each with one line on its
   trade-off and your pick.
4. Open it on my screen yourself, then give me its full path or URL. Open it
   again after each change. Do not ask me to open or refresh it. Wait for my
   choice before building.
5. Add each option to the decision log as pending, with where it lives.
   Commit its source so a later session can rebuild it.
```

## study

```text
Study <product or URL> for <what I like about it>. I want its principles,
not its look.

1. Open it in a browser and capture phone and desktop. Do not message its
   bots, sign up or act in it.
2. Name two or three principles, each with the measurement that makes it work.
3. Name what we keep from our product: palette, type, logo, names, components.
4. Show our current screen, the reference and a mockup of our screen with the
   principle applied, side by side, in our own look.
5. Add the study to who-to-study.md if it is worth keeping.
```

## sweep

```text
Make <pattern> consistent across <product>. Rule: <for example "icons only in
the composer footer" or "tables for lists of records">.

1. Search the code for every instance of the pattern and list them. If the rule
   is not clear, take it from design-terms.md and state it in one line.
2. Change every instance to follow the rule, using one shared component.
3. Write the rule in the project's AGENTS.md and add a check that fails when the
   old pattern comes back.
4. Capture each changed screen at phone and desktop width.
5. Report the list with done or skipped, and why for each skip.
```

## brand

```text
Create <logo, wordmark, monogram or mascot> for <brand>. It stands for:
<what the brand is and sells>. It must work: <where, for example "on a fight
poster, at 16 px in a browser tab, in one color">.

1. Start from a real typeface or the existing logo file. Do not draw letters
   from nothing.
2. Make three options. Test each at 16, 24 and 48 px and in one color.
3. Put them in one gallery page with the tests visible, and open it.
4. Do not apply any option to the product until I pick one.
5. Log each option in the decision log and commit its source files.
```

## motion

```text
Make <animation or page> feel <cinematic, smooth, 3D>. Reference:
<video, site or description>.

1. Before you build, write a storyboard: three to five shots, each with its
   subject, camera move and timing. Wait for my yes.
2. Build depth with real tools: a 3D scene, a rendered video or an image
   sequence. No SVG gradients that imitate 3D.
3. Animate transform and opacity only. Hold 60 frames per second. Honor
   reduced motion.
4. Record a short video of the result in my browser and show it next to the
   storyboard.
5. On a site, the text is readable before and without the motion. In product
   UI, use only short transitions that show where something came from or went.
6. Do not merge until I approve the recording.
7. Commit the scene or render script, not only its output. Log the variant
   in the decision log as pending until I decide.
```

## landing

```text
Improve the landing page for <product>. Goal: it looks worth adopting and
shows the product doing real work, without selling.

1. No pricing, waitlist, sign-up, "book a demo" or promises we cannot keep.
2. Show the real product first: a recording or screenshots of actual work.
3. Match the sibling products: <list>. Same palette, type and logo.
4. Show it in a preview at phone and desktop, light and dark, before you open
   a pull request.
```

## speed

```text
<screen> feels slow: <what I see, for example "the composer appears last" or
"the page jumps">.

1. Walk my path in the browser and time it: first paint, the first control I
   use, the response to my first input.
2. Measure input delay and layout shift before you blame infrastructure.
3. Load the primary control first. Keep loading states the same size as the
   final layout.
4. Report the numbers before and after.
```

## review

```text
Review <pull request or branch> as a visual reviewer. You did not build it.

1. Read the request it answers and list every item in it.
2. Run the change, open each changed screen at phone and desktop, light and
   dark, and capture it. Compare with the before state at the same size.
3. Check each item, the mishap list in style-brand, and the project's
   decision log. For web UI, apply the verification checklist in
   references/web-design.md. For an app screen, apply references/product-ui.md.
4. Report blockers first, each with a capture path. Say what you could not
   see.
```
