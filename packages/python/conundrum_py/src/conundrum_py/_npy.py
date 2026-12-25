"""Writes and reads NumPy's .npy files without NumPy, as numbers in nested lists."""

from __future__ import annotations

import ast
import math
import struct
from collections.abc import Iterator
from typing import Any

_MAGIC = b"\x93NUMPY"
# NumPy's name for each type of value, and struct's.
_CODES = {
    "b1": "?", "i1": "b", "i2": "h", "i4": "i", "i8": "q", "u1": "B", "u2": "H", "u4": "I", "u8": "Q",
    "f2": "e", "f4": "f", "f8": "d", "c8": "ff", "c16": "dd",
}


def dump(values: Any) -> bytes:
    """Nested lists, or one number, as a .npy file."""
    shape = _shape(values)
    numbers = list(_flat(values, shape))
    kind = _kind(numbers)
    if kind == "c16":
        numbers = [part for number in map(complex, numbers) for part in (number.real, number.imag)]
    data = struct.pack(f"<{len(numbers)}{_CODES[kind][0]}", *numbers)
    descr = "|b1" if kind == "b1" else f"<{kind}"
    header = f"{{'descr': '{descr}', 'fortran_order': False, 'shape': {shape!r}, }}"
    # NumPy leaves room for the first side to grow, and lines the values up on 64 bytes.
    header += " " * (21 - len(repr(shape[0]))) if shape else ""
    header += " " * (-(len(_MAGIC) + 4 + len(header) + 1) % 64) + "\n"
    return _MAGIC + b"\x01\x00" + struct.pack("<H", len(header)) + header.encode("latin1") + data


def _is_list(values: Any) -> bool:
    return isinstance(values, (list, tuple, range))


def _shape(values: Any) -> tuple[int, ...]:
    shape = []
    while _is_list(values):
        shape.append(len(values))
        if not values:
            break
        values = values[0]
    return tuple(shape)


def _flat(values: Any, shape: tuple[int, ...]) -> Iterator[Any]:
    if _is_list(values) != bool(shape) or (shape and len(values) != shape[0]):
        raise ValueError("The lists in an array have to be the same length. Nothing was saved.")
    if not shape:
        yield values
        return
    for item in values:
        yield from _flat(item, shape[1:])


def _kind(numbers: list[Any]) -> str:
    """The type that holds all of them, as NumPy would choose it."""
    for number in numbers:
        if not isinstance(number, (bool, int, float, complex)):
            raise TypeError(f"An array holds numbers, not {type(number).__name__}. Nothing was saved.")
    whole = [number for number in numbers if isinstance(number, int)]
    least, most = min(whole, default=0), max(whole, default=0)
    if least < -(2**63) or most >= 2**64 or (least < 0 and most >= 2**63):
        raise ValueError("Whole numbers in an array can have 64 bits at most. Nothing was saved.")
    if any(isinstance(number, complex) for number in numbers):
        return "c16"
    if len(whole) < len(numbers) or not numbers:
        return "f8"
    if all(isinstance(number, bool) for number in numbers):
        return "b1"
    return "u8" if most >= 2**63 else "i8"


def load(data: bytes) -> Any:
    """What's in a .npy file, as nested lists, or one number if it has no dimensions."""
    try:
        return _load(data)
    except (struct.error, SyntaxError, KeyError, TypeError, IndexError, RecursionError) as problem:
        raise ValueError("This isn't a .npy file that can be read.") from problem


def _load(data: bytes) -> Any:
    if data[:6] != _MAGIC:
        raise ValueError("This isn't a .npy file.")
    length_format = "<H" if data[6] == 1 else "<I"
    start = 8 + struct.calcsize(length_format)
    (length,) = struct.unpack_from(length_format, data, 8)
    header = ast.literal_eval(data[start : start + length].decode("latin1" if data[6] < 3 else "utf-8").strip())
    descr, shape = header["descr"], tuple(header["shape"])
    if not isinstance(descr, str) or descr[1:] not in _CODES:
        raise ValueError(f"This file holds something other than numbers ({descr}).")
    code, count = _CODES[descr[1:]], math.prod(shape)
    # An array without values can still have a side of a trillion.
    if not count and math.prod(filter(None, shape)) > 32_000_000:
        raise ValueError("This isn't a .npy file that can be read.")
    order = ">" if descr[0] == ">" else "<"
    numbers: Any = struct.unpack(f"{order}{count * len(code)}{code[0]}", data[start + length :])
    if len(code) == 2:
        numbers = list(map(complex, numbers[::2], numbers[1::2]))
    if not shape:
        return numbers[0]
    # How far apart neighbors along each axis are.
    if header["fortran_order"]:
        steps = [math.prod(shape[:axis]) for axis in range(len(shape))]
    else:
        steps = [math.prod(shape[axis + 1 :]) for axis in range(len(shape))]

    def nested(axis: int, first: int) -> list[Any]:
        side, step = shape[axis], steps[axis]
        if axis == len(shape) - 1:
            return list(numbers[first : first + side * step : step])
        return [nested(axis + 1, first + index * step) for index in range(side)]

    return nested(0, 0)
