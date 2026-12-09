---
id: "C001-T-042"
title: "Permission modes and bypass conditions"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-002, C001-T-003, C001-T-027, C001-T-037]
implements: [C001-REQ-0701, C001-REQ-0702, C001-REQ-0703, C001-REQ-0704, C001-REQ-0705, C001-REQ-0706, C001-REQ-0707, C001-REQ-0708, C001-REQ-0709, C001-REQ-0710, C001-REQ-0711, C001-REQ-0712, C001-REQ-0713]
satisfies_ac: []
verified_by: [C001-TS-0701, C001-TS-0719, C001-TC-040]
components: [C001-COMP-005, C001-COMP-014]
risk_refs: []
estimate: M
report: { commit: eae0217, completed_at: 2026-11-30, notes: "mode effects, bypass opt-in and root checks, ModeState switch with status message, Client::set_permission_mode; TS-0701 and TS-0719 in oxigent tests; linux_root_ test ran as uid 0 in CI" }
---

# C001-T-042 — Permission modes and bypass conditions

## Intent

Implement the slice's permission modes (`default`, `acceptEdits`, `dontAsk`, `bypassPermissions`
and the others of C001-REQ-0701), start in `default`, deny when nobody can be asked, enforce the
bypass conditions (explicit opt-in, not as root, never from a project-level file), switch modes at
run time with a mode message in the stream, and report the mode in effect.

- **Interfaces:** C001-IF-001 §8; C001-IF-002 §4, §6; errors.md ERR-PERM-002.
- **ADRs:** C001-ADR-008 (`running_as_root` through `nix`).
- **Scenarios (ordering gap found by the test designer; `60-test-plan.md` §8):** this task runs C001-TS-0701 and C001-TS-0719, which need only the options and a `Client`. The other mode scenarios read the mode from settings files or the programmatic layer, or end in a permission outcome through the engine (C001-T-043) and the callback (C001-T-045), which come after this task; they run as written in C001-T-121 (permission scenarios, batch 3), C001-TS-0714 there with the `linux_root_` prefix. C001-TS-0705 checks the written content (C001-TC-058, C001-T-058, C001-M-04). This task owns the module-level part of C001-TC-040: the per-mode outcome table, the bypass conditions and the switch rules. With the scenario tests moved, the estimate falls from L to M.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/mode.rs` › mode evaluation | Per-mode outcome before rules and callback per the decision order |
| add | `crates/oxigent-core/src/permission/root.rs` › `running_as_root` | Unix only; `false` on Windows |
| add | `crates/oxigent/src/client.rs` › `set_permission_mode()` | Run-time switch, opt-in checked |
| add | `crates/oxigent-core/tests/modes.rs` › tests | C001-TS-0701, C001-TS-0719; module level: outcome per mode and call kind, bypass refused without the opt-in, as root and from a project-level source; a root-gated module test with the `linux_root_` prefix that the `test-linux-root` job of C001-T-002 selects; C001-T-121 adds the scenarios as written to the same file |

## Preconditions

- C001-T-002 (job `test-linux-root`), C001-T-003, C001-T-027 and C001-T-037 done.

## Step outline (no production code)

1. Encode each mode's effect on the decision (C001-REQ-0701 to C001-REQ-0706).
2. Check the bypass conditions at options validation and at switch time: opt-in (C001-REQ-0707, C001-REQ-0713), root (C001-REQ-0708), project-level source (C001-REQ-0709).
3. Apply a new mode to later checks only (C001-REQ-0710), report it (C001-REQ-0711) and emit the mode message (C001-REQ-0712).
4. Name the root-gated module test with the `linux_root_` prefix and gate it to user ID 0 on Linux, so that the `test-linux-root` job of C001-T-002 runs it and the other jobs skip it with a printed reason; C001-T-121 adds C001-TS-0714 under the same prefix.

## Verification

- `cargo test -p oxigent-core --test modes`

## Done when

- [ ] C001-TS-0701, C001-TS-0719 and the module-level part of C001-TC-040 pass on Linux, macOS and Windows; the other scenarios of C001-TC-040 count through C001-T-121 and C001-TC-058 (C001-DOD-007)
- [ ] The root-gated module test runs in the `test-linux-root` job as user ID 0 (the job log shows 1 or more `linux_root_` tests executed)
- [ ] Progress reported
