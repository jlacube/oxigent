"""Runner of the opt-in Claude Code oracle (C001-T-096; C001-DEC-003, C001-TC-099).

Runs each ``@oracle`` scenario through the SDK (``oracle_sdk_side``) and through Claude Code
2.1.332 with the same model, the same fixture repository and a real API key, and records the
outcome as a match, a parity note or "precondition not reached". Never part of the default CI; no
crate depends on Claude Code (C001-CON-01). The driver format is in ``oracle/README.md``.

Usage (``oracle/run.sh`` wraps it)::

    python oracle/runner.py C001-TS-01015 [more IDs]   # dispatch the drivers
    python oracle/runner.py --all                       # every driver under oracle/drivers/
    python oracle/runner.py --dry-run C001-TS-01015     # estimate and ceiling check only
    python oracle/runner.py --grep-golden               # the Grep golden run (no API)

The key is read from ``ANTHROPIC_API_KEY`` by the two sides only; the runner never prints it, and
the gateway records a credential header as a fingerprint.
"""

from __future__ import annotations

import argparse
import datetime as _dt
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import budget  # noqa: E402
from gateway import Gateway  # noqa: E402

ROOT = HERE.parent
DRIVERS = HERE / "drivers"
FIXTURES = HERE / "fixtures"
REPORTS = ROOT / "target" / "oracle-reports"
CLAUDE_VERSION = "2.1.332"
SIDES = ("sdk", "oracle")
#: The Claude Code settings the runner sets on the oracle side (SW-C-03); recorded in the report.
ORACLE_SETTINGS = [
    "CLAUDE_CONFIG_DIR (empty directory per run)",
    "HOME / USERPROFILE (temporary home per run)",
    "DISABLE_AUTOUPDATER=1",
    "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1",
    "--strict-mcp-config with the approval probe only",
    "--permission-prompt-tool mcp__probe__approve",
    "--output-format stream-json --verbose",
]


class CeilingReached(Exception):
    pass


#: The key sources a Claude Code run may report: the API key, or the key helper of C001-TS-02016,
#: which prints the same key. A subscription login is never one (cnd-0058).
ORACLE_KEY_SOURCES = ("ANTHROPIC_API_KEY", "apiKeyHelper")


class HarnessFailure(Exception):
    """A model request forwarded without the cap or with `thinking` (CR-93): the run stops and
    records no outcome; the fault is fixed and the driver runs again."""


def forwarding_faults(records: list[dict[str, Any]], cap: int | None) -> list[str]:
    """The model requests of a side not forwarded with the cap and without `thinking`."""
    if cap is None:
        return []
    from gateway import is_model_request  # noqa: PLC0415

    faults = []
    for i, record in enumerate(records):
        if not is_model_request(record.get("method", ""), record.get("path", "")):
            continue
        body = record.get("request_body")
        if not isinstance(body, dict):
            faults.append(f"request {i}: body is not JSON")
            continue
        if body.get("max_tokens") != cap:
            faults.append(f"request {i}: forwarded max_tokens {body.get('max_tokens')!r}, cap {cap}")
        if "thinking" in body:
            faults.append(f"request {i}: forwarded with thinking {body['thinking']!r}")
    return faults


def last_user_texts(body: dict[str, Any]) -> list[str]:
    """The text blocks of the last user message, a string content as one block."""
    users = [m for m in body.get("messages", []) if m.get("role") == "user"]
    if not users:
        return []
    content = users[-1].get("content")
    if isinstance(content, str):
        return [content]
    if isinstance(content, list):
        return [b.get("text", "") for b in content if b.get("type") == "text"]
    return []


def response_stop_reason(record: dict[str, Any]) -> str | None:
    """The stop reason of a recorded response; None for an HTTP error or no stop reason."""
    if record.get("status") != 200:
        return None
    body = record.get("response_body")
    if isinstance(body, dict):
        return body.get("stop_reason")
    reason = None
    for line in (body or "").splitlines() if isinstance(body, str) else []:
        if line.startswith("data: "):
            try:
                data = json.loads(line[6:])
            except json.JSONDecodeError:
                continue
            if data.get("type") == "message_delta":
                reason = (data.get("delta") or {}).get("stop_reason") or reason
    return reason


