{% extends "components/_layout.md" %}

{% block extra -%}
{%- if c.is_full %}
### Plot arrays

Draw a field you computed in Python, with a 2D array for each direction:

```md
<QuiverPlot u={array("wind-u")} v={array("wind-v")} xMin={0} xMax={10} yMin={0} yMax={10} />
```

Rows run along y and columns along x, as in Matplotlib.

`NDimensionalArray??` shows how to save one, pick parts of it and calculate with it.
{% endif -%}
{%- endblock %}
