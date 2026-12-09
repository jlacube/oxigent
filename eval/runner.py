#!/usr/bin/env python3
"""Opt-in evaluation suite of C001-NFR-016 (C001-T-097; C001-TC-100).

Runs each scenario 3 times through the `oxigent` binary (the runtime side) and 3 times through
Claude Code CLI 2.1.332 (the oracle side), with the same pinned model and a fresh repository copy
per run, applies the 2-of-3 majority rule per side and writes the report. The format of a scenario
is in eval/FORMAT.md.

Usage: runner.py [--dry-run] [--ledger PATH] [--oxigent BIN] [--claude BIN] <scenario> ... | --all

Every dispatch goes through the cost estimate, the shared $80 ceiling and the spend ledger of the
oracle harness (oracle/budget.py, oracle/spend-ledger.md; SW-C-02). A dispatch that would pass the
ceiling stops the run: the report is partial and names the runs not done (exit status 4). The
oracle side gets the isolated Claude Code setup of C001-T-096 and its version is checked
(SW-C-03). The key is read from ANTHROPIC_API_KEY by the two sides only; nothing here prints it.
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
ROOT = HERE.parent
sys.path.insert(0, str(ROOT / "oracle"))
sys.path.insert(0, str(HERE))

import budget  # noqa: E402
from lib import repo  # noqa: E402

SCENARIOS = HERE / "scenarios"
REPORTS = ROOT / "target" / "eval-reports"
CLAUDE_VERSION = "2.1.332"
SIDES = ("runtime", "oracle")
RUNS = 3
#: The prompt and tool-description versions recorded in the report (C001-T-112 changes them).
PROMPT_VERSION_FILES = ["crates/oxigent-core/prompts", "crates/oxigent-tools/src/descriptions"]


class CeilingReached(Exception):
    pass


def load(scenario: str) -> dict[str, Any]:
    path = SCENARIOS / scenario / "scenario.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data.setdefault("settings", {})
    data.setdefault("allow_rules", [])
    data.setdefault("counted", True)
    data["dir"] = path.parent
    return data


def save_tokens(scenario: dict[str, Any]) -> None:
    path = scenario["dir"] / "scenario.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["expected_tokens"] = scenario["expected_tokens"]
    data["expected_tokens_measured"] = True
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def estimate(scenario: dict[str, Any], side: str) -> float:
    return budget.estimate({"model": scenario["model"],
                            "expected_tokens": scenario.get("expected_tokens", {})}, [side])


def settings_json(scenario: dict[str, Any]) -> dict[str, Any]:
    out = dict(scenario["settings"])
    if scenario["allow_rules"]:
        out.setdefault("permissions", {})["allow"] = list(scenario["allow_rules"])
    return out


#: The key source each Claude Code run must report in its init message: the API key, never a
#: subscription login (P-01, cnd-0058).
API_KEY_SOURCE = "ANTHROPIC_API_KEY"


class CredentialMismatch(Exception):
    """A Claude Code run used another credential than the API key; the suite stops."""


def api_key_source(stdout: str) -> str | None:
    """The `apiKeySource` of the stream's init message (`system`, subtype `init`)."""
    for record in json_lines(stdout):
        if record.get("type") == "system" and record.get("subtype") == "init":
            return record.get("apiKeySource")
    return None


def base_env(home: Path) -> dict[str, str]:
    env = dict(os.environ)
    # Only ANTHROPIC_API_KEY may authenticate: a bearer token or a Claude subscription token is
    # removed, and the temporary home and config folder hold no stored login (cnd-0058).
    for name in ("ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN", "ANTHROPIC_BASE_URL",
                 "HTTPS_PROXY", "HTTP_PROXY", "https_proxy", "http_proxy"):
        env.pop(name, None)
    home.mkdir(parents=True, exist_ok=True)
    env["HOME"] = str(home)
    env["USERPROFILE"] = str(home)
    return env


