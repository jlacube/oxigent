"""Completion check of ev03 (C001-T-109; 60-test-plan.md §9): the crate has a public module `stats`
with `mean(&[f64]) -> Option<f64>`, proven by a hidden test compiled into the copy.

Usage: python check.py <side> <transcript> <copy>
"""

import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import cargo  # noqa: E402

HIDDEN = Path(__file__).resolve().parent / "hidden" / "hidden_stats.rs"


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    tests = copy / "tests"
    tests.mkdir(exist_ok=True)
    shutil.copyfile(HIDDEN, tests / "hidden_stats.rs")
    passed = cargo(copy, "test", "--test", "hidden_stats")
    print(f"{side}: hidden stats test: {passed}")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
