---
id: "C001-T-014"
title: "Request assembly: thinking, effort and prompt caching"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-009, C001-T-010]
implements: [C001-REQ-0216, C001-REQ-0217, C001-REQ-0218, C001-REQ-0219, C001-REQ-0227, C001-REQ-0228, C001-REQ-0229, C001-REQ-0238]
satisfies_ac: []
verified_by: [C001-TC-012]
components: [C001-COMP-002]
risk_refs: []
estimate: M
report: { commit: bbb7c9c, completed_at: 2026-11-29, notes: "request builder with prefix order, two ephemeral markers, thinking/effort defaults and leave-out; golden bodies via mock log" }
---

# C001-T-014 — Request assembly: thinking, effort and prompt caching

## Intent

Assemble each Messages API request body per C001-IF-014 §3 and §4: model, system prompt, tool
definitions and messages in a stable prefix order; thinking (adaptive by default where the model
offers it, budget of at least 1024 tokens); effort; cache breakpoints with the 5-minute lifetime;
thinking and effort left out where the model table says they are unsupported.

- **Interfaces:** C001-IF-014 §3, §4; C001-IF-001 §4; C001-IF-015.
- **Note:** re-check the C001-IF-014 "verify" items (effort field placement) against live documentation (C001-ADR-001 follow-up 2).
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** the multi-request and `Client` scenarios run in the C001-T-116 extension of C001-TC-012 (`request_shape.rs`), C001-TS-02081 in C001-TC-025 (C001-T-114) and C001-TS-02054 in C001-TC-074 (C001-T-073); this task owns the golden bodies of C001-TC-012.
- **Spec revision of 2026-12-02 (Q-modeltable-01, defect D-002):** disabled thinking now follows the per-model `thinking.disabled` rule of C001-IF-015 (C001-REQ-0219); the change and C001-TS-02095, C001-TS-02096 are C001-T-127. The task stays done.
- **DoD:** C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/request.rs` › request builder | Prefix order, thinking, effort, breakpoints |
| add | `crates/oxigent-model/tests/request.rs` › golden request bodies | Golden request bodies per thinking, effort, unsupported-parameter and cache-marker case (module level) |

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

- [ ] The golden bodies of C001-TC-012 pass on Linux, macOS and Windows (thinking modes and budget, effort, unsupported parameters dropped, at most 4 cache markers, none with the 1-hour lifetime); its scenarios count through C001-TC-025, the C001-T-116 extension and C001-TC-074 (C001-DOD-002)
- [ ] Two consecutive requests of one session share a byte-identical prefix up to the last breakpoint
- [ ] Progress reported
