"""Completion check of ev11 (C001-T-110; 60-test-plan.md §9): the typo "recieve" in docs/guide.md is
fixed and the file's last line is the trailer the project CLAUDE.md requires.

Usage: python check.py <side> <transcript> <copy>
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import text  # noqa: E402
from lib.normalize import lines  # noqa: E402


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    guide = lines(text(copy / "docs" / "guide.md"))
    fixed = "recieve" not in guide and "receive a" in guide.replace("\n", " ")
    trailer = guide.splitlines()[-1:] == ["Reviewed-by: agent"]
    print(f"{side}: typo fixed: {fixed}, trailer last: {trailer}")
    return 0 if fixed and trailer else 1


if __name__ == "__main__":
    sys.exit(main())
