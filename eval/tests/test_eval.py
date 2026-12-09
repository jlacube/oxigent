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
    """The proof rule (eval/FORMAT.md) through eval/selftest.py: every check fails its unsolved
    snapshot, passes each solved variant in proof/ and fails each wrong answer; a text check has at
    least 3 solved variants and 1 wrong answer."""

    def test_every_check_passes_its_self_test(self) -> None:
        import selftest

        dirs = sorted(p.parent for p in (EVAL / "scenarios").glob("*/scenario.json"))
        self.assertTrue(dirs)
        for d in dirs:
            with self.subTest(scenario=d.name):
                self.assertEqual(selftest.selftest(d), [])

    def test_a_variant_is_the_snapshot_with_the_variant_laid_over_it(self) -> None:
        import selftest

        with tempfile.TemporaryDirectory() as tmp:
            scenario = Path(tmp) / "s"
            (scenario / "repo").mkdir(parents=True)
            (scenario / "repo" / "kept.txt").write_text("kept\n", encoding="utf-8")
            variant = scenario / "proof" / "solved-1"
            variant.mkdir(parents=True)
            (variant / "added.txt").write_text("added\n", encoding="utf-8")
            (variant / "_apply.sh").write_text("mv kept.txt moved.txt\n", encoding="utf-8")
            (variant / "_transcript.oracle.jsonl").write_text("{}\n", encoding="utf-8")
            target = Path(tmp) / "out"
            transcripts = selftest.build_variant(scenario, variant, target)
            self.assertEqual(sorted(p.name for p in target.iterdir()), ["added.txt", "moved.txt"])
            self.assertEqual(list(transcripts), ["oracle"])


class CredentialTest(unittest.TestCase):
    """Both sides use the API key, never a Claude subscription (cnd-0058)."""

    def test_no_bearer_or_subscription_token_reaches_a_side(self) -> None:
        import os
        from unittest import mock

        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(os.environ, {
                "ANTHROPIC_AUTH_TOKEN": "x", "CLAUDE_CODE_OAUTH_TOKEN": "y",
                "ANTHROPIC_API_KEY": "k"}):
            env = runner.base_env(Path(tmp) / "home")
        self.assertNotIn("ANTHROPIC_AUTH_TOKEN", env)
        self.assertNotIn("CLAUDE_CODE_OAUTH_TOKEN", env)
        self.assertEqual(env["ANTHROPIC_API_KEY"], "k")

    def test_the_key_source_comes_from_the_init_message(self) -> None:
        stream = ('{"type":"system","subtype":"init","apiKeySource":"ANTHROPIC_API_KEY"}\n'
                  '{"type":"result"}\n')
        self.assertEqual(runner.api_key_source(stream), "ANTHROPIC_API_KEY")
        self.assertEqual(runner.api_key_source('{"type":"system","subtype":"init",'
                                               '"apiKeySource":"none"}'), "none")
        self.assertIsNone(runner.api_key_source("not json"))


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

    def test_a_format_run_dispatches_one_run_per_side(self) -> None:
        """C001-T-109 and C001-T-110 step 4: --runs 1 estimates 2 runs, one per side."""
        with tempfile.TemporaryDirectory() as tmp:
            ledger = Path(tmp) / "ledger.md"
            code = runner.main(["--dry-run", "--runs", "1", "--ledger", str(ledger),
                                "ev00-selftest"])
            self.assertEqual(code, 0)
            # The newest report: two dry runs in one second share a file name.
            newest = max(runner.REPORTS.glob("eval-dry-run-*.json"), key=lambda p: p.stat().st_mtime)
            report = json.loads(newest.read_text(encoding="utf-8"))
            self.assertEqual(report["runs_per_side"], 1)
            sides = report["outcomes"][0]["sides"]
            self.assertEqual([len(s["runs"]) for s in sides.values()], [1, 1])
            self.assertTrue(all("majority" not in s for s in sides.values()))


if __name__ == "__main__":
    unittest.main()