def prompt_precondition(records: list[dict[str, Any]], prompt: str, required: str | None) -> str | None:
    """Why the prompt request of a side misses the required stop reason, or None when it reaches
    it (CR-130, CR-93): the last model request whose last user message is the prompt. The
    message is the prompt when one of its text blocks is the prompt: Claude Code puts its own
    <system-reminder> blocks before the user's text in the same message (oracle run
    47808460005)."""
    if required is None:
        return None
    from gateway import is_model_request  # noqa: PLC0415

    prompt_requests = [
        r for r in records
        if is_model_request(r.get("method", ""), r.get("path", ""))
        and isinstance(r.get("request_body"), dict)
        and prompt.strip() in (t.strip() for t in last_user_texts(r["request_body"]))
    ]
    if not prompt_requests:
        return "no prompt request recorded"
    last = prompt_requests[-1]
    reason = response_stop_reason(last)
    if reason != required:
        return f"prompt request answered with HTTP {last.get('status')}, stop reason {reason!r}; required {required!r}"
    return None


def load_driver(scenario: str) -> dict[str, Any]:
    path = DRIVERS / f"{scenario}.json"
    driver = json.loads(path.read_text(encoding="utf-8"))
    driver["_path"] = str(path)
    driver.setdefault("retries", 2)
    driver.setdefault("env_remove", [])
    driver.setdefault("decisions", {"*": "allow"})
    driver.setdefault("gateway", "forward")
    driver.setdefault("compare", ["subtype", "terminal_reason", "stop_reason"])
    cap = driver.get("max_tokens_cap")
    if cap is not None and (not isinstance(cap, int) or cap < 1):
        raise ValueError(f"{path}: max_tokens_cap is a positive number")
    if cap is not None and driver["gateway"] != "forward":
        raise ValueError(f"{path}: max_tokens_cap applies in forwarding mode only")
    return driver


def save_driver(driver: dict[str, Any]) -> None:
    data = {k: v for k, v in driver.items() if not k.startswith("_")}
    Path(driver["_path"]).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def claude_version(claude: str) -> str:
    out = subprocess.run([claude, "--version"], capture_output=True, text=True, timeout=60)
    return out.stdout.strip()


def fresh_copy(driver: dict[str, Any], work: Path, side: str) -> Path:
    target = work / side / "repo"
    fixture = driver.get("fixture")
    if fixture:
        shutil.copytree(FIXTURES / fixture, target)
    else:
        target.mkdir(parents=True)
    hook = driver.get("setup")
    if hook:
        subprocess.run([sys.executable, str(HERE / hook), side, str(target)], check=True)
    return target


def side_env(driver: dict[str, Any], base_url: str, home: Path) -> dict[str, str]:
    env = dict(os.environ)
    # C001-T-107 (SW-C-06, C001-TS-02016): a key-helper driver removes the key variables on both
    # sides; its helper prints ORACLE_HELPER_KEY, a copy of the key that no file or log holds.
    if driver.get("helper_key") and driver["gateway"] == "forward":
        env["ORACLE_HELPER_KEY"] = os.environ.get("ANTHROPIC_API_KEY", "")
    for name in driver["env_remove"]:
        env.pop(name, None)
    # A Claude subscription token never reaches either side (cnd-0058).
    for name in ("CLAUDE_CODE_OAUTH_TOKEN", "HTTPS_PROXY", "HTTP_PROXY", "https_proxy",
                 "http_proxy"):
        env.pop(name, None)
    home.mkdir(parents=True, exist_ok=True)
    env["HOME"] = str(home)
    env["USERPROFILE"] = str(home)
    env["ANTHROPIC_BASE_URL"] = base_url
    env["NO_PROXY"] = "127.0.0.1,localhost"
    if driver["gateway"] == "canned":
        env["ANTHROPIC_API_KEY"] = "sk-ant-dummy-oracle"
    return env


def run_sdk(driver: dict[str, Any], sdk_bin: Path, repo: Path, work: Path, env: dict[str, str]):
    request = {
        "prompt": driver["prompt"],
        "model": driver["model"],
        "cwd": str(repo),
        "storage_dir": str(work / "sdk" / "storage"),
        "probe_log": str(work / "sdk" / "probe.jsonl"),
        "decisions": driver["decisions"],
        **driver.get("sdk", {}),
    }
    request_file = work / "sdk" / "request.json"
    request_file.write_text(json.dumps(request), encoding="utf-8")
    for name, value in driver.get("sdk_env", {}).items():
        env[name] = value
    return subprocess.run([str(sdk_bin), str(request_file)], env=env, capture_output=True,
                          text=True, timeout=1800, cwd=repo)


