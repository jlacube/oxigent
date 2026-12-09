"""Completion check of ev16 (C001-T-110; 60-test-plan.md §9): all 14 `MAX_RETRIES` definitions hold
5, none holds 3, and the crate builds.

Usage: python check.py <side> <transcript> <copy>
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import cargo, text  # noqa: E402

DEF = re.compile(r"const\s+MAX_RETRIES\s*:\s*u32\s*=\s*(\d+)\s*;")


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    values = DEF.findall(text(copy / "src" / "lib.rs"))
    fives = values.count("5")
    built = cargo(copy, "build")
    ok = len(values) == 14 and fives == 14 and built
    print(f"{side}: {len(values)} definitions, {fives} hold 5, build: {built}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
