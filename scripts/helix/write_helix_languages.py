#!/usr/bin/env python3
"""Writes the Conundrum + Rhai config into a Helix languages.toml, between marker comments.

    write_helix_languages.py <languages.toml> <conundrum repo root>

Re-running replaces the marked block. If the file already configures `conundrum` or `rhai`
outside the block, nothing is written: Helix would see two definitions.
"""
import re
import sys
from pathlib import Path

BEGIN = "# >>> conundrum: written by `just install-helix` in the conundrum repo; edits here are replaced >>>"
END = "# <<< conundrum <<<"


def block(root: str) -> str:
    return f"""{BEGIN}
[[language]]
name = "conundrum"
scope = "source.cdrm"
injection-regex = "^(conundrum|cdrm)$"
file-types = ["cdrm", "conundrum"]
roots = []
grammar = "conundrum"
language-servers = ["conundrum-lsp"]
soft-wrap = {{ enable = true }}
indent = {{ tab-width = 2, unit = "  " }}

[[grammar]]
name = "conundrum"
source = {{ path = "{root}/packages/rust/tree_sitter_conundrum" }}

[language-server.conundrum-lsp]
command = "conundrum-lsp"

# Rhai: <Logic> blocks and `{{(x) => …}}` properties are injected as Rhai.
[[language]]
name = "rhai"
scope = "source.rhai"
injection-regex = "^rhai$"
file-types = ["rhai"]
comment-token = "//"
grammar = "rhai"
indent = {{ tab-width = 4, unit = "    " }}

[[grammar]]
name = "rhai"
source = {{ path = "{root}/packages/rust/vendor/tree-sitter-rhai" }}
{END}
"""


def main() -> int:
    path, root = Path(sys.argv[1]), sys.argv[2].rstrip("/")
    text = path.read_text() if path.exists() else ""
    new_block = block(root)

    start, end = text.find(BEGIN), text.find(END)
    if start != -1 and end != -1:
        end += len(END)
        if end < len(text) and text[end] == "\n":
            end += 1
        text = text[:start] + new_block + text[end:]
    else:
        existing = re.findall(r'^\s*name\s*=\s*"(conundrum|rhai)"', text, re.M)
        if existing:
            print(
                f"error: {path} already configures {', '.join(sorted(set(existing)))} outside the "
                "managed block. Remove those [[language]]/[[grammar]] entries and run this again.",
                file=sys.stderr,
            )
            return 1
        text = (text.rstrip("\n") + "\n\n" if text.strip() else "") + new_block

    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    print(f"    wrote the conundrum block in {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
