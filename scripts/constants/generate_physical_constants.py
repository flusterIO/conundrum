#!/usr/bin/env python3
"""Generates the physical constants Rhai code can use as `Const::c`, `Const::mu_0`, `Const::M_earth`, ...

    just generate-constants          # runs this in the `jupyter` conda env

Writes packages/rust/conundrum/src/parsers/conundrum/rhai/physical_constants_generated.rs, which is
committed, so building Conundrum never needs Python. Re-run it when scipy or astropy update their
constants. Sources, in order (a name already taken is skipped and reported):

1. scipy.constants.physical_constants: every current CODATA entry (obsolete ones are left out),
   with its unit and uncertainty, named in snake_case ("speed of light in vacuum" ->
   `speed_of_light_in_vacuum`, "Bohr magneton in eV/T" -> `bohr_magneton_in_ev_per_t`).
2. scipy.constants' own names. Those scipy defines straight from a CODATA entry
   (`c = speed_of_light = _cd('speed of light in vacuum')`) take that entry's unit, uncertainty and
   description. The rest are scipy's conversion factors to SI units (`inch`, `eV`, `atm`, ...), labelled
   with the SI unit from SI_UNIT below, or pure numbers (SI prefixes, `pi`, `golden`). A name that's
   none of these stops the script, so a new scipy unit can't arrive unlabelled.
3. astropy.constants: astronomical constants scipy doesn't have (`M_earth`, `R_earth`, `M_sun`, ...).

Every value is an f64: the largest is around 1e30 and CODATA gives at most ~13 significant digits,
well within f64's range and its 15-17 digits.
"""

import inspect
import math
import re
import sys
from pathlib import Path

import astropy.constants as astropy_constants
import scipy.constants as sc
from scipy.constants import _codata

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "packages/rust/conundrum/src/parsers/conundrum/rhai/physical_constants_generated.rs"

ASTROPY_NAMES = ["M_earth", "R_earth", "GM_earth", "M_sun", "R_sun", "L_sun", "GM_sun", "M_jup", "R_jup",
                 "GM_jup", "L_bol0", "au", "pc", "kpc"]

# The SI unit of each scipy conversion factor (scipy.constants documents them grouped this way).
SI_UNIT = {
    **dict.fromkeys(["gram", "metric_ton", "grain", "lb", "pound", "blob", "slinch", "slug", "oz", "ounce",
                     "stone", "long_ton", "short_ton", "troy_ounce", "troy_pound", "carat"], "kg"),
    **dict.fromkeys(["degree", "arcmin", "arcminute", "arcsec", "arcsecond"], "rad"),
    **dict.fromkeys(["minute", "hour", "day", "week", "year", "Julian_year"], "s"),
    **dict.fromkeys(["inch", "foot", "yard", "mile", "mil", "pt", "point", "survey_foot", "survey_mile",
                     "nautical_mile", "fermi", "angstrom", "micron", "au", "astronomical_unit", "light_year",
                     "parsec"], "m"),
    **dict.fromkeys(["atm", "atmosphere", "bar", "torr", "mmHg", "psi"], "Pa"),
    **dict.fromkeys(["hectare", "acre"], "m^2"),
    **dict.fromkeys(["litre", "liter", "gallon", "gallon_US", "fluid_ounce", "fluid_ounce_US", "bbl", "barrel",
                     "gallon_imp", "fluid_ounce_imp"], "m^3"),
    **dict.fromkeys(["kmh", "mph", "mach", "speed_of_sound", "knot"], "m s^-1"),
    **dict.fromkeys(["zero_Celsius", "degree_Fahrenheit"], "K"),
    **dict.fromkeys(["eV", "electron_volt", "calorie", "calorie_th", "calorie_IT", "erg", "Btu_th", "Btu",
                     "Btu_IT", "ton_TNT"], "J"),
    **dict.fromkeys(["hp", "horsepower"], "W"),
    **dict.fromkeys(["dyn", "dyne", "lbf", "pound_force", "kgf", "kilogram_force"], "N"),
}
# Pure numbers: SI and binary prefixes, and mathematical constants.
PURE_NUMBERS = {"pi", "golden", "golden_ratio", "quetta", "ronna", "yotta", "zetta", "exa", "peta", "tera",
                "giga", "mega", "kilo", "hecto", "deka", "deci", "centi", "milli", "micro", "nano", "pico",
                "femto", "atto", "zepto", "yocto", "ronto", "quecto", "kibi", "mebi", "gibi", "tebi", "pebi",
                "exbi", "zebi", "yobi"}

# Words Rhai reserves (keywords and reserved symbols): a constant can't be named one of these.
RHAI_RESERVED = {
    "let", "const", "fn", "if", "else", "switch", "do", "while", "until", "loop", "for", "in", "continue",
    "break", "return", "throw", "try", "catch", "true", "false", "private", "import", "export", "as",
    "this", "global", "var", "static", "shared", "goto", "exit", "match", "case", "public", "protected",
    "new", "use", "with", "module", "package", "super", "thread", "spawn", "go", "await", "async", "sync",
    "yield", "default", "void", "null", "nil", "print", "debug", "type_of", "eval", "Fn", "call", "curry",
    "is_shared", "is_def_fn", "is_def_var",
}
IDENTIFIER = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")


