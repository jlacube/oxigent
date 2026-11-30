#!/usr/bin/env python3
"""p95 of SDK-side time per agent step from the criterion samples (C001-T-104, information only).

Reads target/criterion/agent_step/<scenario>/new/sample.json. Each sample is `iters` measured
steps with a summed `times` value in nanoseconds; the per-step time of a sample is times / iters.
Prints the p95 over the samples of each scenario and writes them to
target/criterion/agent_step/p95.json, uploaded with the bench report. C001-T-089 replaces this
with the gating p95 reporter (5 ms budget of C001-NFR-001).
"""

import json
import math
import pathlib
import sys

ROOT = pathlib.Path("target/criterion/agent_step")


def p95(values):
    ordered = sorted(values)
    rank = max(0, math.ceil(0.95 * len(ordered)) - 1)
    return ordered[rank]


def main():
    if not ROOT.is_dir():
        print(f"notice: {ROOT} not found; run cargo bench -p oxigent-core --bench agent_step first")
        return 0
    report = {}
    for scenario in sorted(p for p in ROOT.iterdir() if (p / "new" / "sample.json").is_file()):
        sample = json.loads((scenario / "new" / "sample.json").read_text())
        per_step = [t / n for t, n in zip(sample["times"], sample["iters"]) if n]
        value_us = p95(per_step) / 1000.0
        report[scenario.name] = {"p95_us": round(value_us, 3), "samples": len(per_step)}
        print(f"agent_step/{scenario.name}: p95 {value_us:.3f} us per step over {len(per_step)} samples")
    (ROOT / "p95.json").write_text(json.dumps(report, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
