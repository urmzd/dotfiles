# UI prompt library

Ready prompts for UI, design and brand work. Each one carries the [UI work
practices](ui-work-practices.md) so the agent works in the right shape.

## How to use them

- **By name:** `/style-brand <name> <details>` in Claude Code, `$style-brand
  <name> <details>` in Codex. The agent loads the prompt below and fills it
  with your details.
- **By hand:** copy a prompt, replace the `<angle brackets>`, and attach
  screenshots.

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
Clean up <screen or URL>. Clean means fewer elements, one accent color, one
grid, and nothing without a job.

1. List every element on the screen with what a person does or learns from it.
2. Remove the ones with no answer. Merge duplicates. Do not add any element,
   page, label or button.
3. Keep the palette, type and logo.
4. Show before and after at phone and desktop width, in light and dark, with
   the element count for each.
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

1. Search the code for every instance of the pattern and list them.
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
5. Do not merge until I approve the recording.
6. Commit the scene or render script, not only its output. Log the variant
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
