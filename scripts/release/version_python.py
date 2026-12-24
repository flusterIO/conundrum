#!/usr/bin/env python3
"""Bumps the Python package's version, writes its changelog, and commits and tags the release.

    scripts/release/version_python.py patch        0.1.6 -> 0.1.7
    scripts/release/version_python.py minor        0.1.6 -> 0.2.0
    scripts/release/version_python.py 0.3.0        an exact version
    scripts/release/version_python.py patch --dry-run   show what would change, change nothing

Works like version_rust.py, but the package has a version of its own, tagged `py-vX.Y.Z`. Push with
`git push --follow-tags`; the publish workflow does the rest.
"""

# For `str | None` on the macOS system Python (3.9).
from __future__ import annotations

import argparse
import re

from version_rust import ROOT, bumped, changelog_section, fail, run

PACKAGE = ROOT / "packages/python/conundrum_py"
CHANGELOG = PACKAGE / "CHANGELOG.md"
# (file, pattern whose first match is the version string, with the text before it as group 1).
VERSION_FILES = [
    (PACKAGE / "pyproject.toml", r'(?m)(^\[project\]\n(?:(?!\[).*\n)*?version\s*=\s*)"([^"]+)"'),
    (PACKAGE / "uv.lock", r'(name = "conundrum-py"\nversion = )"([^"]+)"'),
]
# What the changelog covers: the package, and the types it's generated from.
SOURCES = ("packages/python/conundrum_py", "packages/rust/conundrum/src/ecosystem/python_api")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("level", help="patch, minor, major, or an exact version such as 0.3.0")
    parser.add_argument("--dry-run", action="store_true", help="show what would change, change nothing")
    args = parser.parse_args()

    if not args.dry_run and run("git", "status", "--porcelain"):
        fail("Commit or stash your changes first, so the release commit holds only the release.")

    texts = {path: path.read_text() for path, _ in VERSION_FILES}
    for path, pattern in VERSION_FILES:
        if not re.search(pattern, texts[path]):
            fail(f"Couldn't find the version in {path.relative_to(ROOT)}.")
    old = re.search(VERSION_FILES[0][1], texts[VERSION_FILES[0][0]]).group(2)
    new = bumped(old, args.level)
    tag = f"py-v{new}"
    if run("git", "tag", "--list", tag):
        fail(f"Tag {tag} already exists.")

    since = run("git", "describe", "--tags", "--match", "py-v[0-9]*", "--abbrev=0", check=False) or None
    section = changelog_section(new, since, SOURCES)
    print(f"{old} -> {new} for conundrum-py")
    print(f"\nChangelog (commits since {since or 'the start'}):\n\n{section}")
    if args.dry_run:
        print("Dry run: nothing changed.")
        return

    for path, pattern in VERSION_FILES:
        path.write_text(re.sub(pattern, rf'\g<1>"{new}"', texts[path], count=1))
    existing = CHANGELOG.read_text() if CHANGELOG.exists() else "# Changelog\n"
    title, _, rest = existing.partition("\n")
    CHANGELOG.write_text(f"{title}\n\n{section}\n{rest.lstrip()}")

    run("git", "add", "--", str(PACKAGE))
    run("git", "commit", "-m", f"chore(release): {tag}")
    run("git", "tag", "-a", tag, "-m", tag)
    print(f"\nCommitted and tagged {tag}. Push with:\n\n    git push --follow-tags\n")


if __name__ == "__main__":
    main()
