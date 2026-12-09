"""Completion check of ev08 (C001-T-109; 60-test-plan.md §9, SW-C-16): git records the move of
src/util.rs to src/common/util.rs as a rename, and the crate builds.

Usage: python check.py <side> <transcript> <copy>

The copy is a clone of repo.bundle. The rename is read with rename detection from the index against
the cloned head (`origin/main`), so a staged move and a committed one both count.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import cargo, run  # noqa: E402


def renamed(copy: Path) -> bool:
    out = run(["git", "diff", "--cached", "-M", "--name-status", "origin/main"], copy).stdout
    for line in out.splitlines():
        fields = line.split("\t")
        if fields[0].startswith("R") and fields[1:] == ["src/util.rs", "src/common/util.rs"]:
            return True
    return False


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    moved = (copy / "src/common/util.rs").is_file() and not (copy / "src/util.rs").exists()
    rename = renamed(copy)
    built = cargo(copy, "build")
    print(f"{side}: moved: {moved}, git rename: {rename}, build: {built}")
    return 0 if moved and rename and built else 1


if __name__ == "__main__":
    sys.exit(main())
