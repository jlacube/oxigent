"""Self-tests of the evaluation harness (C001-T-097); no API call.

Run: python -m unittest discover -s eval/tests -v
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
EVAL = HERE.parent
# eval/ first: oracle/ has a runner module too.
sys.path.insert(0, str(EVAL.parent / "oracle"))
sys.path.insert(0, str(EVAL))

import budget  # noqa: E402
import runner  # noqa: E402
from lib import normalize  # noqa: E402


class NormaliseTest(unittest.TestCase):
    def test_line_endings_and_trailing_white_space(self) -> None:
        self.assertEqual(normalize.lines("a  \r\nb\t\r\n\n"), "a\nb")

    def test_case_only_when_asked(self) -> None:
        self.assertTrue(normalize.same("Bonjour", "BONJOUR", case=True))
        self.assertFalse(normalize.same("Bonjour", "BONJOUR"))

    def test_number_formats(self) -> None:
        self.assertEqual(normalize.normalise("1,000 and 3.0", numbers=True), "1000 and 3")


class ProofTest(unittest.TestCase):
    """The proof rule (eval/FORMAT.md): every check that compares model-written text passes each
    solved variant in proof/ and fails each wrong answer."""

    def test_every_check_passes_its_solved_variants_and_fails_its_wrong_answers(self) -> None:
        checked = 0
        for proof in sorted((EVAL / "scenarios").glob("*/proof")):
            scenario = json.loads((proof.parent / "scenario.json").read_text(encoding="utf-8"))
            solved = sorted(proof.glob("solved-*"))
            wrong = sorted(proof.glob("wrong-*"))
            self.assertGreaterEqual(len(solved), 3, proof)
            self.assertGreaterEqual(len(wrong), 1, proof)
            for variant in solved + wrong:
                code = subprocess.run([sys.executable, str(proof.parent / scenario["check"]),
                                       "runtime", "", str(variant)], capture_output=True).returncode
                self.assertEqual(code == 0, variant.name.startswith("solved-"), variant)
                checked += 1
        self.assertGreaterEqual(checked, 4)


class MajorityTest(unittest.TestCase):
    def test_two_of_three(self) -> None:
        self.assertTrue(runner.majority([True, False, True]))
        self.assertFalse(runner.majority([True, False, False]))


class CeilingTest(unittest.TestCase):
    def test_a_dry_run_just_below_the_ceiling_stops_and_writes_a_partial_report(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ledger = Path(tmp) / "ledger.md"
            side = runner.estimate(runner.load("ev00-selftest"), "runtime")
            row = round(80.0 - side / 2, 4)
            budget.append("oracle", "earlier runs", "both", "claude-haiku-5-5", 0, 0, row, ledger)
            before = set(runner.REPORTS.glob("eval-partial-dry-run-*.json")) \
                if runner.REPORTS.exists() else set()
            code = runner.main(["--dry-run", "--ledger", str(ledger), "ev00-selftest"])
            self.assertEqual(code, 4)
            new = [p for p in runner.REPORTS.glob("eval-partial-dry-run-*.json") if p not in before]
            self.assertEqual(len(new), 1)
            report = json.loads(new[0].read_text(encoding="utf-8"))
            self.assertTrue(report["partial"])
            self.assertIn("over the ceiling", report["stopped_by"])
            self.assertIn("ev00-selftest runtime run 1", report["not_done"])
            self.assertAlmostEqual(budget.spent(ledger), row, places=4)

    def test_a_dry_run_within_the_ceiling_estimates_six_runs(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ledger = Path(tmp) / "ledger.md"
            code = runner.main(["--dry-run", "--ledger", str(ledger), "ev00-selftest"])
            self.assertEqual(code, 0)


if __name__ == "__main__":
    unittest.main()
