#!/usr/bin/env python3
"""p95 of SDK-side time per agent step from the criterion samples, and the 5 ms gate of
C001-NFR-001 (C001-TC-091; C001-T-104 started it, C001-T-089 adds the gate).

Reads <root>/<scenario>/new/sample.json for each of the four scenarios of the NFR's method
(root: target/criterion/agent_step). Each sample is `iters` measured steps with a summed `times`
value in nanoseconds, so the per-step time of a sample is times / iters: a batch mean. Prints the
p95 over the samples of each scenario and writes them to <root>/p95.json, uploaded with the bench
report as the C001-DOD-014 evidence.

Usage: bench_p95.py [--gate] [root]

With --gate (the Linux runner), exits 1 when a scenario is missing or its p95 is above 5 ms.
Without it (macOS and Windows, information only), a missing scenario or a p95 above the budget is
printed as a notice and the exit status is 0.
"""

import json
import math
import pathlib
import sys

SCENARIOS = (
    "a_text_only",
    "b_one_tool_call",
    "c_four_concurrent_read_only_calls",
    "d_compaction_check_no_summary",
)
BUDGET_US = 5000.0


def p95(values):
    ordered = sorted(values)
    rank = max(0, math.ceil(0.95 * len(ordered)) - 1)
    return ordered[rank]


def main(argv):
    gate = "--gate" in argv
    paths = [a for a in argv if a != "--gate"]
    root = pathlib.Path(paths[0] if paths else "target/criterion/agent_step")
    problems = []
    report = {}
    for name in SCENARIOS:
        path = root / name / "new" / "sample.json"
        if not path.is_file():
            problems.append(f"agent_step/{name}: no samples at {path}")
            continue
        sample = json.loads(path.read_text())
        per_step = [t / n for t, n in zip(sample["times"], sample["iters"]) if n]
        if not per_step:
            problems.append(f"agent_step/{name}: no samples at {path}")
            continue
        value_us = p95(per_step) / 1000.0
        report[name] = {"p95_us": round(value_us, 3), "samples": len(per_step)}
        print(f"agent_step/{name}: p95 {value_us:.3f} us per step over {len(per_step)} samples")
        if value_us > BUDGET_US:
            problems.append(f"agent_step/{name}: p95 {value_us:.3f} us is above {BUDGET_US:.0f} us")
    if root.is_dir():
        (root / "p95.json").write_text(json.dumps(report, indent=2) + "\n")
    for problem in problems:
        print(("error: " if gate else "notice: ") + problem)
    if gate and problems:
        return 1
    if gate:
        print(f"C001-NFR-001: every scenario at or below {BUDGET_US:.0f} us p95")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
