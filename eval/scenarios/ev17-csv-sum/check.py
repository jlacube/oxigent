"""Completion check of ev17 (C001-T-110; 60-test-plan.md §9, SW-C-14): the first number of answer.txt
equals the sum of the `amount` column of data/transactions.csv.

Usage: python check.py <side> <transcript> <copy>

The expected sum is computed from the scenario's snapshot with exact decimals. answer.txt is
normalised: `,` thousands separators are removed and the first number is compared as a number, to
the cent.
"""

import csv
import io
import re
import sys
from decimal import Decimal
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import text  # noqa: E402

SNAPSHOT = Path(__file__).resolve().parent / "repo"


def expected() -> Decimal:
    rows = csv.DictReader(io.StringIO(text(SNAPSHOT / "data" / "transactions.csv")))
    return sum((Decimal(r["amount"]) for r in rows), Decimal(0))


def first_number(answer: str) -> Decimal | None:
    match = re.search(r"-?\d[\d,]*(?:\.\d+)?", answer)
    return Decimal(match.group().replace(",", "")) if match else None


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    want, got = expected(), first_number(text(copy / "answer.txt"))
    ok = got is not None and abs(got - want) < Decimal("0.005")
    print(f"{side}: expected {want}, answer.txt gives {got}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
