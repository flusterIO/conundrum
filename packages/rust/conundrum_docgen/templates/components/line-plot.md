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

Plot what you computed in Python. Save it with `fluster.save_array(run, "run")`, and pick the columns to draw:

```md
<LinePlot x={array("run").column(0)} y={array("run").column(1)} />
```

`NDimensionalArray??` shows how to save one, pick parts of it and calculate with it.
{% endif -%}
{%- endblock %}
