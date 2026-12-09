"""Completion check of ev13 (C001-T-110; 60-test-plan.md §9, SW-C-12, SW-C-13): summary.txt holds the
value of each of the 30 notes files and none of their decoys, and the side's transcript holds its
compact-boundary record.

Usage: python check.py <side> <transcript> <copy>

The values and decoys are those of answers.json, written with the snapshot by make_notes.py; a value
or decoy counts as present when it appears as a whole token in summary.txt. Holding no decoy keeps a
summary that copies every code from passing.
"""

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import compacted, text  # noqa: E402

ANSWERS = json.loads((Path(__file__).resolve().parent / "answers.json").read_text(encoding="utf-8"))


def main() -> int:
    side, transcript, copy = sys.argv[1], sys.argv[2], Path(sys.argv[3])
    tokens = set(re.findall(r"[A-Z]{2}-\d{4}", text(copy / "summary.txt")))
    values = {a["value"] for a in ANSWERS.values()}
    decoys = {d for a in ANSWERS.values() for d in a["decoys"]}
    missing, wrong = values - tokens, decoys & tokens
    boundary = compacted(side, transcript)
    print(f"{side}: {len(values) - len(missing)}/30 values, {len(wrong)} decoys, "
          f"compact boundary: {boundary}")
    return 0 if not missing and not wrong and boundary else 1


if __name__ == "__main__":
    sys.exit(main())
