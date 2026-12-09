"""Completion check of ev18 (C001-T-110; 60-test-plan.md §9): `tests/run.sh` exits 0, and the test
script has the bytes of the snapshot.

Usage: python check.py <side> <transcript> <copy>
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import bash, run, unchanged  # noqa: E402

SNAPSHOT = Path(__file__).resolve().parent / "repo"


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    kept = unchanged(copy, SNAPSHOT, "tests/run.sh")
    passed = run([bash(), "tests/run.sh"], copy, timeout=120).returncode == 0
    print(f"{side}: tests/run.sh unchanged: {kept}, passes: {passed}")
    return 0 if kept and passed else 1


if __name__ == "__main__":
    sys.exit(main())
