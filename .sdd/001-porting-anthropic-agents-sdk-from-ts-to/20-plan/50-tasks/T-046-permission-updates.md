---
id: "C001-T-046"
title: "Permission updates on the layered rule set and atomic saving"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: blocked
depends_on: [C001-T-031, C001-T-034, C001-T-035, C001-T-045]
implements: [C001-REQ-0757, C001-REQ-0758, C001-REQ-0759, C001-REQ-0760, C001-REQ-0761, C001-REQ-0762, C001-REQ-0763, C001-REQ-0764, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771]
satisfies_ac: []
verified_by: [C001-TS-0772, C001-TS-0773, C001-TS-0774, C001-TS-0775, C001-TS-0776, C001-TS-0777, C001-TS-0778, C001-TS-0779, C001-TS-0780, C001-TS-0781, C001-TS-0790, C001-TS-0791, C001-TS-0795, C001-TS-0796, C001-TS-0797, C001-TS-0824, C001-TS-0837, C001-TS-0764, C001-TS-0788, C001-TS-0794]
components: [C001-COMP-005, C001-COMP-006]
risk_refs: []
estimate: L
report: { commit: 8b285cc, completed_at: null, notes: "blocked: Spec defects D-006 and D-007 on C001-TS-0788 rows 4 and 2 (calls that never reach the callback); their guards are checked on the engine; all other scenarios and Done-when items pass in CI (8b285cc)" }
---

# C001-T-046 — Permission updates on the layered rule set and atomic saving

## Intent

Apply each permission update kind to the target layer of its destination only (C001-IF-011 §10):
session updates stay in memory, project and local updates go to the own per-project
saved-permission file, user updates to the user settings file, both replaced atomically; a failed
save keeps the session update and is re-applied after each reload; no update lifts a rule of the
options or of Claude Code's files; one allow result is limited in entries.

- **Interfaces:** C001-IF-011 §10; C001-IF-007; C001-IF-010 §2, §6; C001-IF-002 §6.
- **Scenarios moved here (ordering gaps found by the test designer):** C001-TS-0824 (from C001-T-032) saves a "local" permission update and checks that no `.claude` folder appears; C001-TS-0837 (from C001-T-031) trusts and remembers a folder and saves a "user" and a "local" update, then checks the owner-only modes; this task is the first with updates, saving and, through the added dependency on C001-T-035, the trust record. The JSON form of the update values is C001-T-007's (C001-REQ-0757, C001-IF-003 `$defs`). Also C001-TS-0764, C001-TS-0788 and C001-TS-0794 from C001-T-045 (session updates; the block-outside settings through the programmatic layer), as the extension of C001-TC-043 (critic CR-19).
- **Scenarios run elsewhere:** C001-TS-0798 expects a deny rule written between turns to apply in turn 2, which needs the turn-start reload of C001-T-047; it runs there.
- **Size:** L (20 scenarios).
- **DoD:** C001-DOD-007, C001-DOD-008, C001-DOD-022 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/permission/update.rs` › update application | Kinds and destinations of C001-REQ-0757 |
| add | `crates/oxigent-core/src/settings/save.rs` › saved-permission and user-file writers | Atomic replace with lock, owner-only modes |
| add | `crates/oxigent-core/tests/updates.rs` › tests | Every scenario including concurrent saves and C001-TS-0824; permission outcomes through stub tools under the built-in names (`60-test-plan.md` §8 rule 3); C001-T-047 adds C001-TS-0798 |
| modify | `crates/oxigent-core/tests/callback.rs` (created by C001-T-045) › tests | C001-TS-0764, C001-TS-0788, C001-TS-0794 (extension of C001-TC-043), with the recording permission handler |
| modify | `crates/oxigent-core/tests/store.rs` › tests (created by C001-T-031) | C001-TS-0837: modes 0600 and 0700 under umask 0022 on Linux and macOS |

## Preconditions

- C001-T-031, C001-T-034, C001-T-035 and C001-T-045 done.

## Step outline (no production code)

1. Apply updates to the running session's target layer only (C001-REQ-0758, C001-REQ-0769).
2. Save project and local updates to `projects/<key>/permissions.json` (C001-REQ-0759) and user updates to `settings.json` (C001-REQ-0760); session updates in memory only (C001-REQ-0761).
3. Enforce the entry limit of one allow result (C001-REQ-0762).
4. On a failed save keep the update in a session overlay and warn (C001-REQ-0763); keep overlays across reloads (C001-REQ-0771).
5. Refuse to remove rules from options or Claude Code files (C001-REQ-0770); replace files atomically (C001-REQ-0764).

## Verification

- `cargo test -p oxigent-core --test updates`
- `cargo test -p oxigent-core --test store`
- `cargo test -p oxigent-core --test callback`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows, C001-TS-0837 on Linux and macOS (C001-DOD-007, C001-DOD-008)
- [ ] Saved files validate against `settings.schema.json`
- [ ] A session overlay and a failed-save overlay are re-applied to a rebuilt rule set (module level); C001-TS-0798 counts through the C001-T-047 extension of C001-TC-044
- [ ] Progress reported
