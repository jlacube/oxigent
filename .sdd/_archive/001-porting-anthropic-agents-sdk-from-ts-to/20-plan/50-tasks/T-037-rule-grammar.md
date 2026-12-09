---
id: "C001-T-037"
title: "Permission rule grammar, rule sources and rule validation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-007]
implements: [C001-REQ-0714, C001-REQ-0719, C001-REQ-0720, C001-REQ-0723, C001-REQ-0724, C001-REQ-0725]
satisfies_ac: []
verified_by: [C001-TC-035]
components: [C001-COMP-005, C001-COMP-001]
risk_refs: []
estimate: M
report: { commit: bbfe98e, completed_at: 2026-11-30, notes: "FromStr for PermissionRule, layered RuleSet with ignore warnings, param rules, ERR-CFG-011 in the options builder; allow-star check precedes the grammar (TS-0729)" }
---

# C001-T-037 — Permission rule grammar, rule sources and rule validation

## Intent

Parse permission rules by the grammar of C001-IF-011 §2 into `PermissionRule` (`FromStr`, also used
by the CLI flags), keep rules per source layer and behaviour, accept `*` as the tool name only in
deny and ask rules, support parameter-level deny and ask rules, warn about rules that cannot match,
and fail the query on invalid rules in options.

- **Interfaces:** C001-IF-011 §1 to §3; C001-IF-002 §6; C001-IF-001 §8.
- **Scenarios run elsewhere (ordering gap found by the test designer; `60-test-plan.md` §8):** the rule scenarios read rules from settings files and the programmatic layer and end in a permission outcome, or fail the query through the options builder; the settings tasks, the engine (C001-T-043) and the callback (C001-T-045) all come after this task. C001-TS-0722, C001-TS-0728, C001-TS-0729, C001-TS-0732, C001-TS-0733 and C001-TS-0734 therefore run as written in C001-T-119 (permission scenarios, batch 1). This task owns the module-level part of C001-TC-035: the grammar table, the layered rule set and the property test.
- **Spec revision of 2026-12-02:** the spec records two points as built: balanced parentheses in a specifier (Q-ruleparens-01, C001-IF-011 §2 "Parentheses") and the allow-rule star check before the grammar (Q-ratifycode-01, C001-REQ-0720). The revised rows of C001-TS-0729 and C001-TS-0734 and the new C001-TS-07503 run in C001-T-129; `From<RuleParseError> for oxigent::Error` (C001-IF-001 §13) is added by C001-T-132. The task stays done.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-protocol/src/permission.rs` › `impl FromStr for PermissionRule` | Grammar of C001-IF-011 §2 |
| add | `crates/oxigent-core/src/permission/rules.rs` › layered rule set | Per source and behaviour |
| add | `crates/oxigent-core/tests/rule_grammar.rs` › tests and property tests | Module level: every grammar case, the parsed rule per example row, no panic on any string; C001-T-119 adds the scenarios as written to the same file |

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

- [ ] The module-level part of C001-TC-035 passes on Linux, macOS and Windows: each grammar case parses to its rule or fails with its error, `*` is refused in allow rules, a rule that cannot match gives its warning; its scenarios count through C001-T-119 (C001-DOD-007)
- [ ] Progress reported
