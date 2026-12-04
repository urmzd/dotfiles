# Shared website design approach

## Start with the person and their next action

Identify the main visitor intents before drawing the page. A business site may
need a clear route for new customers and a shorter route for existing customers.
Put those choices near the top using direct labels. For a gym, that could be
“New here? Book a free trial” and “Already a member? Schedule and account.”
Keep one visually primary action in view. Repeating the same filled button in
the header, hero, cards and sticky bar creates noise. On phones, use one
persistent action when useful and avoid duplicating it in adjacent sections.
Class or product cards can use quieter selection actions.

Keep the same action in the same flow. All entry points should use one reusable
form or booking component and preserve selected class, product or program.
Prefer a short form on the current page when it is sufficient. Introduce steps
only when the task needs them. Clearly distinguish requested, confirmed and
preview states.

## Review copy, alignment and action priority

Start with the current screen, its user and the next decision. Check this
sequence before editing styles or adding components.

1. **Copy.** For each heading, label, caption or notice, name what the reader
   learns, decides or does. Remove repeated headings, promises, decorative
   badges and instructions that restate a visible control. Keep labels,
   necessary constraints, evidence provenance and actionable failure messages.
   If an explanation is needed to locate an action, fix its label or placement
   first. Put longer guidance where a person will look for it.
2. **Reading order.** Identify the title, the information needed for the
   decision and the action. Make that order legible through position, size
   and spacing before adding color. In a console, keep secondary navigation
   quieter than the work. In docs, keep the article heading and search easy to
   find. On a product site, give authentic work enough space to inspect.
3. **Alignment.** Compare the starts of comparable headings, text blocks and
   controls. Pick one content edge per column and align repeated rows to common
   tracks. Group related items with consistent spacing. Inspect both the
   layout box and the visible glyph before correcting an icon. Fix mismatched
   groups in the shared grid or component. Record why an intentional exception
   helps the reader.
4. **Action priority.** Use the shared primary variant for the action that
   advances the current task. Use quieter variants for secondary actions.
   Give equal choices equal weight. Match the control to the behavior. Use
   links for navigation, buttons for actions, switches for on or off, and one
   selection control for mutually exclusive choices.

Keep the page's purpose in view. A public page helps a visitor understand and
evaluate the product. Docs help a reader complete or look up a task. A console
helps an operator decide and act on the current object. Preserve meaningful
differences in density and navigation across these surfaces.

## A page that works while walking and scrolling

Design the narrow viewport first. Use a natural downward reading order, short
paragraphs, meaningful headings and the practical facts needed to act. Avoid
horizontal carousels for essential information. A timetable can become an agenda
on phones. Keep supplementary content below the immediate decisions.

Keep essential navigation visible when it fits, including on phones. Use a
labeled menu when the links compete with the task or no longer fit. Group the
links and make the expanded state, keyboard access, Escape behavior and focus
clear. Give returning users a direct route to the work they came for.

Use descriptive links: “Class schedule,” “Member portal,” “Entrance directions,”
or “First class: what to wear and bring.” Avoid repeated “Learn more,” “Click
here,” ambiguous icon-only actions or unexplained external destinations. Keep
important information available as linked pages as well as homepage sections.

## Typography, surfaces and motion

Choose and document a real font family. Self-host it when licensing permits and
include its license, fallbacks and a sensible loading strategy. Keep a small type
scale and restrained weights. Body copy should be comfortably readable on a
phone; do not shrink essential information to make a layout fit. Manrope is a
useful starting point when no brand typeface exists, not a required brand font.

Define named color, spacing, type, radius and focus tokens once. Reuse semantic
roles such as primary action, focus, selected state and danger. Check component
mappings before copying a palette value into a page. A neutral primary button
can carry the action while a brand accent marks focus or selection. Follow the
project's existing roles. Map tokens into each surface's layout, including docs
themes, so a palette change reaches the whole family. Use readable surfaces
behind text and keep decorative effects quieter than the task.

Use a little motion to clarify arrival or a user's action. Keep content readable
without waiting for animation. Avoid staggered reveals on every section,
autoplaying distractions and repeated looping cues. Honor reduced-motion
preferences, including smooth scrolling and dialog transitions.

## Accessible by construction

Use semantic HTML, a meaningful heading order, landmarks, descriptive image text
and explicit form labels. Keep native controls where they solve the interaction.
In a React project, shadcn/ui can provide consistent components when useful;
verify the resulting labels, focus and keyboard behavior rather than assuming
the library guarantees accessibility.

Check text contrast against the actual surface, visible focus, comfortable touch
targets, keyboard navigation, dialog focus/return, validation errors and menu
closure. Test reflow and zoom, not only a desktop screenshot. Don't claim WCAG
conformance from a handful of checks. Fix demonstrated barriers and name what
remains unverified.

## A reusable implementation, not a framework migration

For a new content-driven site, Astro with static HTML is a preferred starting
point; add React islands and shadcn/ui where interaction merits them. Preserve
the existing stack for a focused redesign unless the user requests a migration
or there is a concrete architectural reason to propose one. Reuse navigation,
forms, page shells and design tokens instead of copying variants between pages.

Keep business facts in one maintained source. Generate prices, schedule, contact
details and eligibility consistently across visible HTML, metadata, schema and
agent-readable files. Never invent policies, capacity, directions or proof.
Record unresolved business details for the owner to confirm.

## Humans and agents use the same facts

Render important content and links in initial HTML. Give distinct pages their
own title, description and canonical. Use valid structured data that matches the
page. Provide concise llms.txt guidance and discoverable Markdown when useful,
generated from the same content rather than maintained as stale copies. Treat
these files as an additional interface, not a guarantee of search visibility.

Forms need explicit labels and unambiguous results. Tracking should measure
real accepted leads, confirmations and downstream outcomes, not label button
clicks as sales. Keep personal form details out of ordinary analytics events.

## Verification before calling it finished

Open the implemented screen in a browser. Capture before and after at the same
viewport, theme and state. Follow the project's required sizes. Include a narrow
viewport and check any loading, empty, error or permission state the change
affects. Use realistic data and a long label to test alignment and layout.

Inspect the screenshots for reading order, shared edges, contrast, overflow,
visible branding, and controls obscured by fixed bars. Check that fonts loaded.
Exercise the primary flow, affected routes, keyboard focus and reduced motion.

Review each changed flow against the applicable guidance from Interactions
through Design in [Vercel's Web Interface Guidelines](https://vercel.com/design/guidelines#interactions).
Check these behaviors directly when the change affects them.

- **Input.** Use the keyboard through the full flow. Check visible focus and
  measure hit areas of at least 24 × 24 CSS pixels, or 44 × 44 on mobile.
- **Navigation.** Reload shareable URLs. Use Back and Forward to check that
  filters, tabs and scroll positions restore where applicable.
- **Feedback.** Keep the action label while it loads. Check that a polite live
  region announces status messages such as toasts and inline validation. Check
  that failures give a recovery path.
- **Forms.** Check labels, paste and autofill. Submit invalid data and check
  that field errors appear next to their fields. Check that focus moves to the
  first invalid field.
- **Layout and performance.** Check zoom, safe areas and long content. Use
  throttling when profiling loading, layout shifts or input delay.

Run the project's normal checks. For each material finding, record the screen
and state, what the person loses, and the smallest correction. If a state could
not be observed, state the limit. Keep preview access explicit.
