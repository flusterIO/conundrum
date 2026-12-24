#!/usr/bin/env python3
"""Bumps the Rust crates and the Python package: version_rust.py, then version_python.py.

    scripts/release/version_all.py patch
    scripts/release/version_all.py minor --dry-run

Each keeps its own version, commit and tag, so an exact version such as 0.3.0 gives both the same
one. Both are tried with --dry-run first, so a problem with either stops this before anything changes.
"""

# For `str | None` on the macOS system Python (3.9).
from __future__ import annotations

import argparse
import subprocess
import sys

from version_rust import ROOT, fail, run

SCRIPTS = ["version_rust.py", "version_python.py"]


def bump(script: str, *args: str) -> None:
    command = [sys.executable, str(ROOT / "scripts/release" / script), *args]
    if subprocess.run(command, cwd=ROOT).returncode:
        fail(f"{script} failed; see above.")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("level", help="patch, minor, major, or an exact version such as 0.3.0")
    parser.add_argument("--dry-run", action="store_true", help="show what would change, change nothing")
    args = parser.parse_args()

    if not args.dry_run and run("git", "status", "--porcelain"):
        fail("Commit or stash your changes first, so the release commits hold only the release.")
    for script in SCRIPTS:
        bump(script, args.level, "--dry-run")
    if not args.dry_run:
        for script in SCRIPTS:
            bump(script, args.level)


if __name__ == "__main__":
    main()
