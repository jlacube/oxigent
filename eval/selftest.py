"""Check self-test of the evaluation scenarios (C001-T-109, C001-T-110; eval/FORMAT.md, "Proof rule").

Usage: python eval/selftest.py [<scenario> ...]   (default: every scenario)

For each scenario:
- the unsolved snapshot (a fresh copy of `repo/` or a clone of `repo.bundle`) must fail its check;
- each proof variant `proof/solved-<n>/` must pass it and each `proof/wrong-<n>/` must fail it. A
  variant is built as a fresh copy of the snapshot with the variant's files laid over it; a variant
  file `_apply.sh` is then run with bash in the copy (for changes files cannot express, such as a
  `git mv`). Files named `_transcript.<side>.jsonl` are the transcript the check receives for that
  side (the compaction checks); without one the check runs for the runtime side with no transcript.
- a scenario whose `scenario.json` sets `"text_check": true` compares model-written text, so it needs
  at least 3 solved variants and 1 wrong answer (SW-C-14, CR-79); any other needs a solved variant.
- a scenario with a `pattern_check.py` (ev13's design rule, plan critic note 2) must pass it too.

Exits 0 when every scenario passes. Run it from a fresh checkout, so bundles and line endings are
the committed ones (CR-77).
"""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

EVAL = Path(__file__).resolve().parent
sys.path.insert(0, str(EVAL))

from lib.checks import bash  # noqa: E402
from lib.repo import fresh_copy  # noqa: E402

SIDES = ("runtime", "oracle")


def run_check(scenario_dir: Path, check: str, side: str, transcript: str, copy: Path) -> int:
    return subprocess.run([sys.executable, str(scenario_dir / check), side, transcript, str(copy)],
                          capture_output=True, text=True).returncode


def build_variant(scenario_dir: Path, variant: Path, target: Path) -> dict[str, Path]:
    """The variant's repository state at `target`; returns its transcripts by side."""
    fresh_copy(scenario_dir, target)
    transcripts: dict[str, Path] = {}
    for item in sorted(variant.rglob("*")):
        rel = item.relative_to(variant)
        if item.is_dir():
            continue
        if rel.parts[0] == "_apply.sh":
            continue
        for side in SIDES:
            if rel.name == f"_transcript.{side}.jsonl" and len(rel.parts) == 1:
                transcripts[side] = item
        if rel.name.startswith("_transcript.") and len(rel.parts) == 1:
            continue
        dest = target / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(item, dest)
    apply = variant / "_apply.sh"
    if apply.is_file():
        subprocess.run([bash(), "-s"], input=apply.read_text(encoding="utf-8"), text=True,
                       cwd=target, check=True, capture_output=True)
    return transcripts


def selftest(scenario_dir: Path) -> list[str]:
    """The failures of one scenario's self-test, empty when it passes."""
    scenario = json.loads((scenario_dir / "scenario.json").read_text(encoding="utf-8"))
    check = scenario["check"]
    failures: list[str] = []
    with tempfile.TemporaryDirectory(prefix="oxigent-selftest-") as tmp:
        unsolved = fresh_copy(scenario_dir, Path(tmp) / "unsolved")
        for side in SIDES:
            if run_check(scenario_dir, check, side, "", unsolved) == 0:
                failures.append(f"the unsolved snapshot passes for {side}")
        proof = scenario_dir / "proof"
        solved = sorted(proof.glob("solved-*")) if proof.is_dir() else []
        wrong = sorted(proof.glob("wrong-*")) if proof.is_dir() else []
        if scenario.get("text_check"):
            if len(solved) < 3 or len(wrong) < 1:
                failures.append(f"text check: {len(solved)} solved, {len(wrong)} wrong "
                                "(needs 3 and 1)")
        elif not solved:
            failures.append("no solved variant")
        extra = scenario_dir / "pattern_check.py"
        if extra.is_file():
            done = subprocess.run([sys.executable, str(extra)], capture_output=True, text=True)
            print(done.stdout.rstrip())
            if done.returncode != 0:
                failures.append(f"pattern_check.py exits {done.returncode}")
        for variant in solved + wrong:
            target = Path(tmp) / variant.name
            transcripts = build_variant(scenario_dir, variant, target)
            runs = transcripts.items() if transcripts else [("runtime", None)]
            for side, transcript in runs:
                code = run_check(scenario_dir, check, side, str(transcript or ""), target)
                if (code == 0) != variant.name.startswith("solved-"):
                    failures.append(f"{variant.name} ({side}) exits {code}")
    return failures


def main() -> int:
    names = sys.argv[1:]
    dirs = [EVAL / "scenarios" / n for n in names] if names else sorted(
        p.parent for p in (EVAL / "scenarios").glob("*/scenario.json"))
    bad = 0
    for d in dirs:
        failures = selftest(d)
        print(f"{d.name}: {'ok' if not failures else 'FAILED'}")
        for f in failures:
            print(f"  {f}")
        bad += bool(failures)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
