---
id: "C001-T-089"
title: "NFR-001 benchmark: SDK overhead per agent step"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-043, C001-T-047, C001-T-066, C001-T-069, C001-T-074, C001-T-102, C001-T-104]
implements: [C001-NFR-001, C001-REQ-1001, C001-REQ-0318]
satisfies_ac: []
verified_by: [C001-TS-1001, C001-TS-03032]
components: [C001-COMP-003, C001-COMP-004, C001-COMP-005, C001-COMP-008]
risk_refs: [C001-RISK-026]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-089 — NFR-001 benchmark: SDK overhead per agent step

## Intent

Measure the SDK-side time per agent step with criterion and the mocked model client, release build,
persistence on and rules from three settings layers, in the four scenarios of C001-NFR-001: text
only; one tool call through permission and dispatch; four concurrent read-only calls; a step with
the compaction threshold check and no summary.

- **NFR:** C001-NFR-001 (≤ 5 ms p95 per scenario on the CI Linux runner).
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
3. Report p95 per scenario; fail the job above 5 ms on Linux.
4. Archive the report as the C001-DOD-014 evidence.

## Verification

- `cargo bench -p oxigent-core --bench agent_step`

## Done when

- [ ] Each scenario reports p95 ≤ 5 ms on the CI Linux runner (C001-DOD-014)
- [ ] The `bench` job gates on the Linux p95 of all four scenarios
- [ ] Progress reported
