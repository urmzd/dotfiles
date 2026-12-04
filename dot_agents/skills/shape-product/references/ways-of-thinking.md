# Ways of thinking

The product principles we work by. They come from the user's own decisions
across about 350 product asks and corrections, from October to December 2026.
Use each one as a check. When a proposal breaks one, say so and say why the
exception is worth it.

| # | Principle | Ask yourself |
|---|---|---|
| 1 | [Meet people where they are](#1-meet-people-where-they-are) | Does this start where the person already works? |
| 2 | [One entry point, the system routes](#2-one-entry-point-the-system-routes) | Does the person have to know the internals to get help? |
| 3 | [Agents are what people choose](#3-agents-are-what-people-choose) | Are we asking people to pick models or plumbing? |
| 4 | [You own the mechanism](#4-you-own-the-mechanism) | Could they run, fork and keep it without us? |
| 5 | [Look worth adopting, sell nothing](#5-look-worth-adopting-sell-nothing) | Does any line ask for money, a sign-up or trust we have not earned? |
| 6 | [Trust before reach](#6-trust-before-reach) | Who can see and run this, and is that the least it can be? |
| 7 | [Every feature earns its place](#7-every-feature-earns-its-place) | What job does it do, and what does it replace? |
| 8 | [Build on what is open](#8-build-on-what-is-open) | Does this already exist, open, and why are we different? |
| 9 | [Learn from references, never take their idea](#9-learn-from-references-never-take-their-idea) | Is this a lesson we extracted, or their product? |
| 10 | [One brand, many surfaces](#10-one-brand-many-surfaces) | Would a person know these pages belong together? |
| 11 | [Simple interfaces](#11-simple-interfaces) | Is any field, call or option repeating what the system knows? |
| 12 | [Prove it on the real thing](#12-prove-it-on-the-real-thing) | Did we look at it working, or only reason about it? |

---

## 1. Meet people where they are

Work starts where people already talk: a Slack thread, a GitHub pull request,
an issue. The web console is where they see the full detail: every session,
its trace, its files, its settings. It is not a thin admin page, and it is not
a copy of Slack.

- A message plus a reference starts the work. The reference is where the
  message came from (a thread, a pull request, an issue).
- The agent pulls the context it needs from that reference. Do not mirror or
  copy another tool's data into ours.
- Delivery is the person's choice: Slack, GitHub or nowhere. Everything is
  still stored and visible on the web.
- Private stays private: an answer to a private channel never lands in a
  public one.
- Replies on GitHub read like a person wrote them, with a structured,
  evidence-backed shape underneath.

In the user's words: "we dont mimic or reproduce; the agent pulls context
from where it needs to get the user the answer" (2026-11-07).

**Not this:** rebuilding Slack inside the product; GitHub labels as a control
panel; removing the web chat because "the web is basically an admin portal"
was said in passing.

## 2. One entry point, the system routes

People talk to one entry point. Without a mention, the system decides which
agents answer. A mention narrows it when the person wants a specific agent.

- On the web, no mention is needed. In Slack and GitHub, a mention anywhere in
  the message counts, and the whole message is sent.
- Show the routing. When a lead agent calls others, show who was called, why,
  and what each one did, like several people in one chat.

**Not this:** a picker for every message; hidden routing with no reasoning on
screen.

## 3. Agents are what people choose

People select agents, not models. An agent is one definition: its
instructions, tools, connectors, knowledge, sandbox and model. The model is
set on the agent, not as a global policy, and the agent's name does not carry
the model's name.

- People create their own agents. Built-in helpers exist to help them manage
  their system, not to replace it.
- Tools and MCP servers belong to the agent natively. Do not add a separate
  "plugins agent".
- A subagent is a reference to another agent.
- Every session is its own container, with a browser and a way to ask for a
  secret when one is missing.

**Not this:** global model policies; "built in" badges and fake built-in
models; a separate new-agent flow when a conversation can set one up.

## 4. You own the mechanism

The promise is a loop the team owns: gather your environment, model it, run it
against your system, learn what breaks, and turn the findings into rules and
smaller models. "It's all yours in the end, you own the mechanism that makes
your systems work the way you want" (2026-10-30).

- Self-hosting is a feature, not a fallback. Say it plainly.
- Make it forkable and configurable: an organization can adapt the mechanism
  without asking us.
- Prefer an open spec (a file that describes a harness) to a closed service.
- Non-deterministic findings become rules, and people validate them.

**Not this:** a hosted "cloud" edition nobody runs; lock-in disguised as
convenience.

## 5. Look worth adopting, sell nothing

The public pages make the work look worth adopting and portfolio-worthy,
without asking for anything. "How do we make it look cool and sellable, but
without selling" (2026-12-02).

- Show the real product doing real work: a recording, a live screenshot, a
  published result.
- No pricing, waitlist, sign-up, "book a demo", early access or founder
  pitch.
- Promise only what we can support today. "They can reach out, but let's not
  add details we can't support" (2026-10-30).
- Never present synthetic data as a result. Label examples as examples on
  every view.
- Clean over animated, unless the motion is the point and is done properly.

**Not this:** rating a site on how well it sells; conversion buttons;
testimonials, logos or metrics we do not have.

## 6. Trust before reach

Security and privacy come before growth.

- Deny by default. In production, only authorized people create and run
  sessions.
- Use the permission checks the systems already have. Do not invent our own
  permission model on top.
- Keep a public site and a private system apart. Publish the system only when
  it is ready.
- Public claims match reality. "Open source" needs a public repository and a
  license. A link must open for a visitor.

**Not this:** publishing internals, generation methods, grader design or
training details before they are ready.

## 7. Every feature earns its place

Before adding a page, panel, control or concept, name the job it does and
what it replaces. Then prefer merging to adding.

- Consolidate overlapping surfaces: one place for alerts and notifications,
  with alerts kept beside the session they belong to, in time order.
- Compact what is useful. Hide or fold the rest. Remove litter: notices that
  repeat what the page shows, icons with no job.
- Fewer tabs, fewer drawers, one control per job.
- Archive or fold a component that no longer earns its own repository.

**Not this:** a new surface for every idea; a feature kept because it was
cheap to build.

## 8. Build on what is open

Before building or paying, check what is already open. "It's crazy to pay
$50/month for this" (2026-11-13).

- If many open tools already do the job, answer the user's question: "if
  there's so many available, why don't people just use one?" Find the real
  gap, or do not build.
- Be software on top: an interface over open models, harnesses and providers,
  so people can bring their own.
- Learn from the large platforms. See what they already make easy before
  building it, and put our effort where it teaches or adds something.

**Not this:** adopting a paid service when an open one fits; a feature whose
only reason is that another product has it.

## 9. Learn from references, never take their idea

A product the user admires is studied for its principles: how a control
works, how a page is ordered, how a review reads. Its palette, names, layout
and core idea stay theirs. "We don't want to copy it exactly, but the UI in
general is clean and there's principles we should follow" (2026-11-21).

- Compare with exactly the product the user named.
- Do not take another product's concept as ours. If an idea overlaps another
  company's, find what is ours or drop it.
- Treat every product we study as a case to learn from, never a rival:
  analysis, extraction of principles, references we can cite.
- See [who to study](who-to-study.md).

## 10. One brand, many surfaces

A product has several surfaces: the landing page, the platform (the running
console), the docs, the chat integrations. They should feel like one
experience. Related products can share one brand foundation.

- Same type, palette, logo and voice across the landing page, the console
  and the docs.
- Names say what the thing does. A rename beats a clever name nobody
  understands.
- One personal home lists the projects, and project docs can live under one
  docs domain, each published from its own repository.

**Not this:** a site agent that invents its own logo; docs in a different
style from the product.

## 11. Simple interfaces

Interfaces stay small and composable, like a good book on a language: easy
to read, easy to combine.

- An API takes a message and a reference. Feedback attaches to a message.
- Do not ask for what the system already knows. The author comes from the
  auth token.
- Lifecycle events are system messages, not a parallel vocabulary.
- When unsure of a shape, take a well-known API as the reference (for
  example a chat completions or messages API) and stay close to it.

**Not this:** new shortcut calls (an `Ask` endpoint) that replace an existing
message format; fields added "for later".

## 12. Prove it on the real thing

A product decision is checked against the product, running.

- Open it, use it, and look at what a person sees. Tests do not prove a
  screen.
- Explain the reasoning and go deep when asked to think: catalog every step,
  not one topic.
- Docs teach reasoning, not only commands: first principles with parts to
  test your understanding.
- Use our own tools on our own work (release, capture, search) before we ask
  others to.