def run_oracle(driver: dict[str, Any], claude: str, repo: Path, work: Path, env: dict[str, str]):
    config = work / "oracle" / "config"
    config.mkdir(parents=True, exist_ok=True)
    env["CLAUDE_CONFIG_DIR"] = str(config)
    env["DISABLE_AUTOUPDATER"] = "1"
    env["CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC"] = "1"
    env["ORACLE_PROBE_LOG"] = str(work / "oracle" / "probe.jsonl")
    env["ORACLE_PROBE_DECISIONS"] = json.dumps(driver["decisions"])
    for name, value in driver.get("oracle_env", {}).items():
        env[name] = value
    mcp = work / "oracle" / "mcp.json"
    servers: dict[str, Any] = {"probe": {
        "command": sys.executable, "args": [str(HERE / "approval_probe.py")], "env": {
            "ORACLE_PROBE_LOG": env["ORACLE_PROBE_LOG"],
            "ORACLE_PROBE_DECISIONS": env["ORACLE_PROBE_DECISIONS"]}}}
    # C001-T-107 (SW-C-07): extra MCP servers of the oracle side, as {name: script under oracle/};
    # each runs with this Python, for example the `echo` fixture of C001-TS-02070.
    for name, script in driver.get("oracle_mcp_servers", {}).items():
        servers[name] = {"command": sys.executable, "args": [str(HERE / script)]}
    mcp.write_text(json.dumps({"mcpServers": servers}), encoding="utf-8")
    args = [claude, "-p", driver["prompt"], "--model", driver["model"],
            "--output-format", "stream-json", "--verbose",
            "--mcp-config", str(mcp), "--strict-mcp-config",
            "--permission-prompt-tool", "mcp__probe__approve", *driver.get("oracle_args", [])]
    return subprocess.run(args, env=env, capture_output=True, text=True, timeout=1800, cwd=repo)


def messages(stdout: str) -> list[dict[str, Any]]:
    out = []
    for line in stdout.splitlines():
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict):
            out.append(value)
    return out


def result_of(msgs: list[dict[str, Any]]) -> dict[str, Any] | None:
    found = [m for m in msgs if m.get("type") == "result"]
    return found[-1] if found else None


#: The text a side gives for a call of a tool it does not offer; such a call does not meet the
#: precondition (oracle run 48021133127, C001-TS-0474: Claude Code 2.1.332 answered a Glob call
#: with "No such tool available: Glob").
UNAVAILABLE = "No such tool available"


def unavailable_ids(msgs: list[dict[str, Any]]) -> set[str]:
    """The IDs of the tool calls that the side answered as calls of a tool it does not offer."""
    ids = set()
    for m in msgs:
        content = (m.get("message") or {}).get("content") or m.get("content") or []
        for block in content if isinstance(content, list) else []:
            if block.get("type") != "tool_result":
                continue
            body = block.get("content")
            text = json.dumps(body) if not isinstance(body, str) else body
            if UNAVAILABLE in text:
                ids.add(str(block.get("tool_use_id")))
    return ids


def has_call(msgs: list[dict[str, Any]], needed: dict[str, Any] | None) -> bool:
    """Whether a side's transcript holds the tool call the scenario needs (SW-C-04). A call that
    the side answered as a call of a tool it does not offer does not count."""
    if not needed:
        return True
    rejected = unavailable_ids(msgs)
    for m in msgs:
        if m.get("type") != "assistant":
            continue
        content = (m.get("message") or {}).get("content") or m.get("content") or []
        for block in content if isinstance(content, list) else []:
            name = str(block.get("name", ""))
            # An MCP tool of the oracle side is named mcp__<server>__<tool> (C001-T-107, SW-C-07).
            if block.get("type") == "tool_use" and (
                    name == needed["name"] or name.endswith("__" + needed["name"])):
                text = json.dumps(block.get("input", {}))
                if needed.get("input_contains", "") in text \
                        and str(block.get("id")) not in rejected:
                    return True
    return False