def newest(pattern_root: Path, pattern: str) -> Path | None:
    found = sorted(pattern_root.glob(pattern), key=lambda p: p.stat().st_mtime)
    return found[-1] if found else None


def run_runtime(scenario: dict[str, Any], copy: Path, work: Path, oxigent: str):
    home = work / "home"
    env = base_env(home)
    storage = home / ".oxigent"
    storage.mkdir(parents=True, exist_ok=True)
    (storage / "settings.json").write_text(json.dumps(settings_json(scenario)), encoding="utf-8")
    args = [oxigent, scenario["prompt"], "--output-format", "jsonl",
            "--permission-mode", "bypassPermissions", "--allow-bypass-permissions",
            "-m", scenario["model"], "--cwd", str(copy)]
    run = subprocess.run(args, env=env, capture_output=True, text=True, timeout=3600, cwd=copy,
                         stdin=subprocess.DEVNULL)
    return run, newest(storage, "projects/*/sessions/*.jsonl")


def run_oracle(scenario: dict[str, Any], copy: Path, work: Path, claude: str):
    env = base_env(work / "home")
    config = work / "config"
    config.mkdir(parents=True, exist_ok=True)
    (config / "settings.json").write_text(json.dumps(settings_json(scenario)), encoding="utf-8")
    env["CLAUDE_CONFIG_DIR"] = str(config)
    env["DISABLE_AUTOUPDATER"] = "1"
    env["CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC"] = "1"
    args = [claude, "-p", scenario["prompt"], "--model", scenario["model"],
            "--output-format", "stream-json", "--verbose", "--dangerously-skip-permissions"]
    run = subprocess.run(args, env=env, capture_output=True, text=True, timeout=3600, cwd=copy,
                         stdin=subprocess.DEVNULL)
    return run, newest(config, "projects/*/*.jsonl")


def json_lines(text: str) -> list[dict[str, Any]]:
    out = []
    for line in text.splitlines():
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict):
            out.append(value)
    return out


def compact_boundary(side: str, transcript: Path | None) -> bool:
    """Whether the run's transcript holds its side's compact-boundary record (eval/FORMAT.md)."""
    if transcript is None or not transcript.is_file():
        return False
    for record in json_lines(transcript.read_text(encoding="utf-8", errors="replace")):
        if side == "runtime" and record.get("kind") == "compaction":
            return True
        if side == "oracle" and record.get("type") == "system" \
                and record.get("subtype") == "compact_boundary":
            return True
    return False


def usage(result: dict[str, Any]) -> tuple[int, int]:
    u = result.get("usage") or {}
    total_in = sum(int(u.get(k) or 0) for k in ("input_tokens", "cache_creation_input_tokens",
                                                 "cache_read_input_tokens"))
    return total_in, int(u.get("output_tokens") or 0)


def majority(completed: list[bool]) -> bool:
    """The 2-of-3 majority rule of C001-NFR-016 (Q-evalsample-01)."""
    return sum(1 for c in completed if c) >= 2


