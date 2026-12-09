"""Completion check of ev00-selftest (C001-T-097): done.txt holds the greeting of hello.txt.

Usage: python check.py <side> <transcript> <copy>

Exits 0 when the run completed the task. The comparison of model-written text uses the
normalisation helpers (line endings, trailing white space, letter case: the scenario accepts any
case), and is proven by the variants in proof/ (eval/FORMAT.md, "Proof rule").
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.normalize import same  # noqa: E402

EXPECTED = "Bonjour"


def completed(copy: Path) -> bool:
    done = copy / "done.txt"
    return done.is_file() and same(done.read_text(encoding="utf-8", errors="replace"), EXPECTED,
                                   case=True)


def main() -> int:
    side, _transcript, copy = sys.argv[1], sys.argv[2], Path(sys.argv[3])
    ok = completed(copy)
    print(f"{side}: done.txt {'holds' if ok else 'does not hold'} the greeting")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
