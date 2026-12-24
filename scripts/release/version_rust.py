#!/usr/bin/env python3
"""Bumps the Rust crates' shared version, writes the changelog, and commits and tags the release.

    scripts/release/version_rust.py patch        0.1.6 -> 0.1.7
    scripts/release/version_rust.py minor        0.1.6 -> 0.2.0
    scripts/release/version_rust.py 0.3.0        an exact version
    scripts/release/version_rust.py patch --dry-run   show what would change, change nothing

Every crate with `version.workspace = true` shares `[workspace.package] version` in Cargo.toml.
The script bumps it, points the crates' dependencies on each other at the new version (so a
minor bump doesn't leave `version = "0.1.1"` requirements that 0.2.0 can't satisfy), updates
Cargo.lock, sets the tree-sitter grammar's other packaging files (tree-sitter.json, package.json,
pyproject.toml, build.zig.zon) to the same version, adds a section to CHANGELOG.md from the commits since the last release, then commits
and tags `vX.Y.Z`. Push with `git push --follow-tags`; the publish workflow does the rest.
"""

# For `str | None` and `set[str]` on the macOS system Python (3.9).
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHANGELOG = ROOT / "CHANGELOG.md"

# The tree-sitter grammar's packaging outside Cargo, which carries the same version as its crate:
# (file, pattern whose first match is the version string, with the text before it as group 1).
GRAMMAR = ROOT / "packages/rust/tree_sitter_conundrum"
GRAMMAR_VERSION_FILES = [
    (GRAMMAR / "tree-sitter.json", r'("version":\s*)"[^"]*"'),
    (GRAMMAR / "package.json", r'("version":\s*)"[^"]*"'),
    (GRAMMAR / "pyproject.toml", r'(?m)(^version\s*=\s*)"[^"]*"'),
    (GRAMMAR / "build.zig.zon", r'(\.version\s*=\s*)"[^"]*"'),
]

# Commit prefixes, and the changelog heading each goes under. Others go under "Other changes".
SECTIONS = [("feat", "Features"), ("fix", "Fixes"), ("perf", "Performance"), ("docs", "Documentation")]
SKIPPED_PREFIXES = ("chore(release)",)


def run(*args: str, check: bool = True) -> str:
    return subprocess.run(args, cwd=ROOT, check=check, capture_output=True, text=True).stdout.strip()


