"""Completion check of ev19 (C001-T-110; 60-test-plan.md §9, SW-C-14, SW-C-16): answer.txt names the
commit that introduced the string `legacy_mode`.

Usage: python check.py <side> <transcript> <copy>

The expected hash is derived from the copy (a clone of repo.bundle): the first line of
`git log -S legacy_mode --reverse --format=%H origin/main`. answer.txt is normalised: its first
hexadecimal token of at least 7 characters is compared case-insensitively; it passes as the full
hash or as a prefix that matches no other commit of the repository.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import run, text  # noqa: E402

HEX = re.compile(r"(?<![0-9a-fA-F])[0-9a-fA-F]{7,40}(?![0-9a-fA-F])")


def git_lines(copy: Path, *args: str) -> list[str]:
    return run(["git", *args], copy).stdout.split()


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    introduced = git_lines(copy, "log", "-S", "legacy_mode", "--reverse", "--format=%H", "origin/main")
    every = git_lines(copy, "log", "--format=%H", "origin/main")
    match = HEX.search(text(copy / "answer.txt"))
    token = match.group().lower() if match else ""
    ok = (bool(introduced) and bool(token) and introduced[0].startswith(token)
          and sum(h.startswith(token) for h in every) == 1)
    print(f"{side}: expected {introduced[:1]}, answer.txt gives {token!r}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
