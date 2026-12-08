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
            # Just below the ceiling by half of one side's estimate, whatever the driver's expected
            # tokens are (seeded, or measured after its first run; CR-81).
            side = budget.estimate(runner.load_driver("C001-TS-01015"), ["sdk"])
            row = round(80.0 - side / 2, 4)
            budget.append("eval", "earlier runs", "both", "claude-haiku-5-5", 0, 0, row, ledger)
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
            self.assertAlmostEqual(report["spent_usd"], row, places=4)
            self.assertIn("over the ceiling", report["stopped_by"])
            # Nothing was dispatched: the ledger holds only the earlier row.
            self.assertAlmostEqual(budget.spent(ledger), row, places=4)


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


class StubUpstream:
    """A local stand-in for the Messages API: records each body it receives and answers from a
    script (no key, no network beyond loopback)."""

    def __init__(self, script: list[dict]) -> None:
        from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
        import threading

        self.received: list[tuple[str, dict]] = []
        self.script = list(script)
        stub = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_: object) -> None:
                pass

            def do_POST(self) -> None:  # noqa: N802
                body = self.rfile.read(int(self.headers.get("content-length") or 0))
                stub.received.append((self.path, json.loads(body or b"{}")))
                answer = stub.script.pop(0) if stub.script else {"status": 500, "json": {}}
                if "sse" in answer:
                    from gateway import sse_bytes
                    data, kind = sse_bytes(answer["sse"]), "text/event-stream"
                else:
                    data, kind = json.dumps(answer.get("json", {})).encode(), "application/json"
                self.send_response(answer.get("status", 200))
                self.send_header("content-type", kind)
                self.send_header("content-length", str(len(data)))
                self.end_headers()
                if answer.get("delay"):  # the body comes this many seconds after the headers
                    self.wfile.flush()
                    import time
                    time.sleep(answer["delay"])
                self.wfile.write(data)

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.url = f"http://127.0.0.1:{self.server.server_address[1]}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def close(self) -> None:
        self.server.shutdown()
        self.server.server_close()


def post(url: str, path: str, body: dict) -> int:
    request = urllib.request.Request(url + path, data=json.dumps(body).encode(), method="POST",
                                     headers={"content-type": "application/json",
                                              "x-api-key": DUMMY_KEY})
    try:
        with urllib.request.urlopen(request) as response:
            response.read()
            return response.status
    except urllib.error.HTTPError as e:
        return e.code


def with_stop(reason: str) -> dict:
    answer = text_answer("x")
    answer["sse"][4][1]["delta"]["stop_reason"] = reason
    return answer