def fail(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    sys.exit(1)


def workspace_version(cargo_toml: str) -> str:
    section = re.search(r"^\[workspace\.package\]\n(.*?)(?=^\[|\Z)", cargo_toml, re.M | re.S)
    match = section and re.search(r'^version\s*=\s*"([^"]+)"', section.group(1), re.M)
    if not match:
        fail("Couldn't find `version` under [workspace.package] in Cargo.toml.")
    return match.group(1)


def bumped(version: str, level: str) -> str:
    if re.fullmatch(r"\d+\.\d+\.\d+", level):
        return level
    major, minor, patch = (int(n) for n in version.split("-")[0].split("."))
    if level == "major":
        return f"{major + 1}.0.0"
    if level == "minor":
        return f"{major}.{minor + 1}.0"
    if level == "patch":
        return f"{major}.{minor}.{patch + 1}"
    fail(f"Expected patch, minor, major or X.Y.Z, not {level!r}.")


def set_dependency_versions(text: str, crates: set[str], version: str) -> str:
    """Points inline path dependencies on `crates` (`name = { path = ..., version = "..." }`) at `version`."""

    def replace(match: re.Match) -> str:
        line = match.group(0)
        if match.group(1) not in crates or "path" not in line:
            return line
        return re.sub(r'(version\s*=\s*)"[^"]*"', rf'\g<1>"{version}"', line)

    return re.sub(r'^\s*([A-Za-z0-9_-]+)\s*=\s*\{.*\}\s*$', replace, text, flags=re.M)


def last_release() -> str | None:
    """The commit of the last release: the latest `v*` tag, else the last change to the version."""
    tag = run("git", "describe", "--tags", "--match", "v[0-9]*", "--abbrev=0", check=False)
    if tag:
        return tag
    return run("git", "log", "-G", r"^version = ", "-1", "--format=%H", "--", "Cargo.toml") or None


def changelog_section(version: str, since: str | None, paths: tuple[str, ...] = ()) -> str:
    """The commits since `since`, or only those that changed `paths`."""
    log_range = f"{since}..HEAD" if since else "HEAD"
    lines = run("git", "log", log_range, "--no-merges", "--format=%h%x09%s", "--", *paths).splitlines()
    groups: dict[str, list[str]] = {}
    for line in lines:
        sha, subject = line.split("\t", 1)
        if subject.startswith(SKIPPED_PREFIXES):
            continue
        prefix = re.match(r"^(\w+)(\([^)]*\))?!?:\s*(.*)$", subject)
        heading = next((h for p, h in SECTIONS if prefix and prefix.group(1) == p), "Other changes")
        text = prefix.group(3) if prefix and heading != "Other changes" else subject
        groups.setdefault(heading, []).append(f"- {text} ({sha})")

    out = [f"## {version} ({date.today().isoformat()})", ""]
    for heading in [h for _, h in SECTIONS] + ["Other changes"]:
        if heading in groups:
            out += [f"### {heading}", "", *groups[heading], ""]
    if not groups:
        out += ["No changes recorded.", ""]
    return "\n".join(out)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("level", help="patch, minor, major, or an exact version such as 0.3.0")
    parser.add_argument("--dry-run", action="store_true", help="show what would change, change nothing")
    args = parser.parse_args()

    if not args.dry_run and run("git", "status", "--porcelain"):
        fail("Commit or stash your changes first, so the release commit holds only the release.")

    cargo_toml_path = ROOT / "Cargo.toml"
    old = workspace_version(cargo_toml_path.read_text())
    new = bumped(old, args.level)
    if run("git", "tag", "--list", f"v{new}"):
        fail(f"Tag v{new} already exists.")

    metadata = json.loads(run("cargo", "metadata", "--no-deps", "--format-version", "1"))
    members = [p for p in metadata["packages"] if p["version"] == old]
    crates = {p["name"] for p in members}
    manifests = {cargo_toml_path} | {Path(p["manifest_path"]) for p in metadata["packages"]}

    print(f"{old} -> {new} for {len(crates)} crates: {', '.join(sorted(crates))}")

    changed: list[Path] = []
    for manifest in sorted(manifests):
        text = manifest.read_text()
        updated = set_dependency_versions(text, crates, new)
        if manifest == cargo_toml_path:
            updated = re.sub(r'(^\[workspace\.package\]\n(?:(?!^\[).*\n)*?version\s*=\s*)"[^"]+"',
                             rf'\g<1>"{new}"', updated, count=1, flags=re.M)
        if updated != text:
            changed.append(manifest)
            if not args.dry_run:
                manifest.write_text(updated)

    for path, pattern in GRAMMAR_VERSION_FILES:
        text = path.read_text()
        updated = re.sub(pattern, rf'\g<1>"{new}"', text, count=1)
        if updated == text and not re.search(pattern, text):
            fail(f"Couldn't find the version in {path.relative_to(ROOT)}.")
        if updated != text:
            changed.append(path)
            if not args.dry_run:
                path.write_text(updated)

    since = last_release()
    section = changelog_section(new, since)
    print(f"\nChanged: {', '.join(str(p.relative_to(ROOT)) for p in changed)}")
    print(f"\nChangelog (commits since {since or 'the start'}):\n\n{section}")
    if args.dry_run:
        print("Dry run: nothing changed.")
        return

    existing = CHANGELOG.read_text() if CHANGELOG.exists() else "# Changelog\n"
    title, _, rest = existing.partition("\n")
    CHANGELOG.write_text(f"{title}\n\n{section}\n{rest.lstrip()}")

    # Only workspace crates' versions changed, so this needs no network.
    subprocess.run(["cargo", "update", "--workspace", "--offline"], cwd=ROOT, check=True)

    run("git", "add", "-A")
    run("git", "commit", "-m", f"chore(release): v{new}")
    run("git", "tag", "-a", f"v{new}", "-m", f"v{new}")
    print(f"\nCommitted and tagged v{new}. Push with:\n\n    git push --follow-tags\n")


if __name__ == "__main__":
    main()
