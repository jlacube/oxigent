---
id: "C001-T-121"
title: "Permission scenarios, batch 3: permission modes and bypass conditions"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-036, C001-T-046]
implements: [C001-REQ-0702, C001-REQ-0703, C001-REQ-0704, C001-REQ-0705, C001-REQ-0706, C001-REQ-0707, C001-REQ-0708, C001-REQ-0709, C001-REQ-0710, C001-REQ-0711, C001-REQ-0712, C001-REQ-0713]
satisfies_ac: []
verified_by: [C001-TS-0702, C001-TS-0703, C001-TS-0704, C001-TS-0706, C001-TS-0707, C001-TS-0708, C001-TS-0709, C001-TS-0710, C001-TS-0711, C001-TS-0712, C001-TS-0713, C001-TS-0714, C001-TS-0715, C001-TS-0716, C001-TS-0717, C001-TS-0718, C001-TS-0720, C001-TS-0721]
components: [C001-COMP-005, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: 6976df8, completed_at: 2026-12-01, notes: "18 mode scenarios as written (core session for open-Client rows, facade for query-start rows); root rows green in test-linux-root; fixes 5b1b581 and 3ce3c0a" }
---

# C001-T-121 — Permission scenarios, batch 3: permission modes and bypass conditions

## Intent

Run, as written, the CAP-07 mode scenarios of C001-T-042 that read the mode from the programmatic
layer or a settings file, end in a permission outcome through the engine (C001-T-043) and the
callback (C001-T-045), or answer with a set-mode update (C001-T-046). These come after C001-T-042 in
C001-M-03, so the scenarios move here (ordering gap found by the test designer; `60-test-plan.md` §8
reading rules). C001-T-042 keeps C001-TS-0701, C001-TS-0719 and its module-level checks; C001-TS-0705
checks written content and runs in C001-TC-058 (C001-T-058).

- **C001-TC-040 (`modes.rs`):** C001-TS-0702 to C001-TS-0704, C001-TS-0706 to C001-TS-0718, C001-TS-0720, C001-TS-0721. C001-TS-0714 and the root row of C001-TS-0721 carry the `linux_root_` test-name prefix, so the `test-linux-root` job runs them as user ID 0; the macOS row of C001-TS-0714 runs only where a root runner exists and is otherwise skipped with a printed reason.
- Built-in tools are stub tools under their names with their C001-IF-013 input schemas (`60-test-plan.md` §8 rule 3).
- **Interfaces:** C001-IF-001 §8; C001-IF-002 §4, §6; `errors.md` ERR-PERM-002.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/tests/modes.rs` › tests (created by C001-T-042) | The C001-TC-040 scenarios as written, with the recording permission handler and an open `Client` where the scenario uses one |

## Preconditions

- C001-T-036 and C001-T-046 done; through them C001-T-032 to C001-T-035 (settings layers and trust) and C001-T-042 to C001-T-045.

## Step outline (no production code)

1. Build each scenario's mode source (option, programmatic settings, user, project or local file, saved-permission file), the bypass opt-in and the trust state.
2. Script tool calls through the mocked model client and switch modes through `Client::set_permission_mode()` where the scenario does; hold a callback answer with a test gate for C001-TS-0718.
3. Assert outcomes, warnings with the code `settings.bypass_ignored`, typed errors, returned modes and status messages as each scenario states.
4. Name the root-gated tests with the `linux_root_` prefix.
5. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-core --test modes`
- The `test-linux-root` job log shows the `linux_root_` tests of C001-TS-0714 and C001-TS-0721 executed

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, the root rows in the `test-linux-root` job (C001-DOD-007)
- [ ] Progress reported
