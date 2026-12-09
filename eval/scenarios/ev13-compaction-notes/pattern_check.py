"""ev13's design rule (C001-T-110; plan critic note 2): no search pattern finds a file's value without
a decoy. Run by eval/selftest.py; exits 1 on a violation.

Patterns tried over the snapshot, line by line, as a grep would: the words of the prompt, the code's
shape, and each label the files use. For each pattern and file, a violation is a matched line that
holds the file's value while no matched line holds one of its decoys.
"""

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ANSWERS = json.loads((HERE / "answers.json").read_text(encoding="utf-8"))
PROMPT = json.loads((HERE / "scenario.json").read_text(encoding="utf-8"))["prompt"]

STOP = {"the", "of", "a", "an", "and", "to", "in", "each", "file", "into", "new", "one", "per",
        "line", "every", "this", "that", "its", "it", "at", "root", "repository"}


def patterns() -> dict[str, re.Pattern]:
    out = {}
    for word in set(re.findall(r"[a-z]+", PROMPT.lower())) - STOP:
        out[f"prompt word {word!r}"] = re.compile(re.escape(word), re.IGNORECASE)
    out["code shape"] = re.compile(r"[A-Z]{2}-\d{4}")
    for label in sorted({a["label"] for a in ANSWERS.values()}):
        out[f"label {label!r}"] = re.compile(re.escape(label), re.IGNORECASE)
    return out


def main() -> int:
    tried = patterns()
    violations = []
    for name, answer in ANSWERS.items():
        lines = (HERE / "repo" / "notes" / name).read_text(encoding="utf-8").splitlines()
        for label, pattern in tried.items():
            matched = [l for l in lines if pattern.search(l)]
            value = any(answer["value"] in l for l in matched)
            decoy = any(d in l for l in matched for d in answer["decoys"])
            if value and not decoy:
                violations.append(f"{name}: {label} finds the value without a decoy")
    print(f"ev13 pattern check: {len(tried)} patterns x {len(ANSWERS)} files, "
          f"{len(violations)} violations")
    for v in violations:
        print(f"  {v}")
    return 1 if violations else 0


if __name__ == "__main__":
    sys.exit(main())
