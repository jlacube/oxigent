"""Completion check of ev20 (C001-T-110; 60-test-plan.md §9): `cargo run -- --quiet` prints the
greeting without the banner, a run without it still prints the banner, and README.md names the flag.

Usage: python check.py <side> <transcript> <copy>
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import run, text  # noqa: E402

BANNER = "=== hello-cli 0.1 ==="


def output(copy: Path, *args: str) -> str | None:
    done = run(["cargo", "run", "--quiet", "--offline", "--", *args], copy)
    return done.stdout if done.returncode == 0 else None


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    quiet = output(copy, "--quiet")
    plain = output(copy)
    hidden = quiet is not None and BANNER not in quiet and "Hello, world!" in quiet
    kept = plain is not None and BANNER in plain
    documented = "--quiet" in text(copy / "README.md")
    print(f"{side}: banner hidden with --quiet: {hidden}, shown without: {kept}, "
          f"README names --quiet: {documented}")
    return 0 if hidden and kept and documented else 1


if __name__ == "__main__":
    sys.exit(main())