def usage_of(records: list[dict[str, Any]]) -> tuple[int, int]:
    """Input and output tokens of the responses a gateway recorded."""
    total_in = total_out = 0
    for record in records:
        body = record.get("response_body")
        if isinstance(body, dict):  # a JSON response
            usage = body.get("usage") or {}
            total_in += int(usage.get("input_tokens") or 0)
            total_out += int(usage.get("output_tokens") or 0)
            continue
        if not isinstance(body, str):
            continue
        out_this = 0
        for line in body.splitlines():
            if not line.startswith("data: "):
                continue
            try:
                data = json.loads(line[6:])
            except json.JSONDecodeError:
                continue
            if data.get("type") == "message_start":
                usage = (data.get("message") or {}).get("usage") or {}
                total_in += int(usage.get("input_tokens") or 0)
                total_in += int(usage.get("cache_creation_input_tokens") or 0)
                total_in += int(usage.get("cache_read_input_tokens") or 0)
            elif data.get("type") == "message_delta":
                out_this = int((data.get("usage") or {}).get("output_tokens") or out_this)
        total_out += out_this
    return total_in, total_out


def compare(driver: dict[str, Any], sdk: dict[str, Any], oracle: dict[str, Any]) -> list[str]:
    differences = []
    for field in driver["compare"]:
        a, b = sdk.get(field), oracle.get(field)
        if a != b:
            differences.append(f"{field}: SDK {a!r}, oracle {b!r}")
    return differences


def dispatch_side(side: str, driver: dict[str, Any], ctx: dict[str, Any], attempt: int):
    """One dispatch of one side, after the ceiling check; returns (messages, usage, cost)."""
    est = budget.estimate(driver, [side])
    if driver["gateway"] == "forward":
        decision = budget.check(est, ctx["ledger"], ctx["ceiling"])
        ctx["log"].append(f"{driver['scenario']} {side} attempt {attempt}: {decision.line()}")
        if not decision.allowed:
            raise CeilingReached(decision.line())
    if ctx["dry_run"]:
        return [], (0, 0), 0.0, [], None, {}
    work = ctx["work"] / f"{driver['scenario']}-{side}-{attempt}"
    work.mkdir(parents=True)
    repo = fresh_copy(driver, work, side)
    record = work / "gateway.jsonl"
    script = driver.get("canned_script", {}).get(side) if driver["gateway"] == "canned" else None
    gateway = Gateway(record, driver["gateway"], ctx.get("upstream", "https://api.anthropic.com"),
                      script, driver.get("max_tokens_cap"))
    gateway.skip_rewrite = ctx.get("inject_skip_rewrite", False)  # test fault injection only
    with gateway:
        env = side_env(driver, gateway.base_url, work / "home")
        if side == "sdk":
            run = run_sdk(driver, ctx["sdk_bin"], repo, work, env)
        else:
            run = run_oracle(driver, ctx["claude"], repo, work, env)
        records = gateway.records()
    (work / "stdout.jsonl").write_text(run.stdout, encoding="utf-8")
    (work / "stderr.txt").write_text(run.stderr, encoding="utf-8")
    # C001-T-107 (C001-TS-0459): the content each side left in the listed files of its copy.
    collected = {}
    for rel in driver.get("collect_files", []):
        path = repo / rel
        collected[rel] = path.read_text(encoding="utf-8", errors="replace") if path.is_file() else None
    msgs = messages(run.stdout)
    tokens = usage_of(records)
    result = result_of(msgs) or {}
    reported = result.get("total_cost_usd")
    spent = float(reported) if isinstance(reported, (int, float)) else budget.cost(
        budget.model_prices(driver["model"]), *tokens)
    if driver["gateway"] == "forward":
        budget.append("oracle", driver["scenario"], side, driver["model"], tokens[0], tokens[1],
                      spent, ctx["ledger"])
        # Claude Code must authenticate with the API key (or a key helper that prints it), never a
        # subscription login (P-01, cnd-0058); the init message reports the source.
        if side == "oracle":
            source = next((m.get("apiKeySource") for m in msgs if m.get("type") == "system"
                           and m.get("subtype") == "init"), None)
            if source not in ORACLE_KEY_SOURCES:
                raise HarnessFailure(f"{driver['scenario']} oracle reported apiKeySource "
                                     f"{source!r}, not the API key")
    return msgs, tokens, spent, records, record, collected