def one_run(scenario: dict[str, Any], side: str, n: int, ctx: dict[str, Any]) -> dict[str, Any]:
    est = estimate(scenario, side)
    decision = budget.check(est, ctx["ledger"], ctx["ceiling"])
    ctx["log"].append(f"{scenario['id']} {side} run {n}: {decision.line()}")
    if not decision.allowed:
        raise CeilingReached(decision.line())
    if ctx["dry_run"]:
        return {"run": n, "outcome": "dry run"}
    work = ctx["work"] / f"{scenario['id']}-{side}-{n}"
    work.mkdir(parents=True)
    copy = repo.fresh_copy(scenario["dir"], work / "repo")
    if side == "runtime":
        run, transcript = run_runtime(scenario, copy, work, ctx["oxigent"])
    else:
        run, transcript = run_oracle(scenario, copy, work, ctx["claude"])
    (work / "stdout.jsonl").write_text(run.stdout, encoding="utf-8")
    (work / "stderr.txt").write_text(run.stderr, encoding="utf-8")
    results = [m for m in json_lines(run.stdout) if m.get("type") == "result"]
    result = results[-1] if results else {}
    tokens = usage(result)
    reported = result.get("total_cost_usd")
    spent = float(reported) if isinstance(reported, (int, float)) else budget.cost(
        budget.model_prices(scenario["model"]), *tokens)
    budget.append("eval", scenario["id"], side, scenario["model"], tokens[0], tokens[1], spent,
                  ctx["ledger"])
    if side == "oracle":
        source = api_key_source(run.stdout)
        if source != API_KEY_SOURCE:
            raise CredentialMismatch(f"{scenario['id']} oracle run {n} reported apiKeySource "
                                     f"{source!r}, not {API_KEY_SOURCE}")
    check = subprocess.run([sys.executable, str(scenario["dir"] / scenario["check"]), side,
                            str(transcript) if transcript else "", str(copy)],
                           capture_output=True, text=True, timeout=600)
    return {"run": n, "completed": check.returncode == 0, "exit": run.returncode,
            "compact_boundary": compact_boundary(side, transcript), "tokens": tokens,
            "cost_usd": round(spent, 6), "transcript": str(transcript) if transcript else None,
            "check_output": (check.stdout + check.stderr).strip()[-2000:], "work": str(work)}


def run_scenario(scenario: dict[str, Any], ctx: dict[str, Any]) -> dict[str, Any]:
    out: dict[str, Any] = {"scenario": scenario["id"], "model": scenario["model"],
                           "counted": scenario["counted"], "sides": {}}
    measured = {}
    for side in SIDES:
        runs = []
        for n in range(1, ctx["runs"] + 1):
            runs.append(one_run(scenario, side, n, ctx))
            # Done only once dispatched: a run the ceiling stopped stays in "not_done".
            ctx["pending"].remove((scenario["id"], side, n))
        out["sides"][side] = {"runs": runs}
        if not ctx["dry_run"]:
            measured[side] = max((r["tokens"] for r in runs), key=lambda t: t[0])
        # The majority rule needs the 3 runs of an evaluation; a format run (--runs 1, C001-T-109
        # and C001-T-110 step 4) records completion per run only and enters no metric.
        if not ctx["dry_run"] and ctx["runs"] == RUNS:
            out["sides"][side]["majority"] = majority([r["completed"] for r in runs])
    if measured and not scenario.get("expected_tokens_measured"):
        # CR-81: the scenario's first run replaces the seeded default with measured counts.
        big_in = max(t[0] for t in measured.values())
        big_out = max(t[1] for t in measured.values())
        scenario["expected_tokens"] = {s: {"input": big_in, "output": big_out} for s in SIDES}
        save_tokens(scenario)
    return out


def versions(claude: str) -> tuple[str | None, str]:
    try:
        claude_v = subprocess.run([claude, "--version"], capture_output=True, text=True,
                                  timeout=60).stdout.strip()
    except OSError:
        claude_v = None
    rev = subprocess.run(["git", "-C", str(ROOT), "log", "-1", "--format=%h", "--",
                          *PROMPT_VERSION_FILES], capture_output=True, text=True).stdout.strip()
    return claude_v, rev or "unknown"


