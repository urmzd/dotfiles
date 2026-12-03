# Product prompt library

Ready prompts for product work. Each one follows the [ways of
thinking](ways-of-thinking.md) and the order of work in the skill.

## How to use them

- **By name:** `/shape-product <name> <details>` in Claude Code,
  `$shape-product <name> <details>` in Codex.
- **By hand:** copy a prompt and replace the `<angle brackets>`.

| Name | Use when | Kind |
|---|---|---|
| [`think`](#think) | You want an opinion on a product direction | Answer |
| [`split`](#split) | You need to know if something is a product, a project or a platform | Answer |
| [`surfaces`](#surfaces) | A product has several interfaces and you want each one's purpose | Answer |
| [`position`](#position) | You need the one line: who it is for and why it matters | Answer, then Act |
| [`name`](#name) | You need a name, or to check one | Answer |
| [`compare`](#compare) | You want to know why someone would choose it over alternatives | Answer |
| [`earn`](#earn) | You doubt a feature, page or control belongs | Answer |
| [`story`](#story) | A landing page or README needs its narrative, without selling | Show |
| [`consolidate`](#consolidate) | Products or projects overlap and may fold together | Answer |

---

## think

```text
What do you think about <direction, idea or change> for <product>? Do not
write code, plans or pull requests.

Give me: who it serves and in what moment, what it changes for them, what it
costs to build and keep, how it fits the principles in shape-product, and one
recommendation with its trade-off. Say what you would cut.
```

## split

```text
Classify <repo, idea or list of repos> as product, project or platform with
the shape-product test.

For each one: the verdict and why in one line, the person it serves, the
surfaces it needs now (site, docs, console, README, demo, package), and the
surfaces it should drop (for example a "cloud" version nobody hosts). Put the
result in a table. Flag anything whose public claims do not match its state,
for example "open source" on a private repository.
```

## surfaces

```text
<product> has these interfaces: <list, for example site, console, Slack app,
GitHub app, docs, CLI>. Define the purpose of each one so we can focus.

For each surface: who comes to it, in what moment, the one job it does, what
it must never do, and the one action that matters most on it. Then list
overlaps, and say which surface owns each shared job.
```

## position

```text
Write the positioning for <product>: one line on who it is for and what it
does for them, then three to five tagline options.

Rules: concrete nouns and verbs, no hype words, no promises we cannot keep,
nothing that sells (no pricing, waitlist, early access or demo booking). Use
project voice for an open-source project ("<name> does ...") and product
voice for a product. Mark your pick and say why.
```

## name

```text
Find a name for <thing>. It should say or suggest: <meaning>. Avoid: <names
or ideas to avoid>.

1. Do the search before you recommend anything, including keeping the
   current name.
2. Give 10 to 20 candidates with meaning, pronunciation, and whether the .com
   and the GitHub name are free (check each one).
3. Flag collisions with existing products in the same space.
4. Pick three, then one. Copy any name I give you exactly as I typed it.
```

## compare

```text
Why would someone choose <product> over <the alternatives I name>? Compare
with exactly those, not with our other projects.

Open each alternative's site and repository. Give a table: what each one is
for, who uses it, how it is run (hosted, self-hosted, library), and where
<product> is different in fact, not in claims. End with the one honest reason
to choose <product> today, or say that there is none yet and what would make
one.
```

## earn

```text
Does <feature, page, control or section> earn its place in <product>?

Name the job it serves and the person who needs it. Name what it costs: code,
screen space, words, support. Name what it replaces. Then answer keep, merge
or remove, and if merge, merge into what.
```

## story

```text
Write the story of <product>'s landing page (or README) as a sequence of
sections. It must look worth adopting without selling anything.

For each section: what the visitor sees (a real recording, screenshot or
figure of the product doing work), the one line it says, and why it comes in
that place. Open with who it is for and the real product, not a slogan. No
pricing, waitlist, sign-up, demo booking, early access or founder pitch. Then
hand the build to style-brand (the `landing` and `motion` prompts).
```

## consolidate

```text
These overlap: <products or projects>. Should any of them fold together?

For each pair: what they share, what only one does, and who would notice if
one went away. Recommend one layout (for example one product with the other
as its example or its open toolkit), the surfaces that remain, and what moves
where. Note anything public that would change (domains, repositories,
packages).
```
