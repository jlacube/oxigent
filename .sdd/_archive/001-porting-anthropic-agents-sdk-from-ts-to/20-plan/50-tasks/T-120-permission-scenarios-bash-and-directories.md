---
id: "C001-T-120"
title: "Permission scenarios, batch 2: Bash analysis, read-only commands and working directories"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-036, C001-T-046]
implements: [C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0731, C001-REQ-0732, C001-REQ-0733, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736, C001-REQ-0739, C001-REQ-0740, C001-REQ-0741, C001-REQ-0742, C001-REQ-0743, C001-REQ-0744, C001-REQ-0745, C001-REQ-0746]
satisfies_ac: []
verified_by: [C001-TS-0735, C001-TS-0740, C001-TS-0741, C001-TS-0742, C001-TS-0743, C001-TS-0736, C001-TS-0737, C001-TS-0738, C001-TS-0739, C001-TS-0744, C001-TS-0745, C001-TS-0746, C001-TS-0747, C001-TS-0752, C001-TS-0753, C001-TS-0754, C001-TS-0755, C001-TS-0756, C001-TS-0757, C001-TS-0759, C001-TS-0760, C001-TS-0761, C001-TS-0787]
components: [C001-COMP-005]
risk_refs: [C001-RISK-006]
estimate: L
report: { commit: e338238, completed_at: 2026-12-01, notes: "23 Bash, read-only and working-directory scenarios as written, green in CI on Linux, macOS and Windows" }
---

# C001-T-120 — Permission scenarios, batch 2: Bash analysis, read-only commands and working directories

## Intent

Run, as written, the CAP-07 scenarios of the Bash analysis adapter (C001-T-039, with the C001-TC-005
extension it inherits from C001-T-004), the read-only command set (C001-T-040) and the working
directories and protected paths (C001-T-041). Their steps end in a permission outcome through a Bash,
Read, Write, Edit, Glob or Grep call, and some need settings files, an untrusted shared file or
add-directories and remove-directories updates; the engine (C001-T-043), the callback (C001-T-045),
trust (C001-T-035) and updates (C001-T-046) all come after the building tasks in C001-M-03, so the
scenarios move here (ordering gap found by the test designer; `60-test-plan.md` §8 reading rules).
The building tasks keep their module-level checks.

- **C001-TC-037 (`bash_rules.rs`):** C001-TS-0735, C001-TS-0740 to C001-TS-0743.
- **Extension of C001-TC-005 (`bash_rules.rs`):** C001-TS-0736 to C001-TS-0739.
- **C001-TC-038 (`bash_readonly.rs`):** C001-TS-0744 to C001-TS-0747.
- **C001-TC-039 (`working_dirs.rs`):** C001-TS-0752 to C001-TS-0757, C001-TS-0759 to C001-TS-0761 and C001-TS-0787 (its `fs-ci` and `fs-cs` blocks on their platforms).
- Built-in tools are stub tools under their names with their C001-IF-013 input schemas; the stub Bash tool never starts a shell (`60-test-plan.md` §8 rule 3).
- **Interfaces:** C001-IF-011 §4 to §8; C001-IF-001 §8; C001-IF-010 §8.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/tests/bash_rules.rs` › tests (created by C001-T-039) | The C001-TC-037 scenarios and the C001-TC-005 extension as written, with the stub Bash tool |
| modify | `crates/oxigent-core/tests/bash_readonly.rs` › tests (created by C001-T-040) | The C001-TC-038 scenarios as written |
| modify | `crates/oxigent-core/tests/working_dirs.rs` › tests (created by C001-T-041) | The C001-TC-039 scenarios as written, with stub file tools |

## Preconditions

- C001-T-036 and C001-T-046 done; through them C001-T-031 to C001-T-035 and C001-T-037 to C001-T-045.

## Step outline (no production code)

1. Build each scenario's workspace, rules, mode, trust state and working directories.
2. Script the model's tool call through the mocked model client; register the recording permission handler or none, as the scenario states.
3. Assert the outcome as the CAP-07 test conventions define it, and for C001-TS-0746 the deny result when no callback is registered.
4. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-core --test bash_rules`
- `cargo test -p oxigent-core --test bash_readonly`
- `cargo test -p oxigent-core --test working_dirs`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, the case-tagged blocks on their platforms (C001-DOD-007)
- [ ] Progress reported
