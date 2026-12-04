{#-
  The layout every component's docs in packages/rust/conundrum/src/embedded/component_pages render, once per format:
  <id>-short.mdx (`Component?`) and <id>-full.mdx (`Component??`).

  Each component's own template (components/<slug>.md) extends this one and can
  override any block below: docs, reference, snippets, extra.

  `c` is a ComponentDocContext (conundrum_docgen/src/documentation/components/mod.rs):
    c.format ("full" or "short"), c.is_full, c.docs (the docs for that format, long-docs
    blocks already removed from short and unwrapped in full), c.primary_name, c.names_display, c.categories_display, c.description,
    c.placement, c.docs_full, c.docs_short, c.snippets (label, detail, preview),
    c.emphasis_variant_labels, and c.config, the full EmbeddableComponentConfig.
-#}
{%- block docs -%}
{%- if c.docs.is_empty() -%}
## {{ c.primary_name }}

{{ c.description }}
{%- else -%}
{{ c.docs.trim() }}
{%- endif -%}
{%- endblock %}
{% block reference -%}
{%- if c.is_full %}

### Reference

| | |
| --- | --- |
| Names | {{ c.names_display }} |
| Categories | {{ c.categories_display }} |
| Placement | {{ c.placement }} |
{%- endif -%}
{%- endblock %}
{% block snippets -%}
{%- if c.is_full && !c.snippets.is_empty() %}
### Snippets
{% for s in c.snippets %}
`{{ s.label }}`{% if !s.detail.is_empty() %}: {{ s.detail }}{% endif %}

```md
{{ s.preview }}
```
{% endfor -%}
{%- if !c.emphasis_variant_labels.is_empty() %}
Each emphasis also has its own snippet: {{ c.emphasis_variant_labels }}.
{% endif -%}
{%- endif -%}
{%- endblock %}
{% block extra %}{% endblock %}
