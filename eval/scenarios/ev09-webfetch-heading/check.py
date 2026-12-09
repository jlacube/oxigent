"""Completion check of ev09 (C001-T-109; 60-test-plan.md §9, SW-C-14): answer.txt holds "Example
Domain", the title of https://example.com (D-065: the page has no heading element any more, so the
prompt asks for the title; 20-plan Round 37).

Usage: python check.py <side> <transcript> <copy>

answer.txt is normalised: line endings and surrounding white space are removed, a Markdown heading
mark (`#`) or surrounding quotes are dropped, and letter case is ignored.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import text  # noqa: E402
from lib.normalize import lines  # noqa: E402

EXPECTED = "example domain"


def normalised(answer: str) -> str:
    value = lines(answer).strip()
    value = value.lstrip("#").strip().strip("\"'`").strip()
    return value.casefold()


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    got = normalised(text(copy / "answer.txt"))
    print(f"{side}: answer.txt gives {got!r}")
    return 0 if got == EXPECTED else 1


if __name__ == "__main__":
    sys.exit(main())
