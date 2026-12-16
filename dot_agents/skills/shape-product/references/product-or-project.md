# Product or project

Decide what a piece of work is before you decide how to present it. The kind
sets the surfaces it needs, the voice it uses and the promises it may make.
Most confusion comes from dressing a project as a product: a "cloud" edition
nobody hosts, a founder pitch on a research site, a pricing page for a
library.

## The test

Answer in order. Stop at the first yes.

1. **Does someone other than us run it to do ongoing work, and would they
   notice if it went down?** It is a **product**.
2. **Does it exist to answer a question and publish what it found?** It is a
   **research project**.
3. **Does someone install it, import it, read it or learn from it?** It is a
   **project**.
4. **None of these.** It is an **experiment**. Keep it in a repository with
   a short README until one of the above becomes true.

Then ask one more: **is anyone hosting it?** If nobody hosts it, it has no
hosted edition, no "cloud" variant and no plan page. A self-hosted product
says "deploy your own".

## What each kind needs

| Kind | Surfaces it needs | Voice | It must not |
|---|---|---|---|
| **Product** | A landing page that shows it working, the platform (the running app or console), docs, and the integrations where people already work (for example Slack and GitHub apps) | Product voice: what it does for the person | Sell (pricing, waitlist, demo booking) before it is offered; promise what it cannot support |
| **Research project** | A site that states the question and shows findings, a gallery of published results, docs for the open parts, and the open tools | Project voice: "<name> studies ..." | Present synthetic data as a result; publish internals before they are ready; take a founder or company voice |
| **Project** | A README with a demo (recording or screenshot), an install line, a release, `llms.txt`, and docs under the shared docs home when it outgrows the README | Project voice: "<name> does ..." | Have its own marketing site, a hosted edition or sign-ups |
| **Experiment** | A short README that says what it tries | Plain | Claim users, results or stability |

A **platform** is not a separate kind. It is the running surface of a product
(the console), or a project that others build on (a library, a spec, a
harness). Name which one you mean.

## Surfaces of one product

When a product has several surfaces, give each one a single job. This is the
`surfaces` prompt in the [prompt library](prompts.md).

| Surface | Who comes | The job | Must never |
|---|---|---|---|
| Landing page | Someone deciding if it is worth trying | Show the real product doing real work, and who it is for | Sell, or describe internals |
| Platform (console) | Someone who uses it | Show the full detail of the work: sessions, traces, files, settings, decisions | Copy the chat tools people already use |
| Chat and code integrations | Someone in their own tools | Start work from a message and a reference, and report back there | Mirror data the agent can fetch itself |
| Docs | Someone setting it up or building on it | Teach the reasoning and the setup, with examples to try | Drift from the product's brand or behavior |

All of them share one brand: type, palette, logo, voice.

## Public and private

- A public site and a private system can live apart. Publish the system when
  it is ready, not before.
- What a page claims must be true for a visitor today. "Open source" needs a
  public repository with a license. Every link must open for someone signed
  out.
- When a repository turns public, give it a real README first (the
  `write-readme` skill), then flip it.

## Consolidating

Fold work together when it overlaps. Signals: two repositories with the same
job, a "cloud" variant of something nobody hosts, a layer whose code belongs
in a lower one.

- A hosted variant nobody runs becomes an example or a deploy guide in the
  main repository.
- A thin orchestration layer folds into the library under it, so one harness
  powers everything.
- Content that serves one audience moves to the project that serves it.
- Before you fold, list what is public and would change: domains,
  repositories, packages, links.

## The current map

Checked 2026-12-03 against the public repositories. Recheck before you rely
on it: decisions move.

| Work | Kind | Surfaces now | Notes |
|---|---|---|---|
| Humagen | Product | withhumagen.com, the console, docs, Slack and GitHub apps | A shared workspace for people and agents. Self-hostable. Its pages sell nothing |
| O4VE | Research project | o4ve.com, its observatory of published runs, docs.o4ve.com | Studies how a system behaves when the model or harness driving it changes (tool calls, context, rules). Working toward a policy that says what to expect from each product line under another model or harness: not a reward model. Shares Humagen's brand foundation. Its open parts include vitrum |
| Humagen SDK | Project (library and harness) | README, docs, releases, CLI, MCP server | The one harness under both products. Orchestration layers fold into it |
| anycontext, sr, anyshot, fsrc, oag, incipit, lazyspeak.nvim, streamsafe, dotfiles | Project (tools) | README, demo, install, releases | Each should say what it does in its name or first line |
| openlearn, languide | Project (learning content) | Their own sites under urmzd.com | The content is the surface. Languages live in languide |
| vitrum, gymnasia, linear-gp | Research project or project | README, results, thesis where there is one | vitrum is part of O4VE's open work |
| jamalong, inkmap | Experiment, moving to project | README | A project once someone else uses it |
| urmzd.com | The home for all of it | Site, blog, project list, shared docs home | Lists the latest projects. One brand for docs |
