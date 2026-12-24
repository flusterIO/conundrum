"""Turns dataframes, plots, images and dates into what Fluster stores."""

from __future__ import annotations

import base64
import io
import os
from datetime import date, datetime
from pathlib import Path
from typing import Any


def table_csv(table: Any) -> str:
    """A pandas or polars table as CSV. Neither library is imported: the table knows how to write itself."""
    if hasattr(table, "collect") and not hasattr(table, "write_csv"):
        table = table.collect()  # a polars LazyFrame
    if hasattr(table, "to_frame") and not hasattr(table, "columns"):
        table = table.to_frame()  # one column
    if hasattr(table, "write_csv"):
        return table.write_csv()
    if hasattr(table, "to_csv"):
        # Plain row numbers say nothing, but an index the user chose is data.
        return table.to_csv(index=type(table.index).__name__ != "RangeIndex")
    raise TypeError(
        f"save_table needs a pandas or polars dataframe, not {type(table).__name__}. "
        "Try pandas.DataFrame(your_data)."
    )


def image_file(image: Any) -> tuple[str, str]:
    """An image as its format and its bytes in base64."""
    if isinstance(image, (str, os.PathLike)):
        path = Path(image).expanduser()
        kind, data = path.suffix.lstrip(".").lower(), path.read_bytes()
        kind = kind or _format(data)
    elif isinstance(image, (bytes, bytearray)):
        data = bytes(image)
        kind = _format(data)
    else:
        kind, data = "png", _drawn(image)
    return kind, base64.b64encode(data).decode()


def _drawn(image: Any) -> bytes:
    out = io.BytesIO()
    if not hasattr(image, "savefig") and hasattr(image, "get_figure"):
        image = image.get_figure()  # Matplotlib axes, which is what pandas and seaborn plots return
    if hasattr(image, "savefig"):
        image.savefig(out, format="png", dpi=200, bbox_inches="tight")
    elif hasattr(image, "save") and hasattr(image, "mode"):
        image.save(out, format="PNG")  # Pillow
    else:
        raise TypeError(
            f"save_image needs a Matplotlib plot, a Pillow image, a file or its bytes, not {type(image).__name__}."
        )
    return out.getvalue()


def _format(data: bytes) -> str:
    if data.startswith(b"\x89PNG"):
        return "png"
    if data.startswith(b"\xff\xd8"):
        return "jpeg"
    if data.startswith(b"GIF8"):
        return "gif"
    if data[:4] == b"RIFF" and data[8:12] == b"WEBP":
        return "webp"
    if b"<svg" in data[:1024]:
        return "svg"
    raise ValueError("Couldn't tell what kind of image that is. Save it as a PNG file and pass the file's path.")


def due_text(due: date | datetime | str | None) -> str:
    """A due date as Fluster writes it. None becomes empty text, which removes it."""
    if due is None:
        return ""
    if isinstance(due, datetime):
        if due.tzinfo:
            due = due.astimezone()
        return due.strftime("%Y-%m-%d %H:%M")
    if isinstance(due, date):
        return due.isoformat()
    return due
