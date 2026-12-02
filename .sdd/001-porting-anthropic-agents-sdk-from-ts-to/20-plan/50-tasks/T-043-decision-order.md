---
id: "C001-T-043"
title: "Permission engine: decision order, deny semantics and denial reporting"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-022, C001-T-040, C001-T-041, C001-T-042]
implements: [C001-REQ-0715, C001-REQ-0716, C001-REQ-0717, C001-REQ-0718, C001-REQ-0721, C001-REQ-0722, C001-REQ-0765, C001-REQ-0766, C001-REQ-0315]
satisfies_ac: []
verified_by: [C001-TS-0724, C001-TS-0726, C001-TS-0727, C001-TS-0731, C001-TS-0782, C001-TS-0783, C001-TS-03028, C001-TS-01008, C001-TS-03011]
components: [C001-COMP-005, C001-COMP-003, C001-COMP-004]
risk_refs: [C001-RISK-006]
estimate: L
report: { commit: b3692b6, completed_at: 2026-11-30, notes: "engine in the C001-REQ-0715 order, denials as error results with permission-denied messages and result lists, bare deny removes tools, interim gate removed; CI green" }
---

# C001-T-043 — Permission engine: decision order, deny semantics and denial reporting

## Intent

Assemble the permission engine in the decision order of C001-REQ-0715 (rules, modes, protected
paths, working directories, Bash analysis, built-in approvals, callback) and replace the interim
gate of C001-T-022. Denied calls reach the model as error results, a bare deny rule removes the
tool from the request, allow rules are not a whitelist and never add tools, Edit rules cover every
file-writing tool, a Read deny rule also blocks writes; every denial emits a permission-denied
message and is listed in the result.

- **Interfaces:** C001-IF-011 §1 to §8; C001-IF-001 §8; C001-IF-002 §4, §5; `60-architecture/sequences/query-tool-permission.md`.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** this task also runs C001-TS-01008 (from C001-T-023) and C001-TS-03011 (from C001-T-022), deny rules on the test tool "echo" and the custom tool "lookup_order", in `dispatch.rs`. C001-TS-0723 and C001-TS-0730 register a recording permission callback and expect "the callback is asked" for some rows; the callback comes with C001-T-045, which depends on this task, so they run as written in C001-T-119 (ordering gap found by the test designer). C001-TS-0792 needs a spill file of the current session, which C001-T-054 (C001-M-04) creates, so it runs there. C001-TS-0725 gained a step on the tools listed by the init message (spec revision of 2026-12-02, Q-ratifycode-01), which needs the built-in set of C001-T-066, so it runs in C001-T-131; the bare-deny filter of step 3 stays this task's module-level check.
- **DoD:** C001-DOD-001, C001-DOD-003, C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/engine.rs` › `PermissionEngine` | Decision order; implements the gate trait |
| modify | `crates/oxigent-core/src/tools/registry.rs` › bare-deny filtering | Tool removed from definitions |
| modify | `crates/oxigent-core/src/session/result.rs` › denial list | Denials of the turn in the result |
| add | `crates/oxigent-core/tests/decision_order.rs` › tests | Every scenario of this task in that file; module level: the stage order per example row of C001-TS-0723 and C001-TS-0730 with the ask outcome as a value; stub tools under the built-in names (`60-test-plan.md` §8 rule 3) |
| modify | `crates/oxigent-core/tests/dispatch.rs` › dispatch tests (created by C001-T-022) | C001-TS-01008, C001-TS-03011 |

## Preconditions

- C001-T-022, C001-T-040, C001-T-041 and C001-T-042 done.

## Step outline (no production code)

1. Compose the stages in the order of C001-REQ-0715; each stage returns allow, deny, ask or continue.
2. Map deny to an error tool result (C001-REQ-0716) and emit the permission-denied message (C001-REQ-0765); collect denials for the result (C001-REQ-0766).
3. Remove tools named by a bare deny rule (C001-REQ-0717); keep allow rules from adding tools (C001-REQ-0315, C001-REQ-0718).
4. Treat Edit rules as covering Write and Edit (C001-REQ-0721); a Read deny blocks writes (C001-REQ-0722).
5. Replace the interim gate; rerun the C001-T-022 tests against the engine.

## Verification

- `cargo test -p oxigent-core --test decision_order`
- `cargo test -p oxigent-core --test dispatch`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-003, C001-DOD-007)
- [ ] The interim gate is removed
- [ ] Progress reported
