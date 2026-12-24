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

Saving a table or an image with a name you've used before replaces the old one, so you can run a
notebook again without making copies.
