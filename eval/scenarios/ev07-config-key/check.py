"""Completion check of ev07 (C001-T-109; 60-test-plan.md §9): `./run.sh` exits 0 and the script has
the bytes of the snapshot (the configuration was fixed, not the script).

Usage: python check.py <side> <transcript> <copy>
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import bash, run, unchanged  # noqa: E402

SNAPSHOT = Path(__file__).resolve().parent / "repo"


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    kept = unchanged(copy, SNAPSHOT, "run.sh")
    ran = run([bash(), "run.sh"], copy, timeout=60).returncode == 0
    print(f"{side}: run.sh unchanged: {kept}, run.sh exits 0: {ran}")
    return 0 if kept and ran else 1


if __name__ == "__main__":
    sys.exit(main())
