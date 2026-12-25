"""The functions and objects people use. Their fields come from the generated types."""

from __future__ import annotations

import json
import tempfile
import webbrowser
from collections.abc import Iterable, Mapping
from datetime import date, datetime
from pathlib import Path
from typing import Any, Literal

from . import _convert
from ._connection import send
from .code_gen import api


class _Unchanged:
    def __repr__(self) -> str:
        return "UNCHANGED"


# The default in updates, since None means "remove it".
UNCHANGED: Any = _Unchanged()


def _given(**fields: Any) -> dict[str, Any]:
    """The fields to change. Fluster takes empty text to mean "remove it"."""
    return {name: "" if value is None else value for name, value in fields.items() if value is not UNCHANGED}


def _tags(tags: Iterable[str] | str) -> list[str]:
    return [tags] if isinstance(tags, str) else list(tags)


class _Live:
    def _refresh(self, new: Any) -> None:
        for name in type(new).model_fields:
            setattr(self, name, getattr(new, name))


# Notes


class Note(_Live, api.PythonNote):
    """A note in Fluster."""

    def update(self, text: str) -> None:
        """Replaces the note's text."""
        self._refresh(send("notes/update", api.PythonUpdateNote(id=self.id, text=text), Note))

    def update_with_handlebars(self, template: str, data: Mapping[str, Any]) -> None:
        """Replaces the note's text with a Handlebars template, filled in. See `render_handlebars`."""
        self.update(render_handlebars(template, data))

    def preview(self, *, dark: bool = False) -> Path:
        """Shows the note in your browser."""
        return preview(self.text, dark=dark)


def create_note(text: str) -> Note:
    """Saves a new note, written in Conundrum or plain Markdown."""
    return send("notes/create", api.PythonCreateNote(text=text), Note)


def create_note_with_handlebars(template: str, data: Mapping[str, Any]) -> Note:
    """Saves a new note from a Handlebars template, filled in. See `render_handlebars`."""
    return create_note(render_handlebars(template, data))


def render_handlebars(template: str, data: Mapping[str, Any]) -> str:
    """Fills in a Handlebars template and returns the text, without saving anything.

        render_handlebars("# {{title}}{{#each runs}}\\n- {{speed}}{{/each}}", {"title": "Drag", "runs": df})

    `data` can hold anything you'd put in a dictionary, dataframes included: `{{#each}}` goes through
    their rows. A name that isn't in `data` raises a FlusterError, except in `{{#if}}` and the like.
    """
    request = api.PythonRenderTemplate(template=template, data=json.dumps(_convert.template_data(data)))
    return send("templates/render", request, api.PythonText).text


def get_note(note: str) -> Note:
    """Gets a note by its title or id."""
    return send("notes/get", api.PythonGetNote(note=note), Note)


def preview(text: str, *, dark: bool = False) -> Path:
    """Shows text as a finished note in your browser, without saving it to Fluster.

    Returns the web page's file.
    """
    page = send("notes/preview", api.PythonPreviewNote(text=text, dark=dark), api.PythonPage)
    with tempfile.NamedTemporaryFile(
        "w", encoding="utf-8", prefix="fluster-preview-", suffix=".html", delete=False
    ) as file:
        file.write(page.html)
    path = Path(file.name)
    webbrowser.open(path.as_uri())
    return path


# Tables, arrays and images


def save_table(table: Any, name: str) -> api.PythonTable:
    """Saves a pandas or polars dataframe, so notes can show, plot and query it by name.

    Replaces the table that has this name, if there is one.
    """
    return send("tables/save", api.PythonSaveTable(name=name, csv=_convert.table_csv(table)), api.PythonTable)


def save_array(array: Any, name: str) -> api.PythonArrayInfo:
    """Saves a NumPy array or nested lists of numbers, with any number of dimensions, so notes can
    plot it and calculate with it: `array("heat-grid")`.

    Replaces the array that has this name, if there is one. The reply has the name notes use it by.
    """
    return send("arrays/save", api.PythonSaveArray(name=name, data=_convert.array_file(array)), api.PythonArrayInfo)


def get_array(name: str) -> Any:
    """Gets a saved array by its name: a NumPy array, or nested lists if NumPy isn't installed."""
    return _convert.array_from(send("arrays/get", api.PythonGetArray(name=name), api.PythonArray).data)


def save_image(image: Any, name: str, *, alt_text: str | None = None) -> api.PythonImage:
    """Saves a Matplotlib plot, a Pillow image or an image file, so notes can show it by name.

    Replaces the image that has this name, if there is one.
    """
    kind, data = _convert.image_file(image)
    request = api.PythonSaveImage(name=name, format=kind, data=data, alt_text=alt_text)
    return send("images/save", request, api.PythonImage)


