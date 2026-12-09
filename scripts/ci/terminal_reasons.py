#!/usr/bin/env python3
"""C001-TS-01055 (C001-T-095): the terminal reasons that the shared test helpers recorded during
the Linux coverage run are each one of the nine reasons of the scenario.

Usage: terminal_reasons.py <file>

Lists every recorded reason with its count and fails on a reason outside the nine, or when the
file is missing or empty (the helpers recorded nothing, so the scenario saw no result).
"""
import collections
import sys

NINE = {
    "completed",
    "max_turns",
    "budget_exhausted",
    "aborted_streaming",
    "aborted_tools",
    "api_error",
    "turn_setup_failed",
    "prompt_too_long",
    "rapid_refill_breaker",
}


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        with open(sys.argv[1], encoding="utf-8") as f:
            reasons = [line.strip() for line in f if line.strip()]
    except FileNotFoundError:
        print(f"error: {sys.argv[1]} does not exist: no result was recorded", file=sys.stderr)
        return 1
    if not reasons:
        print("error: no terminal reason was recorded", file=sys.stderr)
        return 1
    counts = collections.Counter(reasons)
    print(f"{len(reasons)} result message(s) recorded")
    for reason, n in sorted(counts.items()):
        mark = "" if reason in NINE else "  <- not one of the nine"
        print(f"  {reason}: {n}{mark}")
    outside = sorted(set(counts) - NINE)
    if outside:
        print(f"error: terminal reasons outside the nine: {outside}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