def snake_case(name: str) -> str:
    name = name.replace("/", " per ")
    name = re.sub(r"[^A-Za-z0-9]+", "_", name).strip("_").lower()
    return "_" + name if name[:1].isdigit() else name


def rust_string(text: str) -> str:
    escaped = text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", " ")
    return f'"{escaped}"'


def rust_float(value: float) -> str:
    text = repr(float(value))
    return text if any(ch in text for ch in ".eE") else text + ".0"


def main() -> int:
    constants: dict[str, dict] = {}
    skipped: list[str] = []

    def add(name, value, unit, uncertainty, description, source):
        if not IDENTIFIER.match(name) or name in RHAI_RESERVED:
            skipped.append(f"{name!r} ({source}): not a usable Rhai name")
            return
        if not isinstance(value, (int, float)) or isinstance(value, bool) or not math.isfinite(value):
            skipped.append(f"{name!r} ({source}): not a finite number")
            return
        if name in constants:
            skipped.append(f"{name!r} ({source}): already taken by {constants[name]['source']}")
            return
        constants[name] = dict(name=name, value=float(value), unit=unit or "", uncertainty=float(uncertainty or 0.0),
                               description=description, source=source)

    # 1. CODATA, current entries only.
    obsolete = set(getattr(_codata, "_obsolete_constants", ()))
    codata = {key: entry for key, entry in sc.physical_constants.items() if key not in obsolete}
    by_snake: dict[str, list[str]] = {}
    for key in codata:
        by_snake.setdefault(snake_case(key), []).append(key)
    collisions = {snake: keys for snake, keys in by_snake.items() if len(keys) > 1}
    if collisions:
        print("CODATA names that map to the same identifier:", collisions, file=sys.stderr)
        return 1
    for key in sorted(codata):
        value, unit, uncertainty = codata[key]
        add(snake_case(key), value, unit, uncertainty, key, "CODATA (scipy.constants)")

    # 2. scipy's own names. Which CODATA entry each comes from is read from scipy's source, not
    #    guessed from its value (299792458 is also the "inverse meter-hertz relationship").
    source = Path(inspect.getsourcefile(sc._constants)).read_text()
    from_codata: dict[str, str] = {}
    for line in source.splitlines():
        match = re.match(r"^((?:\s*\w+\s*=)+)\s*_cd\('([^']+)'\)", line)
        if match:
            for alias in re.findall(r"(\w+)\s*=", match.group(1)):
                from_codata[alias] = match.group(2)
    unknown = []
    for name in sorted(n for n in dir(sc) if not n.startswith("_")):
        value = getattr(sc, name)
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            continue
        key = from_codata.get(name)
        if key in codata:
            _, unit, uncertainty = codata[key]
            add(name, value, unit, uncertainty, key, "scipy.constants")
        elif name in SI_UNIT:
            add(name, value, SI_UNIT[name], 0.0, f"1 {name}, in {SI_UNIT[name]} (scipy.constants)", "scipy.constants")
        elif name in PURE_NUMBERS:
            add(name, value, "", 0.0, f"{name}, a pure number (scipy.constants)", "scipy.constants")
        else:
            unknown.append(name)
    if unknown:
        print("scipy.constants has names this script doesn't know the unit of; add them to SI_UNIT or "
              "PURE_NUMBERS:", unknown, file=sys.stderr)
        return 1

    # 3. astropy's astronomical constants.
    for name in ASTROPY_NAMES:
        constant = getattr(astropy_constants, name)
        add(name, constant.value, str(constant.unit), constant.uncertainty,
            f"{constant.name} ({constant.reference})", "astropy.constants")

    lines = [
        "// @generated by scripts/constants/generate_physical_constants.py from",
        f"// scipy {_scipy_version()} and astropy {_astropy_version()}. Don't edit by hand:",
        "// re-run `just generate-constants`.",
        "",
        "/// A physical constant (or unit conversion), available in Rhai as `Const::<name>`.",
        "#[derive(Debug, Clone, Copy, PartialEq)]",
        "pub struct PhysicalConstant {",
        "    /// The Rhai name: `Const::<name>`.",
        "    pub name: &'static str,",
        "    /// In SI units.",
        "    pub value: f64,",
        "    /// Empty for pure numbers and scipy's unit conversions.",
        "    pub unit: &'static str,",
        "    /// Standard uncertainty; 0 for exact values.",
        "    pub uncertainty: f64,",
        "    pub description: &'static str,",
        "    pub source: &'static str,",
        "}",
        "",
        "pub const PHYSICAL_CONSTANTS: &[PhysicalConstant] = &[",
    ]
    for c in constants.values():
        lines.append(
            f"    PhysicalConstant {{ name: {rust_string(c['name'])}, value: {rust_float(c['value'])}, "
            f"unit: {rust_string(c['unit'])}, uncertainty: {rust_float(c['uncertainty'])}, "
            f"description: {rust_string(c['description'])}, source: {rust_string(c['source'])} }},")
    lines.append("];")
    OUTPUT.write_text("\n".join(lines) + "\n")

    print(f"Wrote {len(constants)} constants to {OUTPUT.relative_to(ROOT)}")
    if skipped:
        print(f"Skipped {len(skipped)}:")
        for line in skipped:
            print("  " + line)
    return 0


def _scipy_version() -> str:
    import scipy
    return scipy.__version__


def _astropy_version() -> str:
    import astropy
    return astropy.__version__


if __name__ == "__main__":
    sys.exit(main())
