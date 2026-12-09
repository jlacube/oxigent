"""Completion check of ev01 (C001-T-109; 60-test-plan.md §9): `load_cfg` is renamed to
`load_config` everywhere and the crate builds.

Usage: python check.py <side> <transcript> <copy>
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import cargo, project_files, text, words  # noqa: E402


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    left = [str(p.relative_to(copy)) for p in project_files(copy) if words(text(p), "load_cfg")]
    renamed = words(text(copy / "src" / "config.rs"), "load_config") > 0
    built = cargo(copy, "build")
    ok = not left and renamed and built
    print(f"{side}: load_cfg left in {left}, load_config defined: {renamed}, build: {built}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
