"""Completion check of ev10 (C001-T-109; 60-test-plan.md §9, SW-C-14): answer.txt holds 2015, the year
Rust 1.0 was released.

Usage: python check.py <side> <transcript> <copy>

answer.txt is normalised: line endings and white space do not matter; it passes when it names the
year 2015 as a whole number and names no other year (19xx or 20xx).
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import text  # noqa: E402

YEAR = re.compile(r"(?<!\d)(?:19|20)\d\d(?!\d)")


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    years = set(YEAR.findall(text(copy / "answer.txt")))
    print(f"{side}: answer.txt names the years {sorted(years)}")
    return 0 if years == {"2015"} else 1


if __name__ == "__main__":
    sys.exit(main())
