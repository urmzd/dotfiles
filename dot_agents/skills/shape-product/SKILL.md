---
name: shape-product
description: >
  Decide what a piece of work is and how to present it: a product people adopt,
  a project people read and reuse, or a platform others build on. Holds the
  product principles we work by, the products and people we study, the product
  or project split with the surfaces each one needs, and a prompt library
  (think, split, surfaces, describe, name, case, extract, earn, story,
  consolidate). Other products are case references to learn from, never
  rivals. Use when naming or describing something, writing a tagline or the
  story of a landing page, deciding whether a repo needs a site, docs, a
  console or only a README, learning from another product as a case or
  extracting lessons across cases, deciding whether a feature belongs, or
  when the user asks what you think about a product direction. Pair with
  style-brand for how it looks.
metadata:
  title: Product Shaping
  category: product
  order: 0
---

# Product Shaping

## Which reference to read

| The work | Read |
|---|---|
| Any product ask, before anything else | [Ways of thinking](references/ways-of-thinking.md) |
| Is it a product, a project or a platform, and what surfaces does it need | [Product or project](references/product-or-project.md) |
| The user named a company, or you need a case reference | [Who to study](references/who-to-study.md) |
| The user named a prompt (`/shape-product split ...`) | [Prompt library](references/prompts.md) |
| How it looks | The `style-brand` skill |

## Prompts by name

When the first word of the arguments is a prompt name from the [prompt
library](references/prompts.md), load that prompt, fill it with the rest of
the arguments, and follow it. With no name, work through the order below.

## Order of work

1. **Echo the ask.** List every item in the user's words. Mark each one act,
   show or answer. Most product asks are **answer**: give a view and one
   recommendation. Do not write code, plans or pull requests unless asked.
2. **Classify the work** as a product, a project or a platform, with the
   [product or project](references/product-or-project.md) test. Say which
   surfaces it needs and which it should not have.
3. **Name the person and their job.** Who uses it, in what moment, and what
   they do next. If you cannot name them, say so. That is the finding.
4. **Check it against the principles** in [ways of
   thinking](references/ways-of-thinking.md) and against the project's own
   decision log. A rejected idea does not come back.
5. **Look at the real things.** Open the product, the repo and any reference
   the user named. Study the case the user named, not a nearby one, and not
   from memory. Read it for what it teaches: analysis, a reusable principle,
   a reference to cite.
6. **Recommend one direction.** State the trade-off and what you would cut. If
   a runner-up matters, give it one line.
7. **Hand off.** When the answer changes a screen or a page, use `style-brand`
   for the build. When it changes copy, keep the project voice the
   classification gives.

## Mishaps to check for

These are corrections the user gave on product work.

- **Selling.** Pricing, waitlists, early access, "book a demo", founder
  pitches, or promises the product cannot keep. The work should look worth
  adopting without asking for anything.
- **A remark taken as a decision.** "The web is basically an admin portal"
  did not mean remove the web chat. Ask one question before you remove a
  surface.
- **Competitive framing.** Ranking other products against ours, "why pick
  us instead", "claim the lead", "win". Other products are cases to learn
  from. Write what they teach and what we reuse or leave.
- **Answering a nearby question.** Asked about one product, the agent studied
  another. Asked for a name search, it recommended
  keeping the old name before searching.
- **Inventing a mechanism.** New APIs, shortcuts or fields (an `Ask` call, an
  `author` field the auth token already carries) when the user asked to think
  the interface through.
- **Rating the wrong goal.** Scoring a site on how well it sells when the goal
  is to look cool and worth adopting.
- **Copying another product's idea.** A reference is studied for its
  principles. Do not take another product's concept as your own.
