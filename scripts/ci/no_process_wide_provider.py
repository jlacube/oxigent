#!/usr/bin/env python3
"""No workspace crate installs a process-wide rustls CryptoProvider (C001-NFR-004 method (b),
C001-CON-19, C001-T-011).

Searches every Rust source under crates/ for the rustls calls that install or lazily set the
process default: `install_default` and `get_default_or_install_from_crate_features`. Comment lines
are ignored. Exit 1 with the matches when one is found.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
PATTERN = re.compile(r"\b(install_default|get_default_or_install_from_crate_features)\b")


def main() -> int:
    hits = []
    files = sorted((ROOT / "crates").rglob("*.rs"))
    for path in files:
        for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            code = line.split("//", 1)[0]
            if PATTERN.search(code):
                hits.append(f"{path.relative_to(ROOT)}:{n}: {line.strip()}")
    for h in hits:
        print(f"error: process-wide CryptoProvider installed: {h}", file=sys.stderr)
    print(f"{len(files)} Rust sources searched, {len(hits)} process-wide provider installation(s)")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