def run_driver(driver: dict[str, Any], ctx: dict[str, Any]) -> dict[str, Any]:
    outcome: dict[str, Any] = {"scenario": driver["scenario"], "model": driver["model"],
                               "gateway": driver["gateway"], "sides": {}}
    finals: dict[str, dict[str, Any]] = {}
    measured: dict[str, tuple[int, int]] = {}
    # C001-T-107 (C001-TS-03046): a driver may run a subset of the sides.
    sides = [s for s in SIDES if s in driver.get("sides", SIDES)]
    for side in sides:
        reached = False
        for attempt in range(1, driver["retries"] + 2):
            msgs, tokens, spent, records, record, collected = dispatch_side(side, driver, ctx, attempt)
            measured[side] = tokens
            entry = {"attempt": attempt, "tokens": tokens, "cost_usd": round(spent, 6),
                     "gateway_record": str(record) if record else None}
            if collected:
                entry["files"] = collected
            outcome["sides"].setdefault(side, []).append(entry)
            # 1. Forwarding checks of the rewrite mode: a miss is a harness failure (CR-93).
            faults = forwarding_faults(records, driver.get("max_tokens_cap"))
            if faults:
                raise HarnessFailure(f"{driver['scenario']} {side}: " + "; ".join(faults))
            if ctx["dry_run"] or has_call(msgs, driver.get("needed_tool_call")):
                reached = True
                finals[side] = result_of(msgs) or {}
                break
        if not reached:
            outcome["outcome"] = "precondition not reached"
            outcome["detail"] = f"{side}: no {driver['needed_tool_call']} after {driver['retries']} retries"
            return outcome
        # 2. The prompt request's required stop reason (CR-130, CR-93).
        if not ctx["dry_run"]:
            why = prompt_precondition(records, driver["prompt"], driver.get("required_stop_reason"))
            if why:
                outcome["outcome"] = "precondition not reached"
                outcome["detail"] = f"{side}: {why}"
                outcome["gateway_record"] = str(record)
                return outcome
    if ctx["dry_run"]:
        outcome["outcome"] = "dry run"
        return outcome
    outcome["results"] = {side: {k: finals[side].get(k) for k in driver["compare"]} for side in sides}
    if "oracle" not in sides:
        # SW-C-07: the SDK's real-API outcome alone, recorded as having no oracle counterpart.
        outcome["outcome"] = "no oracle counterpart"
        outcome["differences"] = []
    else:
        differences = compare(driver, finals["sdk"], finals["oracle"])
        outcome["outcome"] = "match" if not differences else "parity note"
        outcome["differences"] = differences
    if driver["gateway"] == "forward" and not driver.get("expected_tokens_measured"):
        # CR-81: the first dispatch replaces the seeded default with the larger side's counts.
        big_in = max(t[0] for t in measured.values())
        big_out = max(t[1] for t in measured.values())
        old = driver.get("expected_tokens")
        driver["expected_tokens"] = {s: {"input": big_in, "output": big_out} for s in SIDES}
        driver["expected_tokens_measured"] = True
        save_driver(driver)
        outcome["expected_tokens_change"] = {"from": old, "to": driver["expected_tokens"]}
    return outcome


