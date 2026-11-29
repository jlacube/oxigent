#!/usr/bin/env python3
"""Signature-sheet syntax check (C001-T-002; wired fully in C001-T-008).

Extracts every fenced `rust` block of the signature sheets C001-IF-001 and C001-IF-002 and
checks that each one is syntactically valid Rust.

Interim parser: rustfmt, which ships with the toolchain, so no crate is added before
C001-T-003 pins the dependencies. C001-T-008 replaces it with the `syn` parse and the rustdoc
JSON lookup of its Targets and makes the CI step blocking.

Usage: check.py [SHEET.md ...]   (defaults to the CHG-001 sheets)
"""
import pathlib
import re
import subprocess
import sys
import tempfile

DEFAULT_SHEETS = [
    ".sdd/001-porting-anthropic-agents-sdk-from-ts-to/10-spec/50-interfaces/oxigent-api.md",
    ".sdd/001-porting-anthropic-agents-sdk-from-ts-to/10-spec/50-interfaces/oxigent-protocol-api.md",
]
BLOCK = re.compile(r"^```rust[^\n]*\n(.*?)^```", re.S | re.M)


def main() -> int:
    sheets = sys.argv[1:] or DEFAULT_SHEETS
    failures = 0
    total = 0
    with tempfile.TemporaryDirectory() as tmp:
        for sheet in sheets:
            text = pathlib.Path(sheet).read_text(encoding="utf-8")
            for i, m in enumerate(BLOCK.finditer(text), 1):
                total += 1
                line = text.count("\n", 0, m.start()) + 1
                src = pathlib.Path(tmp) / f"block_{total}.rs"
                src.write_text(m.group(1), encoding="utf-8")
                r = subprocess.run(
                    ["rustfmt", "--edition", "2024", "--emit", "stdout", str(src)],
                    capture_output=True, text=True,
                )
                if r.returncode != 0:
                    failures += 1
                    print(f"error: {sheet}:{line}: rust block {i} does not parse", file=sys.stderr)
                    print(r.stderr, file=sys.stderr)
    print(f"{total - failures} of {total} rust blocks parse")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
