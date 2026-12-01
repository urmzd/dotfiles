{##- Appends each pack's AGENTS.md, in pack order, to a global agent        ##}
{##- instruction file. Read at render time, so a freshly pulled pack shows   ##}
{##- up on the next `dotfiles apply`.                                       ##}
{%- for pack in packs %}
{%- set agents = join_path(pack.dir, "AGENTS.md") %}
{%- if stat(agents) %}

<!-- Pack: {{ pack.spec }} ({{ agents }}) -->
{{ include(agents) }}
{%- endif %}
{%- endfor %}