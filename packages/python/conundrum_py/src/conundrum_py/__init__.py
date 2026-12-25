"""Use Fluster from Python.

    import conundrum_py as fluster

    note = fluster.create_note("# Entropy")
"""

from importlib.metadata import version as _version

from ._connection import connect
from ._library import (
    Flashcard,
    KanbanCard,
    Note,
    create_flashcard,
    create_note,
    create_note_with_handlebars,
    delete_flashcards,
    flashcards,
    get_array,
    get_kanban_card,
    get_note,
    kanban_cards,
    preview,
    render_handlebars,
    save_array,
    save_image,
    save_table,
)
from .errors import FlusterError, NotConnectedError, NoteLimitError, NotFoundError

__version__ = _version("conundrum-py")

__all__ = [
    "Flashcard",
    "FlusterError",
    "KanbanCard",
    "NotConnectedError",
    "NotFoundError",
    "Note",
    "NoteLimitError",
    "connect",
    "create_flashcard",
    "create_note",
    "create_note_with_handlebars",
    "delete_flashcards",
    "flashcards",
    "get_array",
    "get_kanban_card",
    "get_note",
    "kanban_cards",
    "preview",
    "render_handlebars",
    "save_array",
    "save_image",
    "save_table",
]
