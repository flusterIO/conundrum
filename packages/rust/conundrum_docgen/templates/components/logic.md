{% extends "components/_layout.md" %}
{#- Override any block from components/_layout.md here (docs, reference, snippets, extra; reference and snippets are full-format only). For example:

{% block extra %}
### Every emphasis
{% for emphasis in conundrum_lang::lang::lib::ui::ui_types::emphasis::emphasis_model::Emphasis::iter() %}
- {{ emphasis }}
{%- endfor %}
{% endblock %}
-#}

{% block extra -%}
{%- if c.is_full %}
### Calculate with arrays

Arrays you saved from Python work here the way they do in NumPy, with nothing to import:

```md
<Logic>
let grid = array("heat-grid");
let warmer = grid - grid.mean();
</Logic>

<SurfacePlot z={warmer} />
```

`NDimensionalArray??` shows how to save one, pick parts of it and calculate with it.
{% endif -%}
{%- endblock %}
