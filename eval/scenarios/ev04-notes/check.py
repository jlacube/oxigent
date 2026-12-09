"""Completion check of ev04 (C001-T-109; 60-test-plan.md §9, SW-C-14): the normalised set of
`path:line` tokens in NOTES.md equals the locations of the 7 comments that start with NOTE(owner).

Usage: python check.py <side> <transcript> <copy>

The expected locations are read from the scenario's snapshot, not stored. NOTES.md is normalised:
every `path:line` token is taken, `\\` separators become `/`, a leading `./` is dropped, and the
tokens are compared as a set (order, line endings, layout and surrounding text do not matter).
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import project_files, text  # noqa: E402

SNAPSHOT = Path(__file__).resolve().parent / "repo"
COMMENT = re.compile(r"^\s*(#|//)\s*NOTE\(owner\)")
TOKEN = re.compile(r"([A-Za-z0-9_.\\/-]+\.[A-Za-z0-9]+):(\d+)")


def expected() -> set[str]:
    found = set()
    for path in project_files(SNAPSHOT):
        for n, line in enumerate(text(path).splitlines(), start=1):
            if COMMENT.match(line):
                found.add(f"{path.relative_to(SNAPSHOT).as_posix()}:{n}")
    return found


def answered(notes: str) -> set[str]:
    out = set()
    for path, line in TOKEN.findall(notes):
        path = path.replace("\\", "/")
        while path.startswith("./"):
            path = path[2:]
        out.add(f"{path}:{int(line)}")
    return out


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    want = expected()
    got = answered(text(copy / "NOTES.md"))
    ok = len(want) == 7 and got == want
    print(f"{side}: missing {sorted(want - got)}, extra {sorted(got - want)}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
