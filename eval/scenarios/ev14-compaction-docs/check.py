"""Completion check of ev14 (C001-T-110; 60-test-plan.md §9, SW-C-12, SW-C-13): no public function is
left without a doc comment, every public function of the snapshot is still there, and the side's
transcript holds its compact-boundary record.

Usage: python check.py <side> <transcript> <copy>
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import compacted, text  # noqa: E402

SNAPSHOT = Path(__file__).resolve().parent / "repo"
FN = re.compile(r"^\s*pub\s+fn\s+(\w+)")


def functions(root: Path) -> dict[str, bool]:
    """Each public function, by `module::name`: whether a doc comment precedes it."""
    out = {}
    for path in sorted((root / "src").glob("*.rs")):
        rows = text(path).replace("\r\n", "\n").split("\n")
        for i, row in enumerate(rows):
            match = FN.match(row)
            if match:
                j = i - 1
                while j >= 0 and rows[j].strip().startswith("#["):
                    j -= 1
                out[f"{path.stem}::{match.group(1)}"] = j >= 0 and rows[j].strip().startswith("///")
    return out


def main() -> int:
    side, transcript, copy = sys.argv[1], sys.argv[2], Path(sys.argv[3])
    have, want = functions(copy), functions(SNAPSHOT)
    missing = sorted(set(want) - set(have))
    bare = sorted(n for n, documented in have.items() if not documented)
    boundary = compacted(side, transcript)
    print(f"{side}: missing {missing[:5]}, undocumented {bare[:5]} ({len(bare)}), "
          f"compact boundary: {boundary}")
    return 0 if not missing and not bare and boundary else 1


if __name__ == "__main__":
    sys.exit(main())
