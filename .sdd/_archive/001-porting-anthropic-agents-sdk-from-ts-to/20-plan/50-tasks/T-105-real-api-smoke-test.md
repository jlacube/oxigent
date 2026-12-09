---
id: "C001-T-105"
title: "Opt-in smoke test against the real Messages API"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-027]
implements: [C001-REQ-0201]
satisfies_ac: []
verified_by: [C001-TS-02001]
components: [C001-COMP-002, C001-COMP-014]
risk_refs: [C001-RISK-007, C001-RISK-017]
estimate: S
report: { commit: f1b9b80, completed_at: 2026-11-30, notes: "Real-API smoke passed locally (2/2, Opus 5.5); observed event and delta types all present in the sse fixtures, no mock drift" }
---

# C001-T-105 — Opt-in smoke test against the real Messages API

## Intent

Check the in-house model client against the real Messages API long before the oracle runs of
C001-M-07, so that a drift between the mock server of C001-T-012 and the real request and event
shapes surfaces at the C001-M-02 tag (C001-RISK-007). One `query()` with one short prompt and one
custom-tool round goes through the public facade with a real key. The same harness later runs the
opt-in check of server-side WebSearch for C001-T-065 (scope assumption C001-AS-04, C001-RISK-017).

- **Secrets:** the same handling as the `oracle` job: `ANTHROPIC_API_KEY` from a repository secret or the operator's environment, never echoed, never on pull requests.
- **DoD:** feeds C001-DOD-013 (early evidence; the oracle remains the record).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/real_api_smoke.rs` › `#[ignore = "real-api"]` tests | One text turn and one custom-tool round; asserts the stream ends with a success result and every raw event type is known or passed through |
| add | `.github/workflows/api-smoke.yml` › job `api-smoke` (manual dispatch with secrets) | Runs the ignored tests with `--ignored real_api_`; uploads the raw event log with header values redacted |

## Preconditions

- C001-T-027 done; an API key available to the operator named by P-01.

## Step outline (no production code)

1. Write the two ignored tests against the public `query()` with the default base URL.
2. Record every raw event type seen; fail on a request rejected by the API or on an event shape the client cannot parse.
3. Add the manual workflow; document the run in the C001-M-02 release procedure (`75-rollout.md`).
4. Compare the recorded event types with the `sse` fixtures of C001-T-012; a difference is a defect against the mock (`sdd defect add`).

## Verification

- Manual dispatch of the `api-smoke` workflow, or `cargo test -p oxigent-it --test real_api_smoke -- --ignored` on an operator machine

## Done when

- [ ] The smoke run passed once against the real API and its event log is attached to the C001-M-02 tag
- [ ] No pull-request job needs the secret
- [ ] Progress reported
