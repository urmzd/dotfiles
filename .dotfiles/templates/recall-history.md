## Recall earlier work

Do not load a history skill or search sessions when the supplied material answers the question.
This includes “what happened here?” about a pasted log, error or diff.
Skip Git-only history, recall metrics, product recalls and new reminders.

Load the `recall-history` skill when an answer depends on prior conversations, decisions, preferences or attempts.
Treat “recall this”, “recal that”, “remember”, “do you remember?”, “do you recall?” and bare “what happened here?” as history requests.
Run `anycontext session search` first, even when the user never names a tool.
Resolve “here” from the current project. Check the original turn and later corrections.
Respect source limits. If the skill or CLI is unavailable, check the permitted history directly and report the gap.
