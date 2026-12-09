---
id: "C001-T-119"
title: "Permission scenarios, batch 1: rule sources, path patterns and decision order"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-036, C001-T-044, C001-T-046]
implements: [C001-REQ-0714, C001-REQ-0715, C001-REQ-0719, C001-REQ-0720, C001-REQ-0721, C001-REQ-0723, C001-REQ-0724, C001-REQ-0725, C001-REQ-0737, C001-REQ-0738]
satisfies_ac: []
verified_by: [C001-TS-0722, C001-TS-0728, C001-TS-0732, C001-TS-0733, C001-TS-0748, C001-TS-0749, C001-TS-0750, C001-TS-0751, C001-TS-0784, C001-TS-0785, C001-TS-0799, C001-TS-0723, C001-TS-0730, C001-TS-0608, C001-TS-0609]
components: [C001-COMP-005, C001-COMP-006]
risk_refs: [C001-RISK-018]
estimate: L
report: { commit: ac6f6f4, completed_at: 2026-12-01, notes: "17 rule, path, decision-order and web scenarios as written, green in CI on Linux, macOS and Windows" }
---

# C001-T-119 — Permission scenarios, batch 1: rule sources, path patterns and decision order

## Intent

Run, as written, the CAP-07 scenarios of the rule grammar (C001-T-037), the path patterns and case
rule (C001-T-038), the two decision-order scenarios of C001-T-043 that expect a registered
callback to be asked, and the two CAP-06 web-rule scenarios of C001-T-044 that read settings files.
Their steps read rules from settings files and the programmatic layer and end in a permission
outcome ("the callback is asked", "the call is denied", "the call runs silently"), which needs the
settings layers (C001-T-032 to C001-T-034), workspace trust (C001-T-035), the trust filter
(C001-T-036), the permission engine (C001-T-043) and the callback (C001-T-045), and, for the
C001-TC-042 scenarios, the web-tool rules (C001-T-044). These come after the building tasks in
C001-M-03, so the scenarios move here, the first point where every part exists (ordering gap found
by the test designer; `60-test-plan.md` §8 reading rules, critic CR-19). The building tasks keep
their module-level checks.

- **C001-TC-035 (`rule_grammar.rs`):** C001-TS-0722, C001-TS-0728, C001-TS-0732, C001-TS-0733. C001-TS-0729 and C001-TS-0734 gained rows in the spec revision of 2026-12-02 (Q-ruleparens-01, Q-ratifycode-01); they run, with the new C001-TS-07503, in C001-T-129, which depends on this task. The task stays done.
- **C001-TC-036 (`path_patterns.rs`):** C001-TS-0748 to C001-TS-0751, C001-TS-0784, C001-TS-0785, C001-TS-0799; the `@case-insensitive-fs` rows on Windows and macOS, the `@case-sensitive-fs` rows on Linux and the macOS case-sensitive volume.
- **C001-TC-041 (`decision_order.rs`):** C001-TS-0723 and C001-TS-0730.
- **C001-TC-042 (`web_rules.rs`):** C001-TS-0608 and C001-TS-0609, with the stub web tool and the recording connector of C001-T-044; C001-T-044 is in this task's closure only through the edge C001-T-119 → C001-T-044 (`60-test-plan.md` §11 item 50).
- Built-in tools are stub tools under their names with their C001-IF-013 input schemas (`60-test-plan.md` §8 rule 3); the custom tool "deploy" of C001-TS-0732 and C001-TS-0733 is a test tool.
- **Interfaces:** C001-IF-011 §1 to §3, §6, §8; C001-IF-001 §8, §9; C001-IF-007.
- **Size:** L (15 scenarios after the revision moved two to C001-T-129).
- **DoD:** C001-DOD-006, C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/tests/rule_grammar.rs` › tests (created by C001-T-037) | The C001-TC-035 scenarios as written, with the recording permission handler |
| modify | `crates/oxigent-core/tests/path_patterns.rs` › tests (created by C001-T-038) | The C001-TC-036 scenarios as written, linked directories created per row |
| modify | `crates/oxigent-core/tests/decision_order.rs` › tests (created by C001-T-043) | C001-TS-0723 and C001-TS-0730 as written |
| modify | `crates/oxigent-core/tests/web_rules.rs` › tests (created by C001-T-044) | C001-TS-0608 and C001-TS-0609 as written |

## Preconditions

- C001-T-036, C001-T-044 and C001-T-046 done; through them C001-T-031 to C001-T-035 and C001-T-037 to C001-T-045.

## Step outline (no production code)

1. Build each scenario's rule sources (options, programmatic settings, user, project and local files in a temporary workspace and storage directory, trust as the row states).
2. Script the model's tool call through the mocked model client; register the recording permission handler where the scenario does.
3. Assert the outcome as the CAP-07 and CAP-06 test conventions define it: the callback called exactly once and the call denied by its answer, the tool not run and no callback call, or the tool run without a callback call; for C001-TS-0608 and C001-TS-0609 also that the recording connector records no connection attempt before approval.
4. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-core --test rule_grammar`
- `cargo test -p oxigent-core --test path_patterns`
- `cargo test -p oxigent-core --test decision_order`
- `cargo test -p oxigent-core --test web_rules`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, the case-tagged rows on their platforms (C001-DOD-006, C001-DOD-007)
- [ ] Progress reported