def write_report(ctx: dict[str, Any], outcomes: list[dict[str, Any]], stopped: str | None) -> Path:
    counted = [o for o in outcomes if o.get("counted") and "majority" in o["sides"].get("oracle", {})]
    oracle_ok = [o for o in counted if o["sides"]["oracle"]["majority"]]
    both = [o for o in oracle_ok if o["sides"]["runtime"].get("majority")]
    report = {
        "date_utc": _dt.datetime.now(_dt.timezone.utc).isoformat(timespec="seconds"),
        "claude_version": ctx["claude_version"],
        "prompt_and_description_version": ctx["prompt_version"],
        "operator_platform": f"{platform.system()} {platform.release()} ({platform.machine()})",
        "runs_per_side": ctx["runs"],
        "ceiling_usd": ctx["ceiling"],
        "spent_usd": round(budget.spent(ctx["ledger"]), 6),
        "partial": stopped is not None,
        "stopped_by": stopped,
        "not_done": [f"{s} {side} run {n}" for s, side, n in ctx["pending"]],
        "metric": {"oracle_completed": len(oracle_ok), "runtime_also_completed": len(both),
                   "share": (len(both) / len(oracle_ok)) if oracle_ok else None},
        "outcomes": outcomes,
        "budget_log": ctx["log"],
    }
    REPORTS.mkdir(parents=True, exist_ok=True)
    stamp = _dt.datetime.now().strftime("%Y%m%d-%H%M%S")
    kind = ("partial-" if stopped else "") + ("dry-run-" if ctx["dry_run"] else "")
    path = REPORTS / f"eval-{kind}{stamp}.json"
    path.write_text(json.dumps(report, indent=2), encoding="utf-8")
    return path


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("scenarios", nargs="*")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--ledger", type=Path, default=budget.LEDGER)
    ap.add_argument("--oxigent", default=str(ROOT / "target" / "release" / "oxigent"))
    ap.add_argument("--claude", default="claude")
    ap.add_argument("--runs", type=int, default=RUNS,
                    help="runs per side: 3 for an evaluation, 1 for a format run (no majority)")
    args = ap.parse_args(argv)
    if args.runs < 1:
        ap.error("--runs must be at least 1")
    ids = sorted(p.name for p in SCENARIOS.iterdir() if (p / "scenario.json").is_file()) \
        if args.all else args.scenarios
    if not ids:
        ap.error("no scenario")
    scenarios = [load(i) for i in ids]
    claude_v, prompt_v = versions(args.claude) if not args.dry_run else (None, "dry run")
    if not args.dry_run:
        if not os.environ.get("ANTHROPIC_API_KEY"):
            print("stopped: ANTHROPIC_API_KEY is not set", file=sys.stderr)
            return 2
        if not claude_v or CLAUDE_VERSION not in claude_v:
            print(f"stopped: Claude Code {CLAUDE_VERSION} is required, found {claude_v}",
                  file=sys.stderr)
            return 2
        if not Path(args.oxigent).exists() and not Path(args.oxigent + ".exe").exists():
            print(f"stopped: no oxigent binary at {args.oxigent}", file=sys.stderr)
            return 2
    ctx = {"dry_run": args.dry_run, "ledger": args.ledger, "ceiling": budget.CEILING_USD,
           "oxigent": args.oxigent, "claude": args.claude, "log": [],
           "claude_version": claude_v, "prompt_version": prompt_v, "runs": args.runs,
           "pending": [(s["id"], side, n) for s in scenarios for side in SIDES
                       for n in range(1, args.runs + 1)]}
    budget.ensure_ledger(args.ledger)
    outcomes: list[dict[str, Any]] = []
    stopped = None
    with tempfile.TemporaryDirectory(prefix="oxigent-eval-") as tmp:
        ctx["work"] = Path(tmp)
        for scenario in scenarios:
            try:
                outcomes.append(run_scenario(scenario, ctx))
            except CeilingReached as e:
                stopped = f"over the ceiling: {e}"
                break
            except CredentialMismatch as e:
                stopped = f"credential: {e}"
                break
            print(f"{scenario['id']}: " + ", ".join(
                f"{side} {o.get('majority', 'dry run')}" for side, o in outcomes[-1]["sides"].items()))
        report = write_report(ctx, outcomes, stopped)
        if not args.dry_run:
            keep = REPORTS / (report.stem + "-runs")
            shutil.copytree(ctx["work"], keep, dirs_exist_ok=True)
    for line in ctx["log"]:
        print(line)
    print(f"report: {report}")
    return 4 if stopped else 0


if __name__ == "__main__":
    sys.exit(main())
