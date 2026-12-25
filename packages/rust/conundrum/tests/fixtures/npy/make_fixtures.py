"""Writes the .npy files the array tests read, with NumPy itself. From the repository's root:

    uv run --project packages/python/conundrum_py python packages/rust/conundrum/tests/fixtures/npy/make_fixtures.py
"""

from pathlib import Path

import numpy as np

HERE = Path(__file__).parent
TYPES = [
    "bool", "int8", "int16", "int32", "int64", "uint8", "uint16", "uint32", "uint64",
    "float16", "float32", "float64", "complex64", "complex128",
]


def save(name, array, **options):
    with open(HERE / f"{name}.npy", "wb") as file:
        np.lib.format.write_array(file, np.asanyarray(array), **options)


for kind in TYPES:
    save(kind, np.arange(6).reshape(2, 3).astype(kind))

grid = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
save("fortran", np.asfortranarray(grid))
save("big_endian", grid.astype(">f8"))
save("v2", grid, version=(2, 0))
save("scalar", np.array(7.5))
save("empty", np.empty((0, 3)))
save("cube", np.arange(24).reshape(2, 3, 4))
save("special", np.array([np.nan, np.inf, -np.inf, -0.0]))
save("object", np.array([{"a": 1}, None], dtype=object), allow_pickle=True)
