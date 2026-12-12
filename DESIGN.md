# Dotfiles interaction rules

The main interface is the command line. Help a developer answer three questions before changing a machine.

| Question | Interaction | Check |
|---|---|---|
| What will change? | Show the target and the proposed operation in the plan. Keep previews read-only for managed targets. | Compare a fresh machine with a configured machine. |
| What needs my decision? | Separate conflicts and removals from ordinary updates. Keep the safe choice available. | Exercise a hand-edited file and a declined change. |
| How do I recover? | Name the failed operation and give one actionable next step. | Retry a failed install and check the next plan. |

## Output

Use the [shared hook helpers](.dotfiles/templates/ui.sh) for consistent sections, warnings and hints.
Keep unchanged runs quiet. State outcomes in words so color is optional.
Preserve machine-readable output for callers. Keep progress messages out of JSON.

## Agent workflows

Use the same command names and outcomes in the CLI, skills and setup guide.
Give agents the same preview and recovery path as people.
For a new prompt, check keyboard navigation, cancellation and noninteractive use.
For output changes, compare real terminal captures before and after the change.
