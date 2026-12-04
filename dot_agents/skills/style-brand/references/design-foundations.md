# Design foundations

Sources checked 2026-12-02. Use the [web design standard](web-design.md)
for the review itself. Use this reference to explain a design decision,
teach the method, or check the basis for a rule.

## Learn the basics in studio order

- **Perception and composition.** Work with form, contrast, proportion,
  balance, color and negative space. The Bauhaus preliminary course explored
  color, form and material. RISD starts with foundation studios and teaches
  form, image, color and type in the graphic design program. Study several
  arrangements of the same material to see what each makes easier to notice.
  [Bauhaus-Archiv](https://www.bauhaus.de/en/discover/article/preliminary-course-workshops-and-bauhaus-diploma/) · [RISD undergraduate study](https://www.risd.edu/academics/undergraduate-study) · [RISD graphic design program](https://www.risd.edu/academics/graphic-design/bachelors-program)
- **Typography and grids.** Use type size, weight and spacing to express
  information priority. Divide the space into tracks that related elements can
  share. The Swiss Grid exhibition traces one influential approach and shows
  how designers vary the grid. Use it to learn relationships between elements
  without adopting the period's visual style. [Poster House](https://access.posterhouse.org/exhibition/swiss-grid-2/)
- **Context, iteration and critique.** Carnegie Mellon's design program begins
  with studio investigation and visualizing ideas. Later study connects form
  with context, prototyping and systems. Explain what the composition helps a
  person do, compare alternatives, and use critique to revise the work.
  [Carnegie Mellon design curriculum](https://www.design.cmu.edu/sites/default/files/2026-04/BDES%20Curriculum%20Requirements.pdf)

## How the work expanded

These traditions overlap. Use the dates to place sources in context.

| Development | What to carry into a product review |
| --- | --- |
| Studio craft and editorial composition | Use hierarchy, shared tracks and deliberate space to help readers scan. [Poster House](https://access.posterhouse.org/exhibition/swiss-grid-2/) |
| Interaction and service design | Review the task across states. Check feedback, the user's language, consistency and recovery. Use discovery and iteration when the problem or the user's needs are unclear. [Jakob Nielsen's heuristics](https://www.nngroup.com/articles/ten-usability-heuristics/) · [Design Council's Double Diamond history](https://www.designcouncil.org.uk/resources/the-double-diamond/history-of-the-double-diamond/) |
| Responsive web | Let content and navigation reflow while preserving reading order and access to actions. Check narrow widths and zoom. [Ethan Marcotte's 2010 article](https://alistapart.com/article/responsive-web-design/) · [WCAG reflow](https://www.w3.org/TR/WCAG22/#reflow) |
| Design systems | Name roles for reusable decisions and map them through components and themes. The Design Tokens Community Group published a stable exchange format in 2025. A project can apply the principle with its existing CSS variables. [Design Tokens Community Group](https://www.w3.org/community/design-tokens/) · [GitHub Primer color roles](https://primer.style/product/getting-started/foundations/color-usage/) |
| Human-AI interaction | Explain relevant capabilities, make uncertain outcomes and state legible, and let people correct or dismiss output. Agent work also needs a place to inspect results and make decisions. [Amershi et al., CHI 2019](https://hci.stanford.edu/courses/cs194h/2022/sp/readings/restricted/Saleema_AI_UX_Guidelines.pdf) · [Karri Saarinen on AI workbenches](https://linear.app/now/design-for-the-ai-age) |

## Design leaders to learn from

These are claims about the work and roles documented in the sources. Treat the
review questions as applications of their ideas.

| Design leader and source | Apply it in a review |
| --- | --- |
| **Katie Dill**, Stripe's Head of Design at Stripe Sessions 2024. She and the panel connect craft to how the product behaves and to user trust. [Stripe talk and transcript](https://stripe.com/sessions/2024/craft-and-beauty-the-business-value-of-form-in-function) | Does the interface feel finished when data is slow, a label wraps, the user uses a keyboard, or the task fails? |
| **Karri Saarinen**, Linear cofounder and designer. His essays discuss product-wide redesign and the workbench for AI. Linear's 2026 refresh documents easier-to-scan controls and a quieter supporting interface. [Design reset](https://linear.app/now/a-design-reset) · [AI workbench](https://linear.app/now/design-for-the-ai-age) · [Linear's refresh](https://linear.app/now/behind-the-latest-design-refresh) | Does the active work draw attention before navigation and chrome? Do comparable actions stay in predictable places across views? |
| **Diana Mounter**, GitHub design systems lead at the time of this interview. She discusses growing Primer. Primer documents semantic color roles and accessibility practices. [First-person interview](https://designbetterpodcast.com/p/diana-mounter) · [Primer color guidance](https://primer.style/product/getting-started/foundations/color-usage/) · [Primer accessibility](https://primer.style/accessibility/foundations/accessibility-at-github/) | Can the same component express the same role across themes? Which local overrides could the project replace with its existing variants? |

## Validate the decision

1. **Separate the evidence.** Treat accessibility success criteria as testable
   requirements when applicable. Treat usability heuristics as prompts for
   inspection. Treat designer case studies as examples under their own
   constraints. Use research and observed workflow evidence for claims about
   what users need.
2. **Test a small change.** Compare the same task and state before and after.
   For hierarchy, point to what draws attention first. For alignment, compare
   the actual edges and spacing of equivalent groups. For copy, check that
   cutting a sentence leaves the action and any decision-critical information
   clear. For color, check the rendered text and controls against their
   surfaces. [GOV.UK UI writing](https://www.gov.uk/service-manual/design/writing-for-user-interfaces)
3. **Check the workflow and describe the result.** Exercise navigation,
   keyboard focus and a relevant alternate state. Check the applicable
   WCAG criteria, including text contrast, reflow, visible focus and target
   size. Distinguish measured checks from visual judgment or a claim about
   users. A 44px target can be a project choice. The WCAG 2.2 AA minimum
   target criterion generally uses 24 CSS pixels with defined exceptions.
   [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
