"""Arrays, with NumPy and without it."""

import base64
import io
import sys
from datetime import datetime
from pathlib import Path

import numpy as np
import pandas as pd
import polars as pl
import pytest

import conundrum_py as fluster
from conundrum_py import _npy
from conundrum_py import _connection, _convert, _npy
from conftest import SAMPLES

# NumPy wrote these. The Rust tests read them too.
FIXTURES = Path(__file__).parents[3] / "rust/conundrum/tests/fixtures/npy"
KEPT = ["?", "i1", "i2", "i4", "i8", "u1", "u2", "u4", "u8", "f2", "f4", "f8", "c8", "c16"]


@pytest.fixture
def no_numpy(monkeypatch):
    monkeypatch.setitem(sys.modules, "numpy", None)


def sent(app, action):
    assert app.requests[-1] == (action, SAMPLES[action]["request"])


def answer(app, data):
    app.replies["arrays/get"] = (200, {"name": "a", "data": base64.b64encode(data).decode()})


def there_and_back(app, array):
    """Saves an array, then reads back what was sent."""
    fluster.save_array(array, "a")
    answer(app, base64.b64decode(app.requests[-1][1]["data"]))
    return fluster.get_array("a")


def test_sends_the_sample(app):
    saved = fluster.save_array(np.array([[1.0, 2.0], [3.0, 4.0]]), "heat-grid")
    sent(app, "arrays/save")
    assert (saved.name, saved.dtype, saved.shape) == ("heat-grid", "float64", [2, 2])
    array = fluster.get_array("heat-grid")
    sent(app, "arrays/get")
    assert isinstance(array, np.ndarray) and array.tolist() == [[1, 2], [3, 4]]


def test_sends_the_sample_without_numpy(app, no_numpy):
    fluster.save_array([[1.0, 2.0], [3.0, 4.0]], "heat-grid")
    sent(app, "arrays/save")
    assert fluster.get_array("heat-grid") == [[1.0, 2.0], [3.0, 4.0]]


GRID = np.arange(24.0).reshape(2, 3, 4)


@pytest.mark.parametrize(
    "array",
    [np.array([[0, 1, 2], [3, 100, 5]]).astype(kind) for kind in KEPT]
    + [np.array(2.5), np.empty((0, 3)), np.arange(5), GRID, np.asfortranarray(GRID), GRID.astype(">f8"), GRID[:, ::-2, 1:3]]
    + [np.array([np.nan, np.inf, -0.0]), np.array([2**64 - 1], "u8"), np.array([1 - 2j])],
    ids=lambda a: f"{a.dtype.str}{a.shape}",
)
def test_round_trips(app, array):
    back = there_and_back(app, array)
    assert (back.dtype, back.shape) == (array.dtype.newbyteorder("<"), array.shape)
    np.testing.assert_array_equal(back, array)


def test_other_things_numpy_takes(app):
    assert there_and_back(app, [[1, 2], [3, 4.5]]).tolist() == [[1, 2], [3, 4.5]]
    assert there_and_back(app, pd.Series([1, 2])).tolist() == [1, 2]
    assert there_and_back(app, 7).shape == ()


@pytest.mark.parametrize(
    "values, dtype",
    [
        ([True, False], "bool"), ([[1, -2], [3, 4]], "int64"), ([2**64 - 1, 0], "uint64"), ([[[1.5], [float("inf")]]], "float64"),
        ([1 + 2j, 3], "complex128"), ([], "float64"), ([[], []], "float64"), ((1, 2), "int64"), (2.5, "float64"), ([True, 2], "int64"),
    ],
)
def test_without_numpy(app, monkeypatch, values, dtype):
    written = _npy.dump(values)
    expected = np.asarray(values, dtype)
    read = np.load(io.BytesIO(written), allow_pickle=False)
    assert (read.dtype, read.shape, read.tolist()) == (np.dtype(dtype), expected.shape, expected.tolist())
    monkeypatch.setitem(sys.modules, "numpy", None)
    assert there_and_back(app, values) == expected.tolist()


def test_large_whole_numbers_keep_their_digits(app):
    """NumPy makes these decimals, which would lose some."""
    back = there_and_back(app, [[2**64 - 1, 0], [2**63 + 1, 5]])
    assert (back.dtype, back.tolist()) == (np.dtype("u8"), [[2**64 - 1, 0], [2**63 + 1, 5]])
    assert there_and_back(app, [1e300, 1]).tolist() == [1e300, 1]


