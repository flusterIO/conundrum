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
### Plot an array

Draw a grid you computed in Python. Save it with `fluster.save_array(grid, "heat-grid")`, and use its name:

```md
<SurfacePlot z={array("heat-grid")} xMin={-3} xMax={3} yMin={-3} yMax={3} />
```

Rows run along y and columns along x, as in Matplotlib.

`NDimensionalArray??` shows how to save one, pick parts of it and calculate with it.
{% endif -%}
{%- endblock %}
