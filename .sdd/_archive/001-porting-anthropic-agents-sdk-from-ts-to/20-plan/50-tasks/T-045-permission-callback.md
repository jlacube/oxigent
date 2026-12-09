---
id: "C001-T-045"
title: "Permission callback, narrowest suggestions and changed input"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-043]
implements: [C001-REQ-0748, C001-REQ-0749, C001-REQ-0750, C001-REQ-0751, C001-REQ-0752, C001-REQ-0753, C001-REQ-0754, C001-REQ-0755, C001-REQ-0756, C001-REQ-0767, C001-REQ-0768]
satisfies_ac: []
verified_by: [C001-TS-0763, C001-TS-0766, C001-TS-0767, C001-TS-0768, C001-TS-0769, C001-TS-0770, C001-TS-0771, C001-TS-0789, C001-TS-0793, C001-TS-03012, C001-TS-03013]
components: [C001-COMP-005, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: 85942c5, completed_at: 2026-11-30, notes: "callback with reason, blocked path and narrowest suggestions; own task, no time limit, error or panic denies; changed input re-checked against step 1; wait abandoned on interrupt or cancel; CI green" }
---

# C001-T-045 — Permission callback, narrowest suggestions and changed input

## Intent

Call the permission handler on the ask outcome, on its own task and without a time limit, with
suggestions that name only the narrowest rule for the call's own target (a path rule, never a
working directory, for file reads); run allowed calls; validate a callback-changed input and
re-check it against deny rules; use the callback's message as the denial reason; support deny with
interrupt; end waiting on interrupt or cancel; deny when the callback fails or panics.

- **Interfaces:** C001-IF-001 §8; C001-IF-011 §9; C001-IF-002 §6.
- **Constraints:** C001-CON-18.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** this task also runs C001-TS-03012 and C001-TS-03013 (from C001-T-022, C001-TC-043): a callback that counts its calls for an invalid "lookup_order" input and one that denies every call. C001-TS-0765 asserts that the Bash tool ran the changed command and returned its output; a stand-in cannot give that result (`60-test-plan.md` §8 rule 3), so it runs with the Bash tool in C001-T-051 (C001-M-04). The permission-outcome scenarios of C001-T-037 to C001-T-043 that need this callback run after it, in C001-T-119 to C001-T-121. C001-TS-0764 and C001-TS-0794 apply the suggested update to the running session (C001-REQ-0758, C001-T-046); the last two rows of C001-TS-0788 apply a block-outside setting, which reaches the engine only through the programmatic layer and the merge (C001-T-033, C001-T-034); all three run in the C001-T-046 extension of C001-TC-043 (critic CR-19).
- **Spec revision of 2026-12-02 (defect D-008; Q-suggestforms-01, 10-spec questions-log Round 18):** a suggestion for a path whose lexical and resolved forms differ holds one rule per form (C001-IF-011 §9 "Both forms"). The change to `suggest.rs` and its scenarios C001-TS-07504 and C001-TS-07505 are C001-T-130. The task stays done.
- **Size:** L (11 scenarios; the callback, suggestion and changed-input implementation is large).
- **DoD:** C001-DOD-003, C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent/src/permission.rs` › `PermissionHandler` trait, request and response types | Public API of C001-IF-001 §8; replaces the stub trait of C001-T-021 |
| modify | `crates/oxigent-it/src/handlers.rs` › recording permission handler (created by C001-T-021) | Implement the public handler trait of this task instead of the stub; its C001-TC-019 self-test re-runs against the public trait (`60-test-plan.md` §8 "Known weak spots", §11 item 45) |
| add | `crates/oxigent-core/src/permission/callback.rs` › callback stage | Spawned task, cancellation, panic to deny |
| add | `crates/oxigent-core/src/permission/suggest.rs` › suggestion builder | Narrowest rule per C001-IF-011 §9 |
| add | `crates/oxigent-core/tests/callback.rs` › tests with the recording permission handler | Every scenario; stub tools under the built-in names (`60-test-plan.md` §8 rule 3); C001-TS-03012 and C001-TS-03013 with the custom tool "lookup_order"; C001-T-046 adds C001-TS-0764, C001-TS-0788 and C001-TS-0794 |

## Preconditions

- C001-T-043 done; C001-T-021 done (C001-M-02 exit), with the recording permission handler on the stub trait.

## Step outline (no production code)

1. Define the public handler trait and its types in place of the stub of C001-T-021; adapt the recording permission handler to it and re-run its C001-TC-019 self-test before the tests below use it; call the trait on ask (C001-REQ-0748) with no timeout (C001-REQ-0754).
2. Build suggestions naming the call's own target only (C001-REQ-0749, C001-REQ-0768).
3. Run an allowed call (C001-REQ-0750); validate a changed input (C001-REQ-0751) and re-check it against deny rules (C001-REQ-0767).
4. Use the message as the denial reason (C001-REQ-0752); interrupt the turn on deny-with-interrupt (C001-REQ-0753).
5. Abandon the wait on interrupt or cancel (C001-REQ-0755); deny on error or panic with a warning (C001-REQ-0756).

## Verification

- `cargo test -p oxigent-core --test callback`
- `cargo test -p oxigent-it handlers`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003, C001-DOD-007)
- [ ] A changed input is re-checked against deny rules and against the block-outside settings given to the engine as values, and an allow answer returns its suggested update as a value (module level); C001-TS-0764, C001-TS-0788 and C001-TS-0794 count through the C001-T-046 extension of C001-TC-043
- [ ] The C001-TC-019 self-test of the recording permission handler passes against the public trait, and no stub permission trait remains in `oxigent`
- [ ] Progress reported