def test_whole_numbers_beside_decimals_become_decimals(app, no_numpy):
    back = there_and_back(app, [1, 2.5])
    assert back == [1.0, 2.5] and type(back[0]) is float


@pytest.mark.parametrize("name", ["fortran", "big_endian"])
def test_reads_other_layouts_without_numpy(app, monkeypatch, name):
    data = (FIXTURES / f"{name}.npy").read_bytes()
    expected = np.load(io.BytesIO(data)).tolist()
    monkeypatch.setitem(sys.modules, "numpy", None)
    answer(app, data)
    assert fluster.get_array("a") == expected


@pytest.mark.parametrize("kind", KEPT)
def test_reads_every_type_without_numpy(kind):
    array = np.array([[0, 1, 2], [3, 100, 5]]).astype(kind)
    out = io.BytesIO()
    np.save(out, array)
    assert _npy.load(out.getvalue()) == array.tolist()


BAD = [
    [[1, 2], [3]], [1, [2]], [object()], [None, 1], ["a", "b"], "text", [datetime(2026, 1, 1)], [2**64], [-(2**63) - 1], [2**63, -1], {"a": 1},
]


@pytest.mark.parametrize("bad", BAD, ids=repr)
def test_refuses_without_numpy(app, no_numpy, bad):
    with pytest.raises((TypeError, ValueError)):
        fluster.save_array(bad, "a")
    assert app.requests == []


@pytest.mark.parametrize(
    "bad",
    BAD + [np.array(["2026-01-01"], "M8[D]"), np.ma.masked_array([1, 2], [True, False]), np.zeros(2, [("x", "f8")])],
    ids=repr,
)
def test_refuses(app, bad):
    with pytest.raises((TypeError, ValueError)):
        fluster.save_array(bad, "a")
    assert app.requests == []


@pytest.mark.skipif(np.dtype("longdouble").itemsize == 8, reason="here it's an ordinary float64")
def test_refuses_extended_precision(app):
    with pytest.raises(TypeError, match="float64"):
        fluster.save_array(np.array([1], "longdouble"), "a")
    assert app.requests == []


@pytest.mark.parametrize("table", [pd.DataFrame({"a": [1]}), pl.DataFrame({"a": [1]}), pl.LazyFrame({"a": [1]})], ids=["pandas", "polars", "lazy"])
def test_dataframes_are_tables(app, table):
    with pytest.raises(TypeError, match=r"save_table.*to_numpy"):
        fluster.save_array(table, "a")
    assert app.requests == []


@pytest.mark.parametrize("numpy", [True, False])
def test_never_unpickles(app, monkeypatch, numpy):
    if not numpy:
        monkeypatch.setitem(sys.modules, "numpy", None)
    monkeypatch.setattr("pickle.load", lambda *args, **kwargs: pytest.fail("unpickled"))
    answer(app, (FIXTURES / "object.npy").read_bytes())
    with pytest.raises(fluster.FlusterError):
        fluster.get_array("a")


@pytest.mark.parametrize("numpy", [True, False])
def test_a_broken_file(app, monkeypatch, numpy):
    if not numpy:
        monkeypatch.setitem(sys.modules, "numpy", None)
    whole = base64.b64decode(SAMPLES["arrays/get"]["reply"]["data"])
    for data in (b"", b"PK\x03\x04", whole[:40], whole[:-1]):
        answer(app, data)
        with pytest.raises(fluster.FlusterError):
            fluster.get_array("a")


def test_unknown_id(app):
    app.fail("arrays/get", 404, "not_found", 'No array is called "x".')
    with pytest.raises(fluster.NotFoundError, match="No array"):
        fluster.get_array("x")


def test_too_large(app, monkeypatch):
    monkeypatch.setattr(_connection, "_LARGEST_REQUEST", 1000)
    with pytest.raises(fluster.FlusterError, match="too large.*128 MB"):
        fluster.save_array(np.zeros(1000), "a")
    assert app.requests == []


def test_result_can_be_changed(app):
    array = fluster.get_array("heat-grid")
    array[0] = 1
    assert array.tolist() == [[1, 1], [3, 4]]


def test_a_huge_empty_shape_is_refused_without_numpy():
    header = "{'descr': '<f8', 'fortran_order': False, 'shape': (1000000000000, 0), }"
    damaged = b"\x93NUMPY\x01\x00" + len(header).to_bytes(2, "little") + header.encode()
    with pytest.raises(ValueError):
        _npy.load(damaged)
