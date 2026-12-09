---
id: "C001-T-129"
title: "Rule grammar scenarios after the revision: balanced parentheses and the allow-star check"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-119]
implements: [C001-REQ-0720, C001-REQ-0725]
satisfies_ac: []
verified_by: [C001-TS-0729, C001-TS-0734, C001-TS-07503]
components: [C001-COMP-005, C001-COMP-001]
risk_refs: []
estimate: S
report: { commit: ba7e3d9, completed_at: 2026-12-02, notes: "TS-0729, TS-0734 revised rows and TS-07503 pass as built; module grammar table extended" }
---

# C001-T-129 — Rule grammar scenarios after the revision

## Intent

The spec revision of 2026-12-02 recorded two rule-grammar points as C001-T-037 built them: a
specifier runs from the first `(` to the `)` that balances it, which must be the last character
(Q-ruleparens-01, C001-IF-011 §2 "Parentheses"), and the allow-rule star check runs on the rule
text before the grammar, so only `*` alone is a tool name (Q-ratifycode-01, C001-IF-011 §2,
C001-REQ-0720). C001-TS-0729 and C001-TS-0734 gained rows and C001-TS-07503 is new. C001-T-037 and
C001-T-119 are done, so the changed scenarios move here from C001-T-119 and run as written with the
same harness.

- **Interfaces:** C001-IF-011 §2; C001-IF-001 §3 (ERR-CFG-011), §8.
- **Scenarios:** C001-TS-0729 (row `Web*(x`), C001-TS-0734 (rows `Bash(echo ( )`, `Bash(echo ))`, deny and ask `Web*`), C001-TS-07503 (a deny rule `Bash(echo (x))` parses and denies the Bash call `echo (x)`, which does not parse as Bash, C001-REQ-0729).
- **Parts:** the options builder, the programmatic settings, the engine, the callback and the Bash analysis are all in the closure of C001-T-119; built-in tools are stub tools under their names (`60-test-plan.md` §8 rule 3).
- **No code change expected.** A failing row is a defect in `crates/oxigent-protocol/src/permission.rs` or `crates/oxigent-core/src/permission/rules.rs`, fixed there with the C001-T-037 module-level test extended.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/tests/rule_grammar.rs` › tests (created by C001-T-037, extended by C001-T-119) | Every row of C001-TS-0729 and C001-TS-0734 as revised, and C001-TS-07503, with the recording permission handler and the mocked model client |

## Preconditions

- C001-T-119 done (through it C001-T-036, C001-T-037, C001-T-039, C001-T-043 to C001-T-046).

## Step outline (no production code)

1. Add the `Web*(x` row of C001-TS-0729: ignored with one warning naming the rule, the callback asked.
2. Add the four new rows of C001-TS-0734: each fails the query with the typed invalid-rule error naming the rule, and the mocked model client receives no request.
3. Write C001-TS-07503: the query starts, the first model request is sent and the Bash call `echo (x)` is denied by the rule whose specifier is its whole text.
4. Extend the module-level grammar table of C001-TC-035 with the same parenthesis cases.

## Verification

- `cargo test -p oxigent-core --test rule_grammar`
- `cargo test -p oxigent-protocol permission`

## Done when

- [ ] C001-TS-0729, C001-TS-0734 and C001-TS-07503 pass on Linux, macOS and Windows; the other scenarios of C001-TC-035 still pass (C001-DOD-007)
- [ ] Progress reported
