"""Turns dataframes, arrays, plots, images, dates and template data into what Fluster takes."""

from __future__ import annotations

import base64
import dataclasses
import io
import math
import os
from collections.abc import Iterable, Mapping
from datetime import date, datetime
from pathlib import Path
from typing import Any

from pydantic import BaseModel

from . import _npy
from .errors import FlusterError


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


def _numpy() -> Any:
    """NumPy, if the user has it."""
    try:
        import numpy
    except ImportError:
        return None
    return numpy


def array_file(array: Any) -> str:
    """An array or nested lists as a .npy file, in base64."""
    if hasattr(array, "to_csv") and hasattr(array, "columns") or hasattr(array, "write_csv") or hasattr(array, "collect_schema"):
        raise TypeError("This is a dataframe. Save it with save_table, or pass its .to_numpy() to save its values as an array.")
    np = _numpy()
    data = _npy.dump(array) if np is None else _numpy_file(np, array)
    return base64.b64encode(data).decode()


def _numpy_file(np: Any, array: Any) -> bytes:
    if isinstance(array, np.ma.MaskedArray):
        raise TypeError("Fluster can't keep a masked array's mask. Pass array.filled(value) instead. Nothing was saved.")
    try:
        given, array = array, np.asarray(array)
    except ValueError as problem:
        raise ValueError(f"This can't be made into an array: {problem} Nothing was saved.") from problem
    if isinstance(given, (list, tuple)) and array.dtype.kind == "f" and (abs(array) >= 2**63).any():
        # NumPy makes whole numbers this large into decimals when they're beside small ones.
        exact = np.asarray(given, dtype=object)
        if all(isinstance(number, int) for number in exact.flat):
            try:
                array = exact.astype("u8")
            except OverflowError:
                raise ValueError("Whole numbers in an array can have 64 bits at most. Nothing was saved.") from None
    kind, size = array.dtype.kind, array.dtype.itemsize
    if kind not in "biufc":
        raise TypeError(
            f"An array holds numbers of 64 bits at most, or true and false, not {array.dtype}. Nothing was saved."
        )
    if size > (16 if kind == "c" else 8):
        name = "complex128" if kind == "c" else "float64"
        raise TypeError(f'{array.dtype} is too precise to keep. Pass array.astype("{name}") instead. Nothing was saved.')
    out = io.BytesIO()
    array = array.astype(array.dtype.newbyteorder("<"), order="C", copy=False)
    np.lib.format.write_array(out, array, allow_pickle=False)
    return out.getvalue()


def array_from(data: str) -> Any:
    """The array in a .npy file: NumPy's if the user has it, or nested lists."""
    np = _numpy()
    try:
        file = base64.b64decode(data)
        # Reading a pickle can run what's in it, so neither of these ever does.
        return _npy.load(file) if np is None else np.lib.format.read_array(io.BytesIO(file), allow_pickle=False)
    except ValueError as problem:
        raise FlusterError(f"The array couldn't be read. {problem}") from problem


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


def template_data(data: Any) -> dict[str, Any]:
    """What a template is filled in with, as plain values that can be written as JSON."""
    plain = _plain(data)
    if not isinstance(plain, dict):
        raise TypeError(
            f"A template needs a dictionary, not {type(data).__name__}. "
            'Give it a name, such as {"rows": your_data}, and use {{#each rows}} in the template.'
        )
    return plain


def _plain(value: Any) -> Any:
    if value is None or isinstance(value, (bool, str)):
        return value
    if isinstance(value, int):
        # JavaScript, which Handlebars runs in, rounds larger ones.
        return int(value) if abs(value) < 2**53 else str(int(value))
    if isinstance(value, float):
        if math.isnan(value):
            return None  # how pandas and NumPy write a missing value
        return float(value) if math.isfinite(value) else str(float(value))
    if type(value).__name__ in ("NAType", "NaTType"):
        return None
    if isinstance(value, (date, bytes)):
        return str(value)
    if isinstance(value, BaseModel):
        return _plain(value.model_dump())  # a note or a card
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return {field.name: _plain(getattr(value, field.name)) for field in dataclasses.fields(value)}
    if isinstance(value, Mapping):
        return {str(key): _plain(item) for key, item in value.items()}
    if hasattr(value, "to_dicts"):
        return _plain(value.to_dicts())  # polars
    if hasattr(value, "to_dict") and hasattr(value, "columns"):
        # As in save_table: an index the user chose is data.
        frame = value if type(value.index).__name__ == "RangeIndex" else value.reset_index()
        return _plain(frame.to_dict("records"))
    if hasattr(value, "dtype") and getattr(value, "ndim", None) == 0:
        if value.dtype.kind == "f":
            return _plain(float(str(value)))  # 0.1 in 32 bits is 0.1, not 0.10000000149011612
        return _plain(value.item()) if value.dtype.kind in "biu" else str(value)
    if isinstance(value, Iterable):
        return [_plain(item) for item in value]
    return str(value)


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
