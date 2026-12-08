---
id: "C001-T-107"
title: "Oracle drivers, batch 1: the @oracle scenarios of CAP-01 to CAP-04"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-096]
implements: [C001-REQ-0132, C001-REQ-0207, C001-REQ-0220, C001-REQ-0302, C001-REQ-0303, C001-REQ-0319, C001-REQ-0425, C001-REQ-0433, C001-REQ-0453]
satisfies_ac: []
verified_by: [C001-TS-01061, C001-TS-02016, C001-TS-02070, C001-TS-03035, C001-TS-03046, C001-TS-04506, C001-TS-0459, C001-TS-0474]
components: [C001-COMP-015, C001-COMP-014]
risk_refs: [C001-RISK-003, C001-RISK-007, C001-RISK-015]
estimate: L
report: { commit: e707eae, completed_at: 2026-12-08, notes: "Oracle run 48021133127 outcomes recorded in parity-notes; D-060 (bd23fde) and D-061 (3d08775, e707eae) fixed with failing-first tests; ci 48032350356 green" }
---

# C001-T-107 — Oracle drivers, batch 1: the @oracle scenarios of CAP-01 to CAP-04

## Intent

Write one driver per `@oracle` scenario of CAP-01 to CAP-04 in the format of C001-T-096, run each
against both sides and record every outcome as a match or a parity note.

- **Scenarios:** the 8 scenarios in `verified_by`; they extend C001-TC-099.
- **Scenario sweep 2026-12-06:**
  - SW-C-02: every dispatch goes through the cost estimate and the shared $80 ceiling of
    C001-T-096; a run stopped by the ceiling leaves a partial report, and the scenarios not run stay
    without an outcome.
  - SW-C-04: each driver names the tool call its scenario needs. The runner checks both
    transcripts for it, with up to 2 retries per side, and records "precondition not reached" when
    it is still missing.
  - SW-C-06 (C001-TS-02016): the environment key would outrank the key helper, so the driver
    removes `ANTHROPIC_API_KEY` and `ANTHROPIC_AUTH_TOKEN` on both sides. The gateway records
    header names and the credential fingerprint, so the outcome shows that the helper's key was sent.
  - SW-C-07 (C001-TS-02070, C001-TS-03046): Claude Code offers custom tools only through MCP
    servers. The C001-TS-02070 driver gives the oracle side an MCP `echo` server fixture and the SDK
    side the same tool as a custom tool. C001-TS-03046 has no oracle counterpart: its driver runs the
    SDK side only and records the SDK's real-API outcome in the parity notes with the statement "no
    oracle counterpart".
  - SW-C-09 (C001-TS-0474): a copy resets modification times, so the driver's per-side setup hook
    sets them on the fresh copy and checks them before the invocation.
- **DoD:** C001-DOD-013 (part).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `oracle/drivers/` › one driver per scenario in `verified_by` | Fixture repository, invocations, observable outcome, needed tool call; C001-TS-02016 with the key variables removed; C001-TS-0474 with its setup hook; C001-TS-03046 SDK side only |
| add | `oracle/fixtures/mcp-echo/` › MCP `echo` server fixture | The oracle side's form of the custom `echo` tool of C001-TS-02070 (SW-C-07) |
| modify | `docs/parity-notes.md` › outcome per scenario | Match, parity note or "precondition not reached" with evidence; C001-TS-03046 with "no oracle counterpart" |
| modify | `crates/oxigent-core/src/session/mod.rs`, `crates/oxigent/src/start.rs` › the `allow_large` refusal of the Read tool | D-060 (closed), fixed under P-01's standing approval (mailbox cnd-0036): the `allow_large` refusal is sized against the remaining context of the session (C001-REQ-0453). Regression test `crates/oxigent-it/tests/read_remaining.rs`. Built in bd23fde |
| modify | `crates/oxigent-core/src/session/mod.rs`, `crates/oxigent-tools/src/web_fetch/tool.rs`, `crates/oxigent-tools/src/web_search.rs` › request pricing | D-061 (closed), fixed under P-01's standing approval (mailbox cnd-0036): each request is priced by the model the SDK sent it to (C001-REQ-0232). Regression test `crates/oxigent-it/tests/cost_model_id.rs`; the note in `oracle/spend-ledger.md`. Built in 3d08775 |
| modify | `crates/oxigent/tests/settings_merge.rs` › the C001-TS-0816 test | Follows D-061 (mailbox cnd-0036): the test filters out the `model.price_missing` warning of its unpriced model, to tell it apart from the key warnings. Built in e707eae; reverted by C001-T-034 under D-062 (51ba18b), which makes the test select a priced model |

## Preconditions

- C001-T-096 done.

## Step outline (no production code)

1. Write each driver; reuse fixture repositories where scenarios share one; name the needed tool call in each.
2. Write the MCP `echo` fixture and the C001-TS-02070 driver; write the C001-TS-03046 driver for the SDK side only.
3. Run each driver on both sides through the `oracle` workflow, within the shared ceiling.
4. Record each outcome; a difference that a requirement does not allow is a defect (`sdd defect add`), not a parity note; "precondition not reached" is neither.

## Verification

- `oracle/run.sh` with each scenario ID of `verified_by` on an operator machine, or the `oracle` workflow

## Done when

- [ ] Every scenario in `verified_by` has a recorded outcome in `docs/parity-notes.md` (C001-DOD-013), C001-TS-03046 with "no oracle counterpart"
- [ ] The spend ledger holds every dispatch of this task
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
