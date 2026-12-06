"""Self-tests of the oracle harness (C001-T-096); no real API, no Claude Code.

Run: ``python -m unittest discover -s oracle/tests -v``. The SDK-side test needs the release
build of ``oracle_sdk_side`` (``cargo build --release -p oxigent-it --example oracle_sdk_side``)
and is skipped without it.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import unittest
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = HERE.parent
sys.path.insert(0, str(ORACLE))

import approval_probe  # noqa: E402
import budget  # noqa: E402
import runner  # noqa: E402
from gateway import Gateway, fingerprint  # noqa: E402

DUMMY_KEY = "sk-ant-dummy-0123456789abcdef"
DUMMY_TOKEN = "dummy-bearer-token-fedcba9876543210"


def text_answer(text: str) -> dict:
    return {"status": 200, "sse": [
        ["message_start", {"type": "message_start", "message": {
            "id": "msg_t", "type": "message", "role": "assistant", "model": "claude-haiku-5-5",
            "content": [], "stop_reason": None, "usage": {"input_tokens": 12, "output_tokens": 1}}}],
        ["content_block_start", {"type": "content_block_start", "index": 0,
                                 "content_block": {"type": "text", "text": ""}}],
        ["content_block_delta", {"type": "content_block_delta", "index": 0,
                                 "delta": {"type": "text_delta", "text": text}}],
        ["content_block_stop", {"type": "content_block_stop", "index": 0}],
        ["message_delta", {"type": "message_delta", "delta": {"stop_reason": "max_tokens"},
                           "usage": {"output_tokens": 16}}],
        ["message_stop", {"type": "message_stop"}],
    ]}


class GatewayTest(unittest.TestCase):
    def test_no_header_value_and_no_key_reaches_the_record(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            record = Path(tmp) / "record.jsonl"
            with Gateway(record, "canned", script=[text_answer("hi")]) as gateway:
                request = urllib.request.Request(
                    gateway.base_url + "/v1/messages",
                    data=json.dumps({"model": "claude-haiku-5-5", "max_tokens": 16,
                                     "messages": [{"role": "user", "content": "hi"}]}).encode(),
                    headers={"x-api-key": DUMMY_KEY, "authorization": f"Bearer {DUMMY_TOKEN}",
                             "anthropic-version": "2023-06-01", "content-type": "application/json",
                             "x-custom": "custom-header-value"},
                    method="POST")
                with urllib.request.urlopen(request) as response:
                    body = response.read().decode()
                self.assertIn("text_delta", body)
            text = record.read_text(encoding="utf-8")
            for secret in (DUMMY_KEY, DUMMY_TOKEN, "2023-06-01", "custom-header-value",
                           "application/json\""):
                self.assertNotIn(secret, text)
            entry = json.loads(text.splitlines()[0])
            headers = entry["request_headers"]
            self.assertEqual(headers["x-api-key"], fingerprint(DUMMY_KEY))
            self.assertEqual(headers["authorization"], fingerprint(f"Bearer {DUMMY_TOKEN}"))
            self.assertEqual(headers["x-custom"], "<redacted>")
            self.assertEqual(entry["request_body"]["max_tokens"], 16)

    def test_past_the_end_of_the_script_is_an_error_response(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            with Gateway(Path(tmp) / "r.jsonl", "canned", script=[]) as gateway:
                request = urllib.request.Request(gateway.base_url + "/v1/messages", data=b"{}",
                                                 method="POST")
                with self.assertRaises(urllib.error.HTTPError) as caught:
                    urllib.request.urlopen(request)
                self.assertEqual(caught.exception.code, 500)


class BudgetTest(unittest.TestCase):
    def test_the_estimate_uses_the_model_table_prices(self) -> None:
        driver = {"model": "claude-haiku-5-5"}  # 0.1 / 0.5 USD per million tokens
        self.assertAlmostEqual(budget.estimate(driver, ["sdk", "oracle"]),
                               2 * (100_000 * 0.1 + 8_000 * 0.5) / 1e6)
        self.assertAlmostEqual(budget.estimate({"model": "opus"}, ["sdk"]),
                               (100_000 * 4 + 8_000 * 20) / 1e6)

    def test_the_ledger_sums_its_cost_column(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ledger = Path(tmp) / "ledger.md"
            budget.append("oracle", "C001-TS-X", "sdk", "claude-haiku-5-5", 10, 2, 1.25, ledger)
            budget.append("eval", "ev01", "oracle", "claude-haiku-5-5", 10, 2, 0.5, ledger)
            self.assertAlmostEqual(budget.spent(ledger), 1.75)
            self.assertTrue(budget.check(78.0, ledger).allowed)
            self.assertFalse(budget.check(78.5, ledger).allowed)

    def test_a_dry_run_just_below_the_ceiling_stops_and_writes_a_partial_report(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ledger = Path(tmp) / "ledger.md"
            budget.append("eval", "earlier runs", "both", "claude-haiku-5-5", 0, 0, 79.99, ledger)
            before = sorted(runner.REPORTS.glob("oracle-partial-dry-run-*.json")) \
                if runner.REPORTS.exists() else []
            code = runner.main(["--dry-run", "--ledger", str(ledger), "C001-TS-01015"])
            self.assertEqual(code, 4)
            after = sorted(runner.REPORTS.glob("oracle-partial-dry-run-*.json"))
            new = [p for p in after if p not in before]
            self.assertEqual(len(new), 1)
            report = json.loads(new[0].read_text(encoding="utf-8"))
            self.assertTrue(report["partial"])
            self.assertEqual(report["not_run"], ["C001-TS-01015"])
            self.assertAlmostEqual(report["spent_usd"], 79.99)
            self.assertIn("over the ceiling", report["stopped_by"])
            # Nothing was dispatched: the ledger holds only the earlier row.
            self.assertAlmostEqual(budget.spent(ledger), 79.99)


class ApprovalProbeTest(unittest.TestCase):
    def test_a_request_is_logged_and_answered_as_the_driver_says(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "probe.jsonl"
            os.environ["ORACLE_PROBE_LOG"] = str(log)
            os.environ["ORACLE_PROBE_DECISIONS"] = json.dumps({"Bash": "deny", "*": "allow"})
            try:
                listed = approval_probe.handle({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})
                self.assertEqual(listed["result"]["tools"][0]["name"], "approve")
                denied = approval_probe.handle({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                    "params": {"name": "approve", "arguments": {"tool_name": "Bash",
                                                                "input": {"command": "ls"}}}})
                allowed = approval_probe.handle({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
                    "params": {"name": "approve", "arguments": {"tool_name": "Read",
                                                                "input": {"file_path": "a"}}}})
            finally:
                del os.environ["ORACLE_PROBE_LOG"], os.environ["ORACLE_PROBE_DECISIONS"]
            answer = lambda r: json.loads(r["result"]["content"][0]["text"])  # noqa: E731
            self.assertEqual(answer(denied)["behavior"], "deny")
            self.assertEqual(answer(allowed),
                             {"behavior": "allow", "updatedInput": {"file_path": "a"}})
            lines = [json.loads(l) for l in log.read_text(encoding="utf-8").splitlines()]
            self.assertEqual([(l["tool_name"], l["decision"]) for l in lines],
                             [("Bash", "deny"), ("Read", "allow")])


SDK_BIN = runner.ROOT / "target" / "release" / "examples" / (
    "oracle_sdk_side.exe" if os.name == "nt" else "oracle_sdk_side")


@unittest.skipUnless(SDK_BIN.exists(), "build oracle_sdk_side in release first")
class SdkSideTest(unittest.TestCase):
    def test_the_sdk_side_runs_through_the_canned_gateway_with_a_dummy_key(self) -> None:
        driver = {"scenario": "selftest", "model": "claude-haiku-5-5", "prompt": "hello",
                  "gateway": "canned", "env_remove": [], "decisions": {"*": "deny"},
                  "sdk": {"max_turns": 1}}
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            (work / "sdk").mkdir()
            repo = work / "repo"
            repo.mkdir()
            record = work / "gateway.jsonl"
            with Gateway(record, "canned", script=[text_answer("Rivers")]) as gateway:
                env = runner.side_env(driver, gateway.base_url, work / "home")
                env.pop("ANTHROPIC_AUTH_TOKEN", None)
                run = runner.run_sdk(driver, SDK_BIN, repo, work, env)
            self.assertEqual(run.returncode, 0, run.stderr)
            result = runner.result_of(runner.messages(run.stdout))
            self.assertEqual(result["subtype"], "success")
            self.assertEqual(result["stop_reason"], "max_tokens")
            text = record.read_text(encoding="utf-8")
            self.assertNotIn("sk-ant-dummy-oracle", text)
            entry = json.loads(text.splitlines()[0])
            self.assertEqual(entry["request_headers"]["x-api-key"], fingerprint("sk-ant-dummy-oracle"))
            self.assertEqual(runner.usage_of([entry]), (12, 16))


if __name__ == "__main__":
    unittest.main()