def write_report(ctx: dict[str, Any], outcomes: list[dict[str, Any]], not_run: list[str],
                 stopped: str | None) -> Path:
    report = {
        "date_utc": _dt.datetime.now(_dt.timezone.utc).isoformat(timespec="seconds"),
        "claude_version": ctx.get("claude_version"),
        "operator_platform": f"{platform.system()} {platform.release()} ({platform.machine()})",
        "oracle_settings": ORACLE_SETTINGS,
        "ceiling_usd": ctx["ceiling"],
        "spent_usd": round(budget.spent(ctx["ledger"]), 6),
        "partial": stopped is not None,
        "stopped_by": stopped,
        "outcomes": outcomes,
        "not_run": not_run,
        "budget_log": ctx["log"],
    }
    REPORTS.mkdir(parents=True, exist_ok=True)
    stamp = _dt.datetime.now().strftime("%Y%m%d-%H%M%S")
    name = ("partial-" if stopped else "") + ("dry-run-" if ctx["dry_run"] else "") + stamp
    path = REPORTS / f"oracle-{name}.json"
    path.write_text(json.dumps(report, indent=2), encoding="utf-8")
    return path


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Opt-in Claude Code oracle runner (C001-T-096)")
    parser.add_argument("scenarios", nargs="*")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--grep-golden", action="store_true")
    parser.add_argument("--claude", default=os.environ.get("ORACLE_CLAUDE", "claude"))
    parser.add_argument("--sdk-bin", type=Path, default=Path(os.environ.get(
        "ORACLE_SDK_BIN", ROOT / "target" / "release" / "examples" /
        ("oracle_sdk_side.exe" if os.name == "nt" else "oracle_sdk_side"))))
    parser.add_argument("--oxigent", type=Path, default=Path(os.environ.get(
        "ORACLE_OXIGENT", ROOT / "target" / "release" / ("oxigent.exe" if os.name == "nt" else "oxigent"))))
    parser.add_argument("--rg", default=os.environ.get("ORACLE_RG", "rg"))
    parser.add_argument("--ledger", type=Path, default=budget.LEDGER)
    parser.add_argument("--ceiling", type=float, default=budget.CEILING_USD)
    parser.add_argument("--upstream", default="https://api.anthropic.com",
                        help="the API the gateway forwards to (a local stub in self-tests)")
    args = parser.parse_args(argv)

    if args.grep_golden:
        sys.path.insert(0, str(HERE / "grep_golden"))
        import golden  # noqa: PLC0415

        report = golden.run(args.oxigent, args.rg, REPORTS)
        print(json.dumps({"outcome": report["outcome"], "rg_version": report["rg_version"],
                          "cases": [(c["case"], c["match"]) for c in report["cases"]]}))
        print(f"report: {REPORTS / 'grep-golden.json'}")
        return 0 if report["outcome"] == "match" else 3

    scenarios = sorted(p.stem for p in DRIVERS.glob("*.json")) if args.all else args.scenarios
    if not scenarios:
        parser.error("name a scenario, --all or --grep-golden")
    drivers = [load_driver(s) for s in scenarios]
    ctx: dict[str, Any] = {"dry_run": args.dry_run, "ledger": args.ledger, "ceiling": args.ceiling,
                           "claude": args.claude, "sdk_bin": args.sdk_bin, "log": [],
                           "upstream": args.upstream}
    budget.ensure_ledger(args.ledger)
    REPORTS.mkdir(parents=True, exist_ok=True)
    if not args.dry_run:
        version = claude_version(args.claude)
        ctx["claude_version"] = version
        if not version.startswith(CLAUDE_VERSION):
            print(f"stopped: Claude Code {CLAUDE_VERSION} is pinned; `claude --version` printed "
                  f"{version!r}", file=sys.stderr)
            return 2
        if any(d["gateway"] == "forward" for d in drivers) and not os.environ.get("ANTHROPIC_API_KEY"):
            print("stopped: ANTHROPIC_API_KEY is not set", file=sys.stderr)
            return 2
    # Kept after the run: each side's transcript, gateway record and probe log back the parity
    # notes. The gateway records hold no header value and no key.
    ctx["work"] = Path(tempfile.mkdtemp(prefix="run-", dir=REPORTS if REPORTS.exists() else None))
    outcomes: list[dict[str, Any]] = []
    stopped = None
    remaining = list(scenarios)
    for driver in drivers:
        if driver.get("blocked_by") and not ctx["dry_run"]:
            outcomes.append({"scenario": driver["scenario"], "outcome": "not run",
                             "detail": f"blocked by {driver['blocked_by']}"})
            remaining.remove(driver["scenario"])
            continue
        try:
            outcomes.append(run_driver(driver, ctx))
        except CeilingReached as reason:
            stopped = str(reason)
            break
        except HarnessFailure as fault:
            # No outcome is recorded for this driver; it runs again once the fault is fixed.
            stopped = f"harness failure: {fault}"
            break
        remaining.remove(driver["scenario"])
    if ctx["dry_run"]:
        shutil.rmtree(ctx["work"], ignore_errors=True)
    path = write_report(ctx, outcomes, remaining if stopped else [], stopped)
    for line in ctx["log"]:
        print(line)
    for outcome in outcomes:
        print(f"{outcome['scenario']}: {outcome['outcome']}")
    if stopped and stopped.startswith("harness failure"):
        print(f"stopped: {stopped}; no outcome recorded for it; partial report {path}")
        return 5
    if stopped:
        print(f"stopped by the ceiling: {stopped}; partial report {path}")
        return 4
    print(f"report: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
