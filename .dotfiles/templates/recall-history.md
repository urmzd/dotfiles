## Recall earlier work

Load the `recall-history` skill when an answer depends on prior conversations, decisions, preferences or attempts.
Treat “recall this”, “recal that”, “remember”, “do you remember?”, “do you recall?” and “what happened here?” as history requests.
Run `anycontext session search` first, even when the user never names a tool.
Resolve “here” from the current project. Check the original turn and later corrections.
Respect source limits. Skip self-contained questions, Git-only history, recall metrics, product recalls and new reminders.
If the skill or CLI is unavailable, check the permitted history directly and report the gap.
