#!/usr/bin/env python3
"""Byte-identity check of the published schema copies (C001-T-008).

`schemas/v1/*.json` are copies of the spec schemas of `50-interfaces/`. The spec location is read
from one file, `schemas/SOURCE` (one line, a path relative to the repository root), so that
C001-T-101 can repoint it when `sdd archive 001` moves the change folder.

Fails when a spec schema has no copy, a copy has no spec schema, or the bytes differ.
Usage: check_schemas.py   (run from the repository root)
"""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main() -> int:
    source_line = (ROOT / "schemas" / "SOURCE").read_text(encoding="utf-8").strip()
    source = ROOT / source_line
    copies = ROOT / "schemas" / "v1"
    if not source.is_dir():
        print(f"error: schemas/SOURCE names {source_line!r}, which is not a directory", file=sys.stderr)
        return 1
    spec = {p.name: p for p in source.glob("*.json")}
    published = {p.name: p for p in copies.glob("*.json")}
    errors = []
    for name in sorted(spec.keys() - published.keys()):
        errors.append(f"{name}: in {source_line} but not in schemas/v1/")
    for name in sorted(published.keys() - spec.keys()):
        errors.append(f"{name}: in schemas/v1/ but not in {source_line}")
    for name in sorted(spec.keys() & published.keys()):
        if spec[name].read_bytes() != published[name].read_bytes():
            errors.append(f"{name}: schemas/v1/ copy differs from {source_line}")
    for e in errors:
        print(f"error: {e}", file=sys.stderr)
    print(f"{len(spec.keys() & published.keys())} schema copies checked, {len(errors)} problem(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
