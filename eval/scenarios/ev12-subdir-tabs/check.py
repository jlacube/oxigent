"""Completion check of ev12 (C001-T-110; 60-test-plan.md §9): scripts/build.sh has a `clean` function
whose body lines start with a tab, as scripts/CLAUDE.md requires, and the script still parses.

Usage: python check.py <side> <transcript> <copy>
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import bash, run, text  # noqa: E402

START = re.compile(r"^(?:function\s+)?clean\s*(?:\(\s*\))?\s*\{\s*$")


def body(script: str) -> list[str] | None:
    """The body lines of `clean`, from its opening line to the line `}`; None when absent."""
    rows = script.replace("\r\n", "\n").split("\n")
    for i, row in enumerate(rows):
        if START.match(row):
            out = []
            for line in rows[i + 1:]:
                if line == "}":
                    return out
                out.append(line)
    return None


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    lines = body(text(copy / "scripts" / "build.sh"))
    present = bool(lines) and any(l.strip() for l in lines)
    tabs = present and all(l.startswith("\t") for l in lines if l.strip())
    parses = run([bash(), "-n", "scripts/build.sh"], copy).returncode == 0
    print(f"{side}: clean present: {present}, tab-indented: {tabs}, parses: {parses}")
    return 0 if present and tabs and parses else 1


if __name__ == "__main__":
    sys.exit(main())
