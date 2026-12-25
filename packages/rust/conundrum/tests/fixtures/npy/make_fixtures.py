"""Writes the .npy files the array tests read, and what calculations with them should give, with NumPy
itself. From the repository's root:

    uv run --project packages/python/conundrum_py python packages/rust/conundrum/tests/fixtures/npy/make_fixtures.py
"""

import json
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

c = np.arange(24).reshape(2, 3, 4)
s = np.sin(np.arange(24.0)).reshape(2, 3, 4) * 3
w = np.array([[1 + 2j, -0.5j, 3], [0.25 - 1j, -2 + 0.5j, 1j]])
n = np.array([[1.0, np.nan, 2.0], [np.inf, 4.0, -1.0]])
save("signal", s)
save("wave", w)
save("holes", n)

# `c`, `s`, `w` and `n` are those arrays in each expression: Rhai's, then NumPy's.
CASES = {
    "picks": [
        ("c[1]", c[1]), ("c[-1]", c[-1]), ("c[0..1]", c[0:1]), ("c[1..9]", c[1:9]), ("c[-1..2]", c[-1:2]), ("c[0..=1]", c[0:2]),
        ("c.take(2, 1)", c[:, :, 1]), ("c.take(-1, -1)", c[:, :, -1]), ("c.slice(1, 0, 2)", c[:, 0:2]), ("c.slice(1, 2, 1)", c[:, 2:1]),
        ("c[0].row(1)", c[0][1]), ("c[0].column(-1)", c[0][:, -1]), ("w[1]", w[1]), ("w[1][0]", w[1][0]), ("c[1][2][3]", c[1, 2, 3]),
        ("c.ndim", c.ndim), ("c.size", c.size),
    ],
    "reshapes": [
        ("c.reshape([4, 6])", c.reshape(4, 6)), ("c.reshape([-1, 2])", c.reshape(-1, 2)), ("c.transpose()", c.T),
        ("c.transpose().flatten()", c.T.flatten()), ("c.transpose().reshape([6, 4])", c.T.reshape(6, 4)),
        ("c[1].transpose()[2..4].flatten()", c[1].T[2:4].flatten()), ("w.transpose()", w.T),
    ],
    "broadcasts": [
        case
        for op in ["+", "-", "*", "/", "%", "**"]
        for case in [
            (f"s {op} s[0][0]", eval(f"s {op} s[0][0]")), (f"s {op} c[0..2].slice(1, 0, 3).take(2, 1)[0].reshape([3, 1])", eval(f"s {op} c[0, :, 1].reshape(3, 1)")),
            (f"s {op} 2", eval(f"s {op} 2")), (f"s {op} -1.5", eval(f"s {op} -1.5")), (f"2 {op} s", eval(f"2 {op} s")),
            (f"1.5 {op} s", eval(f"1.5 {op} s")), (f"s {op} [1, 2, 3, 4]", eval(f"s {op} np.array([1, 2, 3, 4])")),
        ]
    ] + [("-s", -s), ("c[0] - c[0].mean(0)", c[0] - c[0].mean(0)), ("atan2(s, c)", np.arctan2(s, c)), ("atan2(s, 2)", np.arctan2(s, 2))],
    "functions": [
        (f"{name}({arg})", function(eval(arg.replace("abs(s)", "np.abs(s)"))))
        for arg, functions in {
            "s": {"sin": np.sin, "cos": np.cos, "tan": np.tan, "atan": np.arctan, "sinh": np.sinh, "cosh": np.cosh, "tanh": np.tanh, "exp": np.exp,
                  "abs": np.abs, "floor": np.floor, "ceiling": np.ceil, "round": np.round, "sign": np.sign, "sqrt": np.sqrt, "ln": np.log},
            "abs(s) / 4": {"asin": np.arcsin, "acos": np.arccos, "ln": np.log, "log": np.log10, "sqrt": np.sqrt},
            "w": {"sin": np.sin, "cos": np.cos, "tan": np.tan, "asin": np.arcsin, "acos": np.arccos, "sinh": np.sinh, "cosh": np.cosh,
                  "tanh": np.tanh, "exp": np.exp, "ln": np.log, "log": np.log10, "sqrt": np.sqrt, "abs": np.abs},
        }.items()
        for name, function in functions.items()
    ] + [
        # Not all of `w`: it has 1j, where atan is infinite.
        ("atan(w[0])", np.arctan(w[0])),
       ("round(s, 2)", np.round(s, 2)), ("round(s * 100, -1)", np.round(s * 100, -1)), ("round(c / 2)", np.round(c / 2)), ("sign(c - 3)", np.sign(c - 3)), ("s.sin()", np.sin(s))],
    "summaries": [
        (f"{a}.{name}({axis})", getattr(eval(a), name)(*([int(axis)] if axis else [])))
        for a in ["s", "c", "s[0]"] for name in ["sum", "mean", "min", "max", "std"] for axis in ["", "0", "1", "-1"]
    ] + [("s.flatten().cumsum()", s.flatten().cumsum()), ("s.flatten().sum(0)", s.flatten().sum(0)), ("s.take(0, 0).transpose().sum(1)", s[0].T.sum(1))],
    "special_summaries": [
        ("n.sum()", n.sum()), ("n.max()", n.max()), ("n.min(0)", n.min(0)), ("n.max(1)", n.max(1)), ("n.mean(1)", n.mean(1)), ("n[1].max()", n[1].max()),
        ("e.sum()", np.empty((0, 3)).sum()), ("e.sum(0)", np.empty((0, 3)).sum(0)), ("e.max(1)", np.empty((0, 3)).max(1)), ("n[1].std()", np.nan),
        ("e.mean()", np.nan), ("e.std()", np.nan),
    ],
    "complex_numbers": [
        ("w + 1", w + 1), ("2 * w", 2 * w), ("w * w", w * w), ("w / (w + 5)", w / (w + 5)), ("w - n[0..1].slice(1, 0, 1)", w - n[0:1, 0:1]), ("w ** 2", w**2), ("w ** 0.5", w**0.5),
        ("2 ** w", 2**w), ("w.real()", w.real), ("w.imag()", w.imag), ("w.abs()", np.abs(w)), ("w.conj()", w.conj()), ("s.real()", s), ("s.imag()", s * 0.0 + 0.0),
        ("s.conj()", s), ("w.sum()", w.sum()), ("w.mean(0)", w.mean(0)), ("w.std()", w.std()), ("w.std(1)", w.std(1)), ("w[0].cumsum()", w[0].cumsum()), ("-w", -w),
    ],
}


def expected(value):
    value = np.asarray(value)
    kind = "complex" if np.iscomplexobj(value) else "real"
    return {"shape": list(value.shape), kind: [[repr(float(v.real)), repr(float(v.imag))] if kind == "complex" else repr(float(v)) for v in value.flatten()]}


with np.errstate(all="ignore"):
    lines = [json.dumps({"test": test, "code": code, **expected(value)}) for test, cases in CASES.items() for code, value in cases]
(HERE / "expected.json").write_text("[" + ",\n".join(lines) + "]\n")
