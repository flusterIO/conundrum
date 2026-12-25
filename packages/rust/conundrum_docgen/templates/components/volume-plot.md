{% extends "components/_layout.md" %}

{% block extra -%}
{%- if c.is_full %}
### Plot an array

Look inside a 3D array you computed in Python. Save it with `fluster.save_array(density, "density")`, and use its name:

```md
<VolumePlot value={array("density")} xMin={-1} xMax={1} yMin={-1} yMax={1} zMin={-1} zMax={1} />
```

Its axes are x, y and z, in that order.

`NDimensionalArray??` shows how to save one, pick parts of it and calculate with it.
{% endif -%}
{%- endblock %}
