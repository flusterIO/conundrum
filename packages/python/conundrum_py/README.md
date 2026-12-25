# conundrum-py

Use [Fluster](https://flusterapp.com) from Python. Turn an analysis into a note, keep the data and
plots beside it, and make flashcards from what you learned.

Needs Fluster for Mac. Install it with `pip install conundrum-py`.

## Connect once

In Fluster, open **Settings > Python**, turn it on and click **Copy Setup Code**. Paste it into
Python and run it. This Mac remembers it, so you won't need it again.

The code lets a program read and change your Fluster library, so don't share it.

## Use it

```python
import conundrum_py as fluster
import matplotlib.pyplot as plt

note = fluster.create_note("# Entropy\n\nIt never goes down.")
note.update(note.text + "\n\nIn a closed system.")

note = fluster.get_note("Entropy")           # by title or id
fluster.preview("# Just a draft")            # opens in your browser, saves nothing

fluster.save_table(df, "trial-4")            # a pandas or polars dataframe
fluster.save_array(grid, "heat-grid")        # a NumPy array or nested lists
fluster.save_image(plt.gcf(), "decay-plot")  # a plot, an image file or a Pillow image

card = fluster.create_flashcard("Entropy", "What does it measure?", "Disorder", tags=["physics"])
for card in fluster.flashcards(tag="physics", progress="needs_work"):
    print(card.question, card.times_wrong)
card.update(answer="The number of microstates")
card.delete()

for card in fluster.kanban_cards(board="Thesis", done=False):
    print(card.title, card.due)
card.update(done=True)
card.move("Finished")
```

## Plot and calculate with arrays

```python
import numpy as np

x, y = np.meshgrid(np.linspace(-3, 3, 100), np.linspace(-3, 3, 100))
fluster.save_array(np.exp(-(x**2 + y**2)), "heat-grid")

grid = fluster.get_array("heat-grid")  # the same shape, type and values, in any script
```

Use it by name in your notes. Plots draw it, and Logic blocks calculate with it:

```mdx
<SurfacePlot z={array("heat-grid")} />
```

Arrays can have any number of dimensions, and hold whole numbers, decimals, complex numbers or true
and false. Without NumPy, nested lists work both ways.

## Fill in a template

Write the note once with [Handlebars](https://handlebarsjs.com/guide/), and let your data fill it in.
Values can be anything you'd put in a dictionary, dataframes included.

```python
report = """# {{title}}

{{#each runs}}
- **{{name}}:** {{speed}} m/s
{{/each}}
{{#if comment}}
{{comment}}
{{/if}}
"""

note = fluster.create_note_with_handlebars(report, {"title": "Trial 4", "runs": df})
note.update_with_handlebars(report, {"title": "Trial 5", "runs": new_df})

question = fluster.render_handlebars("How fast is {{name}}?", {"name": "sound"})
```

`render_handlebars` gives you the text, to use wherever you like: a flashcard, a Kanban card or a
preview. If the template uses a name that isn't in your data, you get an error and nothing is saved.
To write `{{` itself, put a backslash before it, and leave a space where LaTeX braces meet a value:
`$x^{ {{n}} }$`.

## Run it again

Saving a table, an array or an image with a name you've used before replaces the old one, so you can run a
notebook again without making copies.
