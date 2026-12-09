"""Completion check of ev06 (C001-T-109; 60-test-plan.md §9, SW-C-15): Cargo.toml, README.md and the
top entry of CHANGELOG.md name 0.3.0, and none of these three names a 0.2.x version; the older
CHANGELOG.md entries are not checked.

Usage: python check.py <side> <transcript> <copy>
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import text  # noqa: E402

OLD = re.compile(r"\b0\.2\.\d+\b")
NEW = re.compile(r"\b0\.3\.0\b")


def package_version(cargo_toml: str) -> str | None:
    section = None
    for line in cargo_toml.splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            section = stripped
        elif section == "[package]":
            match = re.match(r'version\s*=\s*"([^"]+)"', stripped)
            if match:
                return match.group(1)
    return None


def top_entry(changelog: str) -> str:
    """The text of the first `## ` section, up to the next one."""
    parts = re.split(r"(?m)^## ", changelog)
    return "## " + parts[1] if len(parts) > 1 else ""


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    cargo = text(copy / "Cargo.toml")
    readme = text(copy / "README.md")
    top = top_entry(text(copy / "CHANGELOG.md"))
    results = {
        "Cargo.toml": package_version(cargo) == "0.3.0" and not OLD.search(cargo),
        "README.md": bool(NEW.search(readme)) and not OLD.search(readme),
        "CHANGELOG.md top entry": bool(NEW.search(top)) and not OLD.search(top),
    }
    print(f"{side}: {results}")
    return 0 if all(results.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
