# Who to study

The companies and products behind our product decisions: the ones the user
pointed at, and the ones our research reviewed. For designers and visual
references, see the `style-brand` skill's who-to-study file. Links were
checked on 2026-12-03. Products change: open the page again before you rely on
a detail, and say which rows you did not verify.

## How to study a product

1. **Name what the user liked**, in their words. If they did not say, ask
   once or state your guess.
2. **Open it and use it** where you can, at desktop and phone width. Do not
   message its bots, sign up or act in it unless asked.
3. **Find its job**: who uses it, in what moment, and what they do next.
4. **Separate the principle from the product.** Take the principle. Leave
   the palette, the names, the layout and the core idea.
5. **Say what is different in fact**, not in claims, when the user asks why
   someone would choose ours.
6. **Add what you learn** to this file: a row in the right table, with the
   date.

| Group | Use it when |
|---|---|
| [Humagen's field](#humagens-field) | Positioning Humagen, or answering "why would someone choose it" |
| [O4VE's field](#o4ves-field) | Positioning O4VE, or showing a research result |
| [How developer products show the first step](#how-developer-products-show-the-first-step) | A landing page, README or quickstart |
| [Cinematic references](#cinematic-references) | A splash, hero or motion piece |
| [Agent workspace patterns](#agent-workspace-patterns) | A console screen or flow |
| [Reviews and integrations](#reviews-and-integrations) | Slack, GitHub or review output |
| [Component kits](#component-kits) | The base vocabulary for UI |
| [Models and hosting](#models-and-hosting) | Where models run, and the purpose test against large platforms |
| [Tested and set aside](#tested-and-set-aside) | Before you suggest something again |

## Humagen's field

From the Humagen competitive landscape of 2026-10-26. The positioning it
reached: **self-hosted, governed agent teams**. People and agents share
project rooms, agents delegate several levels deep, and each child agent gets
narrower access and a budget drawn from its caller. Owning the stack is not
an advantage until it makes work more reliable than the alternatives.
"Sourced" rows were researched with links. "Unverified" rows came from
general knowledge: check them before you quote them.

| Product | What it already does | Why someone would pick Humagen | Basis |
|---|---|---|---|
| [Dust](https://dust.tt) | Shared spaces with tasks, conversations, files and agent collaboration; people and agents control the same work | They need to self-host and customize it | Sourced |
| [Open WebUI](https://github.com/open-webui/open-webui) | Self-hosted, shared channels, tools, knowledge, sandboxed execution | They need delegation more than one level deep | Sourced |
| [Paperclip](https://github.com/paperclipai/paperclip) | Self-hosting, budgets, permissions, per-person credentials, coordination of existing agent runtimes | They prefer shared rooms and branching conversations over tasks and an org chart. A preference, not a proven advantage | Sourced |
| [LangGraph](https://www.langchain.com/langgraph) | A toolkit to build your own agent application | They want a finished workspace, not parts | Sourced |
| [Dify](https://dify.ai) | A builder for publishing AI workflows and knowledge-base apps | Ongoing project work matters more than publishing workflows | Sourced |
| [CrewAI](https://www.crewai.com) | Teams of agents defined in code | Governance, a UI and human decision points come included | Unverified |
| Claude Desktop and Cowork | One person with projects, connectors and desktop tasks | Several people and agents in one room, under rules that only tighten, on any model | Unverified |
| ChatGPT projects and agents | One person's assistant with projects, connectors and agent mode | The same, plus self-hosting and governance you control | Unverified |
| [Claude Code](https://claude.com/product/claude-code) and [Codex](https://openai.com/codex/) | A coding agent for one developer, with subagents, hooks and skills | Work beyond code, governed for a team. Humagen can sit above coding agents | Unverified |
| [Devin](https://devin.ai) and [Cursor](https://cursor.com) background agents | Autonomous engineering agents that work in Slack and open pull requests | One workspace for many kinds of agents | Unverified |
| [Slack AI](https://slack.com/ai) and [Agentforce](https://www.salesforce.com/agentforce/) | Vendor agents inside chat and CRM, with admin policies | Self-hosted, not tied to one vendor; each person's own credential | Unverified |
| [LibreChat](https://www.librechat.ai) | An open agent chat stack, assembled and hosted by teams ([ClickHouse's write-up](https://clickhouse.com/blog/librechat-open-source-agentic-data-stack)) | Being one more general chat app is not a reason | Sourced 2026-12-02 |
| [OpenHands](https://github.com/OpenHands/OpenHands) | An open coding agent with a UI and Slack use | Study its coding-agent UI and README demo | Sourced 2026-11-19 |

The user's test for this whole field (2026-12-02): "if there's so many
available, why don't people just use one?" A map to test against: [Agenta's
list of open-source agent platforms](https://agenta.ai/blog/best-open-source-ai-agent-platforms).

Gaps the landscape named before Humagen can claim a lead: prove governed
delegation is more reliable on the same task; run more than one replica;
test Slack and GitHub against the live services; make the UI answer "who is
working, what needs me, what happens next" at a glance.

## O4VE's field

From the O4VE landing page research of 2026-12-02 (12 companies, captured at
1440 and 390). The finding that matters: automated evals alone are not a
difference, because Surface already does them.

| Company | What it shows | What O4VE takes | Leave |
|---|---|---|---|
| [Surface](https://www.surfacearea.ai) | One system diagram that names the environment and its failure scenarios; tabs that tie actions to checks; articles on production traces, versioned evals and deployment gates | Name one workplace, one event and one failed rule above the fold | Its idea. "I don't really want to do the same thing as surfacearea and take their idea" |
| Mercor (agent worlds and research) | Research claims tied to sample tasks, data, code and papers; a candid note when its judge failed and grading changed | Make a rubric change inspectable; the closest comparison the user named | Its framing. Its pages block scripted capture (HTTP 403) |
| [Epochal](https://epochal.com) | An atmospheric sunrise and a short thesis, then a concrete tool; dated examples with clear test conditions | Clear replay conditions, with the example closer to the top | |
| [Braintrust](https://www.braintrust.dev/blog/patterns) | A loop from traces to patterns, evals and fixes; a finding shown with evidence beside a suggested fix | Show the defect before the terminology | Abstract hero art |
| [Meticulous](https://www.meticulous.ai) | Recorded inputs replayed against two versions ([architecture](https://app.meticulous.ai/docs/concepts/architecture-overview)) | Compare two replies under one task, seed and rubric | Logos and a broad claim before the detail |
| [Langfuse](https://langfuse.com) | Open-source tracing; a trace tree with each step's input, output and metadata | Let visitors open a public trace directly | A demo path that ends at sign-up |
| [Agenta](https://www.agenta.ai) | A chat correction beside a version history of agent instructions | Show a reviewable rule change | A diagram with no result in it |
| [Prime Intellect](https://www.primeintellect.ai) | Train, Deploy, Improve in the hero; a training panel with model, time and environment versions | Name the lifecycle once; reveal training detail only with a published run | A run with no stated lineage |
| [Tinker](https://thinkingmachines.ai/tinker/) (Thinking Machines) | A distinct geometric visual; which steps developers own and which the service runs; a measured result with its conditions | The evidence format for when O4VE has a measured training result | |

## How developer products show the first step

| Company | Pattern | Take |
|---|---|---|
| [Browserbase](https://www.browserbase.com) and [Stagehand](https://www.stagehand.dev) | One audience and one task; separate setup paths for people and for agents; the install command stays above the phone fold | Name the audience and keep the first command visible on a phone |
| [Modal](https://modal.com) | A distinct icon per workload; the same labels on the site and in the docs | Consistent labels across public pages and docs |
| [Resend](https://resend.com) | One recognizable task (send an email) carried from the hero into the SDK guide | Carry one example from the landing page through the docs |
| [Mastra](https://mastra.ai) | An early-stage open-source project presented as a portfolio | A clean, portfolio-worthy presentation without selling |

The O4VE plan that came out of this: use one inspectable example (a scripted
refund replay) on the landing page, the observatory and the docs, labelled as
a scripted reference, with one filled action ("Inspect the run").

## Cinematic references

The user's favourite direction for both sites (2026-12-03): cinematic, clean,
consistent as you scroll, "think VFX, Cinema 4D, After Effects". These show
how a full-bleed background works.

| Reference | How the background works | Take |
|---|---|---|
| [SpaceX](https://www.spacex.com) | A viewport-sized video with `object-fit: cover`; gradients darken the top, bottom and left | Real footage, darkened only where text sits |
| [Epochal](https://epochal.com) | A fixed canvas renders a light field behind live copy | Light and color as the subject, copy kept live |
| [Interstellar (Legendary)](https://www.legendary.com/film/interstellar/) | A wide still on desktop and a separate portrait poster on phones; a trailer control over the art | Art directed per width, not one image cropped |
| Cinema 4D and After Effects | The visual language the user named: real geometry, light, a flare or linear wipe | Real depth, rendered, never flat shapes faking 3D |

## Agent workspace patterns

| Product | Take | Leave | Noted |
|---|---|---|---|
| [Devin](https://devin.ai) | Clean composer menus; a computer per session; how a review reads; work that streams back into Slack | Its menus, names and look. "We don't want to copy it exactly" | 2026-11-03 to 11-21 |
| GitHub Copilot app | Settings with search and switches; a mode menu with a name and one line each; a health check list | Its theme. Copying its colors was called "all terrible" | 2026-11-21 |
| Codex, Claude and Cursor apps | IDE-like icons and practices; a mascot and type that stay clean and readable | Their branding | 2026-11-03, 11-19 |
| ChatGPT and Claude sidebars and projects | How recents, pinned items and projects sit in one sidebar | | 2026-10 |
| Claude artifacts and drafts | A full artifact and draft view beside the conversation | | 2026-10-26 |
| Harvey II, Linear, Figma, Raycast, Dust | Principles for structure, restraint and fast actions | See style-brand's who-to-study for the designers | 2026-10-26 |

## Reviews and integrations

| Product | Take | Leave | Noted |
|---|---|---|---|
| [CodeRabbit](https://www.coderabbit.ai) | A structured review with levels and evidence | Labels and command words to steer it. "No labels, users can configure it in the system" | 2026-11-05 |
| [Slack Block Kit](https://docs.slack.dev/block-kit) | Native alerts and approval cards. Check which blocks a message allows before you design one | | 2026-11-07 |
| [Slack coding agent sample](https://github.com/slack-samples/bolt-js-coding-agent) and [agent slash commands](https://docs.slack.dev/ai/slack-code/agent-slash-commands) | How a coding agent lives in Slack, including Stop | | 2026-10-14, 11-19 |
| [GitHub App from a manifest](https://docs.github.com/en/apps/sharing-github-apps/registering-a-github-app-from-a-manifest) | Install in one click instead of a manual setup | | 2026-10-14 |

## Component kits

| Product | Take | Leave | Noted |
|---|---|---|---|
| [shadcn/ui](https://ui.shadcn.com) | The base component vocabulary; live examples beside editable source for docs | | 2026-11-19 to 11-22 |
| [libraries.dev](https://libraries.dev) | Small components the user liked: "add them in; I like them" | | 2026-11-11 |
| [AI Elements](https://elements.ai-sdk.dev) and [Aceternity UI](https://ui.aceternity.com) | Ideas for agent UI parts | Stacking effects: "the styling sucks; there's too much going on" | 2026-10-27, 12-03 |
| [t3.codes](https://t3.codes) | A sign of what a professional, consistent brand feels like | Treating it as the target. The user meant consistent branding across all the products | 2026-11-20 |

## Models and hosting

| Product | Role | Noted |
|---|---|---|
| [Fireworks](https://fireworks.ai) | Where open models run for saige and Humagen; the list of open models to support | 2026-11-20 |
| Anthropic and OpenAI APIs | The reference shape for our own API: keep it close to a messages API | 2026-11-07 |
| Large platforms (for example Vercel) | A purpose test, not a rival to copy: say what we do that they will not | 2026-11-07 |

## Tested and set aside

| Product | Why |
|---|---|
| [Hatchet](https://hatchet.run) as a landing-page model | "I don't like hatchet." The goal was one brand across Humagen and O4VE |
| Langfuse as our tracing layer | Dropped for a simpler concept: wrap what exists, native to CI. Still useful as a landing-page reference above |
| A separate chat SDK for the Slack app | "Do we really need it?" The working Slack app stayed |
