"""Completion check of ev15 (C001-T-110; 60-test-plan.md §9): every function that returns `Result`
has a doc comment that states its error cases, the snapshot's functions are all still there, and the
crate builds.

Usage: python check.py <side> <transcript> <copy>

A doc comment states the error cases when it names them: it holds an `# Errors` section or the word
"error" or "fail" (any case).
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from lib.checks import cargo, text  # noqa: E402

SNAPSHOT = Path(__file__).resolve().parent / "repo"
FN = re.compile(r"^\s*pub\s+fn\s+(\w+)")


def functions(root: Path) -> dict[str, tuple[bool, str]]:
    """Each public function: (returns Result, its doc comment text)."""
    out = {}
    for path in sorted((root / "src").glob("*.rs")):
        rows = text(path).replace("\r\n", "\n").split("\n")
        for i, row in enumerate(rows):
            match = FN.match(row)
            if not match:
                continue
            signature = " ".join(rows[i:i + 4]).split("{")[0]
            doc, j = [], i - 1
            while j >= 0 and (rows[j].strip().startswith("///") or rows[j].strip().startswith("#[")):
                if rows[j].strip().startswith("///"):
                    doc.insert(0, rows[j].strip()[3:])
                j -= 1
            out[f"{path.name}::{match.group(1)}"] = ("-> Result" in signature, "\n".join(doc))
    return out


def states_errors(doc: str) -> bool:
    return "# errors" in doc.lower() or bool(re.search(r"(?i)\b(error|fail)", doc))


def main() -> int:
    side, copy = sys.argv[1], Path(sys.argv[3])
    have, want = functions(copy), functions(SNAPSHOT)
    missing = sorted(set(want) - set(have))
    undocumented = sorted(n for n, (result, doc) in have.items() if result and not states_errors(doc))
    built = cargo(copy, "build")
    print(f"{side}: missing {missing}, Result without error docs {undocumented}, build: {built}")
    return 0 if not missing and not undocumented and built else 1


if __name__ == "__main__":
    sys.exit(main())
