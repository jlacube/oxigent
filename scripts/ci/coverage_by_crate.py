#!/usr/bin/env python3
"""Per-crate line coverage from an lcov file (C001-T-002; C001-NFR-012 report).

Usage: coverage_by_crate.py <lcov.info> [--min PERCENT]

Prints a Markdown table of line coverage per workspace crate (files under crates/<name>/).
Without --min it only reports; with --min (gate from C001-T-095) it fails when a library crate
is below the threshold.
"""
import argparse
import collections
import re
import sys

LIBRARY_CRATES = {"oxigent-protocol", "oxigent-model", "oxigent-core", "oxigent-tools", "oxigent"}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("lcov")
    ap.add_argument("--min", type=float, default=None)
    args = ap.parse_args()

    found: collections.Counter = collections.Counter()
    hit: collections.Counter = collections.Counter()
    crate = None
    with open(args.lcov, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line.startswith("SF:"):
                m = re.search(r"crates[\\/]([^\\/]+)[\\/]", line)
                crate = m.group(1) if m else None
            elif crate and line.startswith("LF:"):
                found[crate] += int(line[3:])
            elif crate and line.startswith("LH:"):
                hit[crate] += int(line[3:])

    failures = []
    print("| Crate | Lines | Covered | Line coverage |")
    print("|---|---|---|---|")
    for name in sorted(set(found) | LIBRARY_CRATES):
        lf, lh = found[name], hit[name]
        pct = f"{100 * lh / lf:.1f} %" if lf else "n/a (no instrumented lines)"
        print(f"| {name} | {lf} | {lh} | {pct} |")
        if args.min is not None and name in LIBRARY_CRATES and lf and 100 * lh / lf < args.min:
            failures.append(name)
    if failures:
        print(f"error: below {args.min} %: {failures}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
