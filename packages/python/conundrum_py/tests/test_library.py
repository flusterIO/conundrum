"""Each call has to send exactly the sample request. Fluster's Swift tests read the same samples."""

import base64
import io
import json
import stat
from dataclasses import dataclass
from datetime import date, datetime
from decimal import Decimal

import pytest

import conundrum_py as fluster
from conundrum_py import _connection, _convert
from conftest import SAMPLES


@pytest.fixture(autouse=True)
def browser(monkeypatch):
    opened = []
    monkeypatch.setattr("webbrowser.open", opened.append)
    return opened


def sent(app, action):
    assert app.requests[-1] == (action, SAMPLES[action]["request"])


def test_notes(app, browser):
    note = fluster.create_note("# Entropy")
    sent(app, "notes/create")
    assert (note.id, note.title, note.topic) == ("n1", "Entropy", None)
    assert fluster.get_note("Entropy") == note
    sent(app, "notes/get")
    note.update("# Entropy\n\nMore.")
    sent(app, "notes/update")
    assert note.text == "# Entropy\n\nMore."


def test_preview_opens_a_page_and_saves_nothing(app, browser):
    page = fluster.preview("# Draft")
    sent(app, "notes/preview")
    assert browser == [page.as_uri()]
    assert "Draft é" in page.read_text(encoding="utf-8")
    assert len(app.requests) == 1
    page.unlink()


@pytest.mark.parametrize("library", ["pandas", "polars"])
def test_templates(app, library):
    template = SAMPLES["templates/render"]["request"]["template"]
    text = SAMPLES["templates/render"]["reply"]["text"]
    data = {"title": "R&D", "runs": pytest.importorskip(library).DataFrame({"speed": [9.8, 19.6]})}
    assert fluster.render_handlebars(template, data) == text
    sent(app, "templates/render")

    note = fluster.create_note_with_handlebars(template, data)
    assert [action for action, _ in app.requests[1:]] == ["templates/render", "notes/create"]
    assert app.requests[-1][1] == {"text": text}
    note.update_with_handlebars(template, data)
    assert app.requests[-1] == ("notes/update", {"id": "n1", "text": text})


def test_a_template_with_a_problem_saves_nothing(app):
    note = fluster.create_note("# Entropy")
    app.fail("templates/render", 400, "bad_request", "The template uses “titel” on line 1.")
    with pytest.raises(fluster.FlusterError, match="titel"):
        fluster.create_note_with_handlebars("# {{titel}}", {"title": "Entropy"})
    with pytest.raises(fluster.FlusterError, match="titel"):
        note.update_with_handlebars("# {{titel}}", {"title": "Entropy"})
    assert "notes/update" not in [action for action, _ in app.requests]
    assert [action for action, _ in app.requests].count("notes/create") == 1
    assert note.text == "# Entropy"


def test_template_data(app):
    import numpy as np
    import pandas as pd
    import polars as pl

    @dataclass
    class Run:
        speed: float

    given = {
        "whole": np.int64(3), "small": np.float32(0.1), "yes": np.bool_(True), "large": 2**60,
        "missing": [None, float("nan"), pd.NA, pd.NaT, np.nan], "infinite": float("inf"),
        "day": date(2026, 12, 24), "time": pd.Timestamp("2026-12-24 15:30"), "moment": np.datetime64("2026-12-24"),
        "price": Decimal("1.50"), "array": np.array([[1, 2], [3, 4]]), "range": range(2), "run": Run(9.8),
        "series": pd.Series([1.5, 2.5]), "polars": pl.Series([1, 2]), 7: "key",
        "named": pd.DataFrame({"x": [1]}, index=pd.Index(["a"], name="site")),
        "note": fluster.get_note("Entropy"),
    }
    plain = _convert.template_data(given)
    note = plain.pop("note")
    assert (note["title"], note["tags"]) == ("Entropy", ["physics"])
    assert plain == {
        "whole": 3, "small": 0.1, "yes": True, "large": str(2**60), "missing": [None] * 5, "infinite": "inf",
        "day": "2026-12-24", "time": "2026-12-24 15:30:00", "moment": "2026-12-24", "price": "1.50",
        "array": [[1, 2], [3, 4]], "range": [0, 1], "run": {"speed": 9.8}, "series": [1.5, 2.5], "polars": [1, 2],
        "7": "key", "named": [{"site": "a", "x": 1}],
    }
    json.dumps(plain, allow_nan=False)
    for not_a_dictionary in ([1, 2], "text", pd.DataFrame({"x": [1]})):
        with pytest.raises(TypeError, match="needs a dictionary"):
            _convert.template_data(not_a_dictionary)


@pytest.mark.parametrize("library", ["pandas", "polars"])
def test_tables(app, library):
    frame = pytest.importorskip(library).DataFrame({"t": [1, 2], "x": [2.5, 3.5]})
    table = fluster.save_table(frame, "trial-4")
    sent(app, "tables/save")
    assert (table.rows, table.columns) == (2, ["t", "x"])


