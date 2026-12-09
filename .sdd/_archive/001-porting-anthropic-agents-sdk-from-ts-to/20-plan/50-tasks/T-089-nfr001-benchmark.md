---
id: "C001-T-089"
title: "NFR-001 benchmark: SDK overhead per agent step"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-043, C001-T-047, C001-T-066, C001-T-069, C001-T-074, C001-T-102, C001-T-104]
implements: [C001-NFR-001, C001-REQ-1001, C001-REQ-0318]
satisfies_ac: []
verified_by: [C001-TC-091]
components: [C001-COMP-003, C001-COMP-004, C001-COMP-005, C001-COMP-008]
risk_refs: [C001-RISK-026]
estimate: M
report: { commit: 6bae547, completed_at: 2026-12-06, notes: "Dispatched ci 47680453366 (PR run 47680454758 green): bench gate passed on Linux, p95 per step a 384.0 us, b 305.5 us, c 340.4 us, d 306.2 us (budget 5 ms). Info: macOS a 4333.9, b 1269.2, c 1103.4, d 1175.3 us; Windows a 7734.9, b 4211.1, c 3924.1, d 3911.0 us. Local Windows dev machine 39-49 ms, almost all transcript file creation per query (settings+engine ~0.6 ms). Gate red run on a fixture (missing c/d and a 6 ms sample: exit 1)." }
---

# C001-T-089 — NFR-001 benchmark: SDK overhead per agent step

## Intent

Measure the SDK-side time per agent step with criterion and the mocked model client, release build,
persistence on and rules from three settings layers, in the four scenarios of C001-NFR-001: text
only; one tool call through permission and dispatch; four concurrent read-only calls; a step with
the compaction threshold check and no summary.

- **NFR:** C001-NFR-001 (≤ 5 ms p95 per scenario on the CI Linux runner).
- **Scenario drop (scenario sweep 2026-12-06, SW-B-01):** C001-TS-1001 and C001-TS-03032
  contradict the method data of C001-NFR-001, so this task no longer lists them; they run in
  C001-T-074 (and C001-T-104) and C001-T-113. The task is verified by the benchmark itself
  (C001-TC-091).
- **p95 (SW-B-02):** criterion keeps batch means, so the p95 is taken over the criterion samples,
  each a batch mean (C001-NFR-001 Metric).
- **DoD:** C001-DOD-014.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/benches/agent_step.rs` › four criterion benchmarks (started by C001-T-104 with (a) and (b)) | Adds (c) and (d); persistence on and rules from three settings layers in every scenario; no-op tools; model latency zero |
| modify | `.github/workflows/ci.yml` › job `bench` (created by C001-T-102) | Add the p95 reporter over the raw samples and the 5 ms gate on Linux; macOS and Windows report for information only |

## Preconditions

- C001-T-043, C001-T-047, C001-T-066, C001-T-069, C001-T-074, C001-T-102 and C001-T-104 done.

## Step outline (no production code)

1. Build a fixture session: three settings layers with rules, persistence on, temporary storage directory.
2. Script the mocked model client for each scenario; register no-op tools.
3. Report p95 per scenario over the criterion samples (each a batch mean); fail the job above 5 ms on Linux.
4. Archive the report as the C001-DOD-014 evidence.

## Verification

- `cargo bench -p oxigent-core --bench agent_step`

## Done when

- [ ] Each scenario reports p95 ≤ 5 ms on the CI Linux runner (C001-DOD-014)
- [ ] The `bench` job gates on the Linux p95 of all four scenarios
- [ ] Progress reported
