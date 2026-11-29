---
id: "C001-T-026"
title: "Context account and the effective compaction threshold"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-010, C001-T-019]
implements: [C001-REQ-1002, C001-REQ-1016, C001-REQ-1017, C001-REQ-1018]
satisfies_ac: []
verified_by: [C001-TS-1005, C001-TS-1006, C001-TS-1007, C001-TS-1008, C001-TS-1048, C001-TS-1049, C001-TS-1050, C001-TS-1051, C001-TS-1052, C001-TS-1053, C001-TS-1054, C001-TS-1055]
components: [C001-COMP-008]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-026 — Context account and the effective compaction threshold

## Intent

Track the context size after each response and compute the effective compaction threshold per
model: the model table default, a configured threshold capped at that default, and rejection of a
configured value below 100 000 tokens. Supply the remaining context and the 4-bytes-per-token
estimate of C001-IF-012 §3 to the Read tool (C001-T-056). The compaction itself is C001-T-074.

- **Interfaces:** C001-IF-012 §3; C001-IF-015; C001-IF-007 (threshold settings key).
- **DoD:** C001-DOD-010, C001-DOD-014 (scenario d of the benchmark).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/context/account.rs` › `ContextAccount` | Size from usage, threshold, remaining context, token estimate |
| add | `crates/oxigent-core/tests/context_account.rs` › tests | Defaults, configured value, cap, rejection |

## Preconditions

- C001-T-010 and C001-T-019 done. The settings-key source of the threshold is connected by C001-T-034.

## Step outline (no production code)

1. Compute context size from the last response's usage (input plus cache tokens plus output).
2. Default threshold from the model table (C001-REQ-1002); configured threshold from option or settings (C001-REQ-1016), capped at the default (C001-REQ-1018).
3. Reject a configured threshold below 100 000 at options validation (C001-REQ-1017); a settings value below it is skipped with a warning by the settings validation.
4. Expose a cheap "threshold reached" check for the turn loop.

## Verification

- `cargo test -p oxigent-core context::account`
- `cargo test -p oxigent-core --test context_account`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-010)
- [ ] Progress reported
