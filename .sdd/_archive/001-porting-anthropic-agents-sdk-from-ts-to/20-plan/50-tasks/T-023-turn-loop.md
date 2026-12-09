---
id: "C001-T-023"
title: "Turn loop: tool-use cycle, stop reasons and thinking blocks"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-014, C001-T-019, C001-T-022]
implements: [C001-REQ-0104, C001-REQ-0105, C001-REQ-0106, C001-REQ-0107, C001-REQ-0108, C001-REQ-0109, C001-REQ-0110, C001-REQ-0121, C001-REQ-0220, C001-REQ-0225]
satisfies_ac: []
verified_by: [C001-TS-01006, C001-TS-01007, C001-TS-01009, C001-TS-01010, C001-TS-01011, C001-TS-01012, C001-TS-01013, C001-TS-01014, C001-TS-01016, C001-TS-01018, C001-TS-01020, C001-TS-01040, C001-TS-01041, C001-TS-02038, C001-TS-02039, C001-TS-01038, C001-TS-01049, C001-TS-01102]
components: [C001-COMP-003]
risk_refs: []
estimate: L
report: { commit: 2bfc0e2, completed_at: 2026-11-30, notes: "turn loop with tool rounds, every stop reason, thinking blocks byte-identical, unanswered calls; 18 scenarios" }
---

# C001-T-023 — Turn loop: tool-use cycle, stop reasons and thinking blocks

## Intent

Drive a turn: send the request, emit one assistant message per content block, on `tool_use` run
the calls and answer every call once in one user message, continue until `end_turn`; handle
`max_tokens` (no tool calls run), `pause_turn`, refusal without fallback and unknown stop reasons;
return thinking blocks unchanged within the turn; end the turn after a failed request.

- **Interfaces:** C001-IF-014 §3, §5; C001-IF-002 §3, §5; `40-domain/state-machines.md` §1.
- **Oracle:** C001-TS-01015 and C001-TS-02070 run in C001-T-096.
- **Session scenarios (`60-test-plan.md` §8, critic CR-12):** this task writes and runs the C001-T-023 extension of C001-TC-017 (`session_stream.rs`): C001-TS-01038 (from C001-T-006), C001-TS-01049 and C001-TS-01102 (from C001-T-019) need tool rounds, stop reasons and a turn ended by a failed request, which this is the first task to have.
- **Scenarios run elsewhere:** the failures over HTTP (C001-TS-02050, C001-TS-02051, C001-TS-02072) run in the C001-T-115 extension of C001-TC-021, C001-TS-01008 in C001-TC-041 (deny rule, C001-T-043), C001-TS-01017 in C001-TC-027 (max-turns limit, C001-T-029) and C001-TS-01019 in C001-TC-023 (fallback list, C001-T-025). The custom-tool and dispatch scenarios that the turn driver makes runnable (the extensions of C001-TC-018 and C001-TC-020) are split into C001-T-113 to keep this task within the L cap (critic CR-14).
- **DoD:** C001-DOD-001, C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/session/turn.rs` › turn driver | Request–response cycle and stop-reason handling |
| add | `crates/oxigent-core/src/session/assemble.rs` › block-to-message production | One assistant message per content block |
| add | `crates/oxigent-core/tests/turn_loop.rs` › tests with the mocked model client | Every stop reason |
| modify | `crates/oxigent-core/tests/session_stream.rs` › session tests (created by C001-T-019) | Extension of C001-TC-017: C001-TS-01038, C001-TS-01049, C001-TS-01102 |

## Preconditions

- C001-T-014, C001-T-019 and C001-T-022 done.

## Step outline (no production code)

1. Assemble the request from conversation state through C001-T-014.
2. Produce one assistant message per completed content block (C001-REQ-0121).
3. On `tool_use`, dispatch through C001-T-022 and answer all calls in one user message, one result per call (C001-REQ-0104, C001-REQ-0105).
4. Map stop reasons: `end_turn` ends; `max_tokens` ends without running the response's calls (C001-REQ-0107); `pause_turn` continues (C001-REQ-0108); refusal with no fallback ends (C001-REQ-0109); unknown ends with the error result of C001-REQ-0110.
5. Keep thinking and redacted thinking blocks byte-identical in later requests of the same turn (C001-REQ-0220).
6. After a final request failure, end the turn with the result of C001-REQ-0225.
7. Extend `session_stream.rs` with C001-TS-01038, C001-TS-01049 and C001-TS-01102 as written.

## Verification

- `cargo test -p oxigent-core --test turn_loop`
- `cargo test -p oxigent-core --test session_stream`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-002)
- [ ] Progress reported