# Flashcards

Progress = Literal["new", "needs_work", "going_well"]


class Flashcard(_Live, api.PythonFlashcard):
    """A flashcard in Fluster."""

    def update(
        self, *, label: str = UNCHANGED, question: str = UNCHANGED, answer: str = UNCHANGED,
        explanation: str | None = UNCHANGED, tags: Iterable[str] | str = UNCHANGED,
        topic: str | None = UNCHANGED, subject: str | None = UNCHANGED,
    ) -> None:
        """Changes what you pass and keeps the rest. None removes an explanation, topic or subject."""
        changes = _given(
            label=label, question=question, answer=answer, explanation=explanation, topic=topic, subject=subject)
        if tags is not UNCHANGED:
            changes["tags"] = _tags(tags or [])
        self._refresh(send("flashcards/update", api.PythonUpdateFlashcard(id=self.id, **changes), Flashcard))

    def delete(self) -> None:
        """Deletes the card from Fluster. This can't be undone."""
        delete_flashcards([self])


class _Flashcards(api.PythonFlashcards):
    cards: list[Flashcard]


def create_flashcard(
    label: str, question: str, answer: str, *, explanation: str | None = None,
    tags: Iterable[str] | str = (), topic: str | None = None, subject: str | None = None,
    note: Note | str | None = None,
) -> Flashcard:
    """Saves a new flashcard. `label` is its short title, and `note` is the note (or note id) it's about."""
    request = api.PythonCreateFlashcard(
        label=label, question=question, answer=answer, explanation=explanation, tags=_tags(tags),
        topic=topic, subject=subject, note_id=note.id if isinstance(note, Note) else note)
    return send("flashcards/create", request, Flashcard)


def flashcards(
    search: str | None = None, *, tag: str | None = None, topic: str | None = None,
    subject: str | None = None, progress: Progress | None = None,
) -> list[Flashcard]:
    """Finds flashcards that match everything you pass, those you miss most first. Pass nothing for all."""
    request = api.PythonFindFlashcards(
        search=search, tag=tag, topic=topic, subject=subject,
        progress=None if progress is None else api.PythonProgress(progress))
    return send("flashcards/query", request, _Flashcards).cards


def delete_flashcards(cards: Iterable[Flashcard | str]) -> int:
    """Deletes these cards (or card ids) from Fluster and says how many. This can't be undone."""
    if isinstance(cards, (str, Flashcard)):
        cards = [cards]
    ids = [card if isinstance(card, str) else card.id for card in cards]
    if not ids:
        return 0
    return send("flashcards/delete", api.PythonDeleteFlashcards(ids=ids), api.PythonDone).count


# Kanban


class KanbanCard(_Live, api.PythonKanbanCard):
    """A card on one of Fluster's Kanban boards."""

    def update(
        self, *, title: str = UNCHANGED, text: str = UNCHANGED,
        due: date | datetime | str | None = UNCHANGED, done: bool = UNCHANGED,
    ) -> None:
        """Changes what you pass and keeps the rest. A due date can be a date, a datetime or
        text such as "2026-12-24"; None removes it."""
        changes = _given(title=title, text=text, done=done)
        if due is not UNCHANGED:
            changes["due"] = _convert.due_text(due)
        self._refresh(send("kanban/update", api.PythonUpdateKanbanCard(id=self.id, **changes), KanbanCard))

    def move(self, list: str, position: int | None = None) -> None:
        """Moves the card to another list on its board: to the end, or to a position counting from 0."""
        request = api.PythonMoveKanbanCard(id=self.id, list=list, position=position)
        self._refresh(send("kanban/move", request, KanbanCard))


class _KanbanCards(api.PythonKanbanCards):
    cards: list[KanbanCard]


def kanban_cards(
    search: str | None = None, *, board: str | None = None, list: str | None = None,
    tag: str | None = None, done: bool | None = None,
) -> list[KanbanCard]:
    """Finds Kanban cards that match everything you pass. Pass nothing for all."""
    request = api.PythonFindKanbanCards(search=search, board=board, list=list, tag=tag, done=done)
    return send("kanban/query", request, _KanbanCards).cards


def get_kanban_card(id: str) -> KanbanCard:
    """Gets one Kanban card by its id."""
    from .errors import NotFoundError

    cards = send("kanban/query", api.PythonFindKanbanCards(id=id), _KanbanCards).cards
    if not cards:
        raise NotFoundError(f'No Kanban card has the id "{id}".')
    return cards[0]
