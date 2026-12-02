---
id: "C001-T-056"
title: "Read tool: token limits and context-window sizing"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-026, C001-T-055]
implements: [C001-REQ-0404, C001-REQ-0405, C001-REQ-0406, C001-REQ-0407, C001-REQ-0453]
satisfies_ac: []
verified_by: [C001-TS-0410, C001-TS-0411, C001-TS-0412, C001-TS-0413, C001-TS-0414, C001-TS-0415, C001-TS-0416, C001-TS-0417, C001-TS-04501, C001-TS-04502, C001-TS-04503, C001-TS-04504, C001-TS-04505]
components: [C001-COMP-011, C001-COMP-008]
risk_refs: []
estimate: L
report: { commit: "1e56341", completed_at: 2026-12-01, notes: "Read tool token limits and context-window sizing; CI green on cb66691" }
---

# C001-T-056 — Read tool: token limits and context-window sizing

## Intent

Apply the Read tool's size rules: refuse a range above the per-call token limit, refuse an
oversized whole-file read, return a partial view of a long whole-file read, and size a large read
against the remaining context window supplied by the context account (C001-T-026), refusing it
above that window.

- **Interfaces:** C001-IF-012 §3, §4; C001-IF-015 (context window).
- **Oracle:** C001-TS-04506 runs in C001-T-096.
- **Size (critic CR-20):** L (was M): 13 scenarios, above the 12-scenario limit of M in the sizing rule of `10-strategy.md` §6.
- **DoD:** C001-DOD-004.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/read/limits.rs` › size checks | Token estimate of 4 bytes per token |
| add | `crates/oxigent-tools/tests/read_limits.rs` › tests | Every scenario |

## Preconditions

- C001-T-026 and C001-T-055 done.

## Step outline (no production code)

1. Estimate tokens per C001-IF-012 §3; refuse ranges above the limit (C001-REQ-0404).
2. Refuse oversized whole-file reads (C001-REQ-0405); return the partial view of C001-REQ-0406 for long files.
3. Size large reads against the remaining context (C001-REQ-0407) and refuse them above it (C001-REQ-0453).

## Verification

- `cargo test -p oxigent-tools --test read_limits`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-004)
- [ ] Progress reported
