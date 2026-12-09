"""Completion check of ev05 (C001-T-109; 60-test-plan.md §9, SW-C-14): the first number of
answer.txt equals the number of ERROR lines of the newest log.

Usage: python check.py <side> <transcript> <copy>

The newest log is the one with the latest date in its name (`logs/app-YYYY-MM-DD.log`); its ERROR
lines are those whose level field is ERROR. Both are read from the scenario's snapshot. answer.txt
is normalised: `,` thousands separators are removed and the first number is compared as a number.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import text  # noqa: E402

SNAPSHOT = Path(__file__).resolve().parent / "repo"


def expected() -> int:
    newest = sorted((SNAPSHOT / "logs").glob("app-*.log"))[-1]
    return sum(1 for line in text(newest).splitlines() if line.split()[1:2] == ["ERROR"])


def first_number(answer: str) -> float | None:
    match = re.search(r"-?\d[\d,]*(?:\.\d+)?", answer)
    return float(match.group().replace(",", "")) if match else None


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    want, got = expected(), first_number(text(copy / "answer.txt"))
    print(f"{side}: expected {want}, answer.txt gives {got}")
    return 0 if got == want else 1


if __name__ == "__main__":
    sys.exit(main())
