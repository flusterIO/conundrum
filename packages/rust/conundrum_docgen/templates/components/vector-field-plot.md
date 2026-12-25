{% extends "components/_layout.md" %}

{% block extra -%}
{%- if c.is_full %}
### Plot arrays

Draw a field you computed in Python, with a 3D array for each direction:

```md
<VectorFieldPlot u={array("flow-u")} v={array("flow-v")} w={array("flow-w")} />
```

Their axes are x, y and z, in that order.

`NDimensionalArray??` shows how to save one, pick parts of it and calculate with it.
{% endif -%}
{%- endblock %}
