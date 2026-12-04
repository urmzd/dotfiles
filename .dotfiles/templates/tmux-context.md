## tmux workspace

When `TMUX` and `TMUX_PANE` are set, load the `tmux` skill before resolving
an implicit workspace or tmux target. Anchor work to the requesting pane and
its working directory. Honor explicit paths, worktrees, and pane targets.
Use the supplied workspace when tmux context is unavailable.
