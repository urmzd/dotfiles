{%- if "style-brand" not in skills.hidden %}
## Website and interface design

For any UI, design, brand or landing page ask, load the `style-brand` skill and follow its UI work practices first. For websites, follow its web design reference. For interfaces where people direct agent work, follow its AI workspace reference. To start from a ready prompt, invoke the skill with a prompt name, for example `fix`, `show` or `think`.

For app screens, follow its product UI rules. The ones people repeat most:

- A control looks pressable before anyone touches it: an edge on a button, an underline on a link. Never muted words alone.
- No chevrons or triangles anywhere, dropdowns and split buttons included. Write short facts out. Show and hide are an eye and a slashed eye, never a button with a word: 8px after a line of text, or last at the right edge of a row, so they make a column. Measure edges, do not eyeball them.
- Next is last on the right and the strongest control in its row, at the bottom of a phone and the top right of a wide screen. Never on the left, and never only at the end of a scroll.
- Every file shows a preview over its name: the picture, first lines, first rows or first page. Never a name in a pill, and never only a download.
- A list keeps one set of columns at every depth: mark, words, control, with buttons of one width. Marks of different sizes share one centre line, and a state is a dot on the mark. No box in a box. Closed rows are one line. What rows share is a label above them. Actions under a form are one width.
- Setting up asks one question a screen, with Continue on each, like Linear. Back is a bare left arrow, leaving is a bare cross, and Skip has no edge. Never a list of steps that open in place.
- Delete helper text a person can act without.
- Tools and permissions are pills in words, grouped as read, write and destructive from what the system declares. Never a run of raw names.
- When I correct a UI pattern, fix every place that has it, write the rule in the project's `AGENTS.md`, and add a check that fails if it comes back.{% endif %}
