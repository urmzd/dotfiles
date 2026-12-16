# Dotfiles architecture

    Checkout + catalog + machine choices
        → CLI renderer and plan
            → managed files and hooks
                → anycontext store and selected coding tools

## Ownership

| Boundary | Owner | Invariant |
|---|---|---|
| Available packages and skill packs | [Catalog](catalog.toml) | Machine selections determine which optional resources apply. |
| Machine choices | [Configuration](cli/src/config.rs) | Keep personal values outside shared templates. |
| Targets and changes | [Engine](cli/src/engine) | Preview and apply must agree on target paths and exclusions. |
| Repository metadata | [Ignore rules](.dotfiles/ignore) | Root project guidance must never replace home directory instructions. |
| Shared skills | [Skill sources](dot_agents/skills) | Edit the source. anycontext distributes selected resources to tools. |
| Project decisions | Each consuming repository | Keep project-specific guidance beside its code. |

## Verify a change

Run [the render checks](.github/scripts/check.sh) for personal and work configurations on macOS and Linux.
Check the rendered targets before applying a template change.
Use [the contributor instructions](AGENTS.md#testing) for CLI tests and shell compatibility checks.
