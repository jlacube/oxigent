---
id: "C001-T-037"
title: "Permission rule grammar, rule sources and rule validation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-007]
implements: [C001-REQ-0714, C001-REQ-0719, C001-REQ-0720, C001-REQ-0723, C001-REQ-0724, C001-REQ-0725]
satisfies_ac: []
verified_by: [C001-TS-0722, C001-TS-0728, C001-TS-0729, C001-TS-0732, C001-TS-0733, C001-TS-0734]
components: [C001-COMP-005, C001-COMP-001]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-037 — Permission rule grammar, rule sources and rule validation

## Intent

Parse permission rules by the grammar of C001-IF-011 §2 into `PermissionRule` (`FromStr`, also used
by the CLI flags), keep rules per source layer and behaviour, accept `*` as the tool name only in
deny and ask rules, support parameter-level deny and ask rules, warn about rules that cannot match,
and fail the query on invalid rules in options.

- **Interfaces:** C001-IF-011 §1 to §3; C001-IF-002 §6; C001-IF-001 §8.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-protocol/src/permission.rs` › `impl FromStr for PermissionRule` | Grammar of C001-IF-011 §2 |
| add | `crates/oxigent-core/src/permission/rules.rs` › layered rule set | Per source and behaviour |
| add | `crates/oxigent-core/tests/rule_grammar.rs` › tests and property tests | Every grammar case, no panic on any string |

## Preconditions

- C001-T-007 done.

## Step outline (no production code)

1. Implement the parser with precise error messages; property-test it on arbitrary strings.
2. Store rules per layer (C001-REQ-0714); reject a `*` tool name in allow rules (C001-REQ-0719, C001-REQ-0720).
3. Represent parameter-level rules (C001-REQ-0724).
4. Emit the cannot-match warning (C001-REQ-0723); invalid option rules give a typed error (C001-REQ-0725).

## Verification

- `cargo test -p oxigent-protocol permission`
- `cargo test -p oxigent-core --test rule_grammar`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-007)
- [ ] Progress reported
