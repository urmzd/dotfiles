
## Machine limits

Many agent sessions share one machine.

- **Renders:** start every video render with `render-gate`, for example `render-gate node render.mjs`. One render can hold 8 GB, so the gate runs one at a time. It waits for its turn: run it in the background. Put it in front of the whole script, not inside it.
- **Dev servers:** when a Claude Code session ends, its dev servers stop. Start one with `KEEP_DEV_SERVER=1` only when I ask you to keep it running.