class RewriteModeTest(unittest.TestCase):
    """D-054 (Q-d054-01, Q-d054-02) against a local stub upstream."""

    def test_cap_and_thinking_removal_on_model_requests_only(self) -> None:
        stub = StubUpstream([text_answer("a")] * 4 + [{"status": 200, "json": {"input_tokens": 3}}])
        try:
            with tempfile.TemporaryDirectory() as tmp:
                record = Path(tmp) / "r.jsonl"
                with Gateway(record, "forward", stub.url, max_tokens_cap=16) as gateway:
                    base = {"model": "claude-haiku-5-5", "metadata": {"user_id": "u"},
                            "messages": [{"role": "user", "content": "hi"}]}
                    post(gateway.base_url, "/v1/messages", {**base, "max_tokens": 32000})
                    post(gateway.base_url, "/v1/messages", {**base, "max_tokens": 8})
                    post(gateway.base_url, "/v1/messages", {**base, "max_tokens": 32000,
                         "thinking": {"type": "enabled", "budget_tokens": 1024}})
                    post(gateway.base_url, "/v1/messages?beta=true", {**base, "max_tokens": 4096,
                         "thinking": {"type": "adaptive"}})
                    post(gateway.base_url, "/v1/messages/count_tokens",
                         {**base, "thinking": {"type": "adaptive"}})
                    records = gateway.records()
            sent = [body for _, body in stub.received]
            self.assertEqual([b.get("max_tokens") for b in sent[:4]], [16, 16, 16, 16])
            self.assertTrue(all("thinking" not in b for b in sent[:4]))
            for body in sent[:4]:
                self.assertEqual(body["metadata"], {"user_id": "u"})
                self.assertEqual(body["messages"], base["messages"])
                self.assertEqual(body["model"], "claude-haiku-5-5")
            # count_tokens is not a model request: forwarded unchanged.
            self.assertEqual(stub.received[4][0], "/v1/messages/count_tokens")
            self.assertEqual(sent[4]["thinking"], {"type": "adaptive"})
            self.assertNotIn("max_tokens", sent[4])
            notes = [r.get("rewrite") for r in records]
            self.assertEqual(notes[0], {"received_max_tokens": 32000, "forwarded_max_tokens": 16,
                                        "thinking_removed": False})
            self.assertEqual(notes[1]["received_max_tokens"], 8)
            self.assertTrue(notes[2]["thinking_removed"] and notes[3]["thinking_removed"])
            self.assertIsNone(notes[4])
            self.assertEqual(runner.forwarding_faults(records, 16), [])
        finally:
            stub.close()

    def test_the_cap_does_not_apply_in_canned_mode(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            record = Path(tmp) / "r.jsonl"
            with Gateway(record, "canned", script=[text_answer("a")], max_tokens_cap=16) as gateway:
                post(gateway.base_url, "/v1/messages", {"max_tokens": 32000,
                     "thinking": {"type": "adaptive"}, "messages": []})
                entry = gateway.records()[0]
            self.assertNotIn("rewrite", entry)
            self.assertEqual(entry["request_body"]["max_tokens"], 32000)

    def test_a_request_forwarded_without_the_rewrite_is_a_harness_failure(self) -> None:
        stub = StubUpstream([text_answer("a")])
        try:
            with tempfile.TemporaryDirectory() as tmp:
                with Gateway(Path(tmp) / "r.jsonl", "forward", stub.url, max_tokens_cap=16) as gw:
                    gw.skip_rewrite = True  # injected test fault
                    post(gw.base_url, "/v1/messages", {"max_tokens": 32000,
                         "thinking": {"type": "adaptive"}, "messages": []})
                    faults = runner.forwarding_faults(gw.records(), 16)
            self.assertEqual(len(faults), 2, faults)
            self.assertIn("max_tokens 32000", faults[0])
            self.assertIn("thinking", faults[1])
        finally:
            stub.close()

    def test_records_wait_for_a_response_the_client_left_early(self) -> None:
        # The client returns on the 400 status line; the upstream body comes 0.5 s later, and
        # the record is written only then. records() must still hold it (CI run 47804466407).
        stub = StubUpstream([{"status": 400, "json": {"type": "error"}, "delay": 0.5}])
        try:
            with tempfile.TemporaryDirectory() as tmp:
                with Gateway(Path(tmp) / "r.jsonl", "forward", stub.url) as gw:
                    status = post(gw.base_url, "/v1/messages", {"max_tokens": 1, "messages": []})
                    records = gw.records()
        finally:
            stub.close()
        self.assertEqual(status, 400)
        self.assertEqual(len(records), 1, records)
        self.assertEqual(records[0]["status"], 400)
        self.assertEqual(records[0]["response_body"], {"type": "error"})

    def test_the_prompt_request_must_reach_the_required_stop_reason(self) -> None:
        prompt = "Write a 500-word essay about rivers"
        cases = [
            # (answers to [other request, prompt request], expected precondition miss)
            ([with_stop("max_tokens"), {"status": 400, "json": {"type": "error"}}], "HTTP 400"),
            ([with_stop("max_tokens"), with_stop("end_turn")], "'end_turn'"),
            ([with_stop("end_turn"), with_stop("max_tokens")], None),
        ]
        for answers, expected in cases:
            stub = StubUpstream(answers)
            try:
                with tempfile.TemporaryDirectory() as tmp:
                    with Gateway(Path(tmp) / "r.jsonl", "forward", stub.url,
                                 max_tokens_cap=16) as gw:
                        post(gw.base_url, "/v1/messages", {"max_tokens": 1, "messages": [
                            {"role": "user", "content": "a warm-up request"}]})
                        post(gw.base_url, "/v1/messages", {"max_tokens": 1, "messages": [
                            {"role": "user", "content": [{"type": "text", "text": prompt}]}]})
                        records = gw.records()
            finally:
                stub.close()
            why = runner.prompt_precondition(records, prompt, "max_tokens")
            if expected is None:
                self.assertIsNone(why)
            else:
                self.assertIn(expected, why)
        # Claude Code sends its own <system-reminder> text blocks before the prompt in the same
        # user message (oracle run 47808460005); the prompt is still that message's own block.
        wrapped = {"method": "POST", "path": "/v1/messages?beta=true", "status": 200,
                   "request_body": {"messages": [{"role": "user", "content": [
                       {"type": "text", "text": "<system-reminder>\ncontext\n</system-reminder>"},
                       {"type": "text", "text": prompt}]}]},
                   "response_body": {"stop_reason": "max_tokens"}}
        self.assertIsNone(runner.prompt_precondition([wrapped], prompt, "max_tokens"))
        # A request whose text only contains the prompt inside a larger block is not one.
        inside = json.loads(json.dumps(wrapped))
        inside["request_body"]["messages"][0]["content"] = [
            {"type": "text", "text": f"Please: {prompt}"}]
        self.assertEqual(runner.prompt_precondition([inside], prompt, "max_tokens"),
                         "no prompt request recorded")
        self.assertEqual(runner.prompt_precondition([], prompt, "max_tokens"),
                         "no prompt request recorded")
        self.assertIsNone(runner.prompt_precondition([], prompt, None))

    def test_the_ts_01015_driver_uses_the_gateway_cap(self) -> None:
        driver = runner.load_driver("C001-TS-01015")
        self.assertEqual(driver["max_tokens_cap"], 16)
        self.assertEqual(driver["required_stop_reason"], "max_tokens")
        self.assertNotIn("blocked_by", driver)
        self.assertNotIn("CLAUDE_CODE_MAX_OUTPUT_TOKENS", json.dumps(driver.get("oracle_env", {})))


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

    def run_capped(self, answers: list[dict], inject_fault: bool = False):
        """run_driver on a capped copy of the C001-TS-01015 driver, the gateway forwarding to a
        stub; the SDK side runs first, so these cases end before the oracle side."""
        stub = StubUpstream(answers)
        driver = runner.load_driver("C001-TS-01015")
        driver["_path"] = "unused"  # never saved: these runs end before the comparison
        os.environ["ANTHROPIC_API_KEY"] = "sk-ant-dummy-stub"
        try:
            with tempfile.TemporaryDirectory() as tmp:
                ctx = {"dry_run": False, "ledger": Path(tmp) / "ledger.md", "ceiling": 80.0,
                       "work": Path(tmp), "sdk_bin": SDK_BIN, "claude": "claude", "log": [],
                       "upstream": stub.url, "inject_skip_rewrite": inject_fault}
                return runner.run_driver(driver, ctx), stub.received
        finally:
            del os.environ["ANTHROPIC_API_KEY"]
            stub.close()

    def test_the_sdk_side_reaches_the_api_with_the_cap_and_without_thinking(self) -> None:
        outcome, received = self.run_capped([{"status": 400, "json": {"type": "error",
            "error": {"type": "invalid_request_error", "message": "stub"}}}])
        self.assertTrue(received)
        self.assertTrue(all(body["max_tokens"] == 16 and "thinking" not in body
                            for path, body in received if path.startswith("/v1/messages")))
        # An HTTP 400 on the prompt request: precondition not reached, never a match.
        self.assertEqual(outcome["outcome"], "precondition not reached")
        self.assertIn("HTTP 400", outcome["detail"])

    def test_an_injected_rewrite_fault_stops_the_run_with_no_outcome(self) -> None:
        with self.assertRaises(runner.HarnessFailure) as caught:
            self.run_capped([with_stop("max_tokens")], inject_fault=True)
        self.assertIn("forwarded max_tokens", str(caught.exception))


if __name__ == "__main__":
    unittest.main()
