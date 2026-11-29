---
id: "C001-T-014"
title: "Request assembly: thinking, effort and prompt caching"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-009, C001-T-010]
implements: [C001-REQ-0216, C001-REQ-0217, C001-REQ-0218, C001-REQ-0219, C001-REQ-0227, C001-REQ-0228, C001-REQ-0229, C001-REQ-0238]
satisfies_ac: []
verified_by: [C001-TS-02033, C001-TS-02034, C001-TS-02035, C001-TS-02036, C001-TS-02037, C001-TS-02054, C001-TS-02055, C001-TS-02056, C001-TS-02057, C001-TS-02058, C001-TS-02081, C001-TS-02082]
components: [C001-COMP-002]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-014 — Request assembly: thinking, effort and prompt caching

## Intent

Assemble each Messages API request body per C001-IF-014 §3 and §4: model, system prompt, tool
definitions and messages in a stable prefix order; thinking (adaptive by default where the model
offers it, budget of at least 1024 tokens); effort; cache breakpoints with the 5-minute lifetime;
thinking and effort left out where the model table says they are unsupported.

- **Interfaces:** C001-IF-014 §3, §4; C001-IF-001 §4; C001-IF-015.
- **Note:** re-check the C001-IF-014 "verify" items (effort field placement) against live documentation (C001-ADR-001 follow-up 2).
- **DoD:** C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/request.rs` › request builder | Prefix order, thinking, effort, breakpoints |
| add | `crates/oxigent-model/tests/request.rs` › golden request bodies | One golden JSON per scenario |

## Preconditions

- C001-T-009 and C001-T-010 done.

## Step outline (no production code)

1. Build the body in a fixed order so the prefix is byte-stable across turns (C001-REQ-0227).
2. Place cache breakpoints per C001-IF-014 §4 with the 5-minute lifetime (C001-REQ-0228, C001-REQ-0229).
3. Map the thinking option (off, adaptive, budget) and default to adaptive where supported (C001-REQ-0216, C001-REQ-0217); reject a budget below 1024 at options validation (C001-REQ-0238, error surfaced by C001-T-027).
4. Map the effort option; omit thinking or effort for models that lack them (C001-REQ-0218, C001-REQ-0219).
5. Golden tests through the mocked model client's request log.

## Verification

- `cargo test -p oxigent-model request`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002)
- [ ] Two consecutive requests of one session share a byte-identical prefix up to the last breakpoint
- [ ] Progress reported