def test_other_tables():
    import pandas as pd
    import polars as pl

    assert _convert.table_csv(pd.DataFrame({"x": [1]}, index=pd.Index(["a"], name="site"))) == "site,x\na,1\n"
    assert _convert.table_csv(pd.Series([1, 2], name="x")) == "x\n1\n2\n"
    assert _convert.table_csv(pl.Series("x", [1, 2])) == "x\n1\n2\n"
    assert _convert.table_csv(pl.DataFrame({"x": [1]}).lazy()) == "x\n1\n"
    with pytest.raises(TypeError, match="pandas.DataFrame"):
        _convert.table_csv([[1, 2]])


def test_images(app, tmp_path):
    data = base64.b64decode(SAMPLES["images/save"]["request"]["data"])
    file = tmp_path / "dot.png"
    file.write_bytes(data)
    for image in (data, file, str(file)):
        saved = fluster.save_image(image, "dot", alt_text="A dot")
        sent(app, "images/save")
        assert (saved.name, saved.width) == ("dot", 1)


def test_plots_and_pillow():
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from PIL import Image

    figure, axes = plt.subplots()
    axes.plot([1, 2, 3])
    for image in (figure, axes, plt, Image.new("RGB", (3, 2))):
        kind, data = _convert.image_file(image)
        assert kind == "png"
        assert Image.open(io.BytesIO(base64.b64decode(data))).format == "PNG"
    with pytest.raises(TypeError, match="Matplotlib"):
        _convert.image_file(12)
    with pytest.raises(ValueError):
        _convert.image_file(b"hello")


def test_flashcards(app):
    card = fluster.create_flashcard(
        "Entropy", "What does it measure?", "Disorder", tags="physics", subject="Physics")
    sent(app, "flashcards/create")
    assert fluster.flashcards(tag="physics", progress="needs_work") == [card]
    sent(app, "flashcards/query")
    card.update(answer="The number of microstates", topic=None)
    sent(app, "flashcards/update")
    assert card.answer == "The number of microstates" and card.topic is None
    card.delete()
    sent(app, "flashcards/delete")


def test_deleting_no_cards_asks_nothing(app):
    assert fluster.delete_flashcards([]) == 0
    assert app.requests == []


def test_kanban(app):
    [card] = fluster.kanban_cards(board="Thesis", list="Doing", done=False)
    sent(app, "kanban/query")
    card.update(due=datetime(2026, 12, 24, 15, 30), done=True)
    sent(app, "kanban/update")
    assert card.done
    card.move("Done", 0)
    sent(app, "kanban/move")
    assert card.list == "Done"
    assert _convert.due_text(date(2026, 12, 24)) == "2026-12-24"
    assert _convert.due_text(None) == ""


@pytest.mark.parametrize(
    "code, error",
    [("note_limit", fluster.NoteLimitError), ("not_found", fluster.NotFoundError), ("failed", fluster.FlusterError)])
def test_errors(app, code, error):
    app.fail("notes/create", 400, code, "Nothing was saved.")
    with pytest.raises(error, match="Nothing was saved."):
        fluster.create_note("x")


def test_too_large_is_refused_before_sending(app, monkeypatch):
    monkeypatch.setattr(_connection, "_LARGEST_REQUEST", 100)
    with pytest.raises(fluster.FlusterError, match="too large"):
        fluster.create_note("x" * 200)
    assert app.requests == []


def test_connecting_is_remembered_privately(app, home, monkeypatch):
    monkeypatch.delenv("FLUSTER_SETUP_CODE")
    with pytest.raises(fluster.NotConnectedError, match="Settings > Python"):
        fluster.get_note("Entropy")
    fluster.connect(app.code)
    fluster.connect(app.code)
    file = home / ".config/conundrum-py/connection"
    assert stat.S_IMODE(file.stat().st_mode) == 0o600
    assert fluster.get_note("Entropy").id == "n1"


def test_bad_codes_are_not_remembered(app, home):
    port = app.code.split("-")[0]
    for code in ("nonsense", f"{port}-{'b2' * 32}"):
        with pytest.raises(fluster.NotConnectedError):
            fluster.connect(code)
    assert not (home / ".config/conundrum-py/connection").exists()


def test_versions_that_do_not_match(app):
    app.replies["status"] = (200, {"api_version": 2, "app_version": "9"})
    with pytest.raises(fluster.FlusterError, match="pip install --upgrade"):
        fluster.connect(app.code)


def test_opens_the_app_if_it_is_closed(app, monkeypatch):
    port, connected, opened = app.server.server_port, _connection._connected, []

    def closed_until_opened(_):
        if not opened:
            raise ConnectionRefusedError
        return connected(port)

    monkeypatch.setattr(_connection, "APP_PORT", port)
    monkeypatch.setattr(_connection, "_connected", closed_until_opened)
    monkeypatch.setattr(_connection, "_open_app", lambda: opened.append(1) or True)
    fluster.get_note("Entropy")
    assert (len(opened), len(app.requests)) == (1, 1)


def test_a_debug_build_is_not_opened(monkeypatch):
    monkeypatch.setattr(_connection, "_open_app", lambda: pytest.fail("opened the app"))
    monkeypatch.setenv("FLUSTER_SETUP_CODE", f"1025-{'a1' * 32}")
    with pytest.raises(fluster.NotConnectedError, match="isn't answering"):
        fluster.get_note("Entropy")
