---
id: "C001-T-133"
title: "Approving suggestions for Bash calls with redirection or tee targets and leading assignments"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: todo
depends_on: [C001-T-130]
implements: [C001-REQ-0749]
satisfies_ac: [C001-AC-0749.1]
verified_by: [C001-TC-043]
components: [C001-COMP-005]
risk_refs: [C001-RISK-029]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-133 — Approving suggestions for Bash calls with redirection or tee targets and leading assignments

## Intent

Fix defects D-012 and D-013 on C001-REQ-0749 before the CLI saves suggestions (C001-T-085). As
built, the Bash suggestion names subcommands only. `make > /tmp/x` gets `Bash(make)` and
`echo hi > /tmp/x` gets no suggestion (D-012, redirection and `tee` targets, C001-IF-011 §4.6). A
subcommand with a leading assignment that no allow rule can match (C001-REQ-0732) is also left
uncovered: `FOO=bar make && cargo build` gets only `Bash(cargo build)` (D-013). After this task the
suggestion for such a call approves the same call, as C001-IF-011 §9 will state after the
D-012/D-013 spec revision.

- **Timing (P-01):** Q-redirfix-01 (20-plan questions-log Round 7, answered with the option "before the CLI milestone") puts the fix at the end of C001-M-05, before C001-M-06 starts. Q-bashassignsuggest-01 (10-spec questions-log Round 24, "Fold into D-012") adds D-013 to it. The earlier deferral was Q-bashredirsuggest-01 (10-spec Round 23).
- **Spec revision first:** the spec today excludes these calls from C001-REQ-0749 "until D-012 is fixed" (C001-IF-011 §9, Bash row and exclusion list). One spec revision for D-012 and D-013 comes before this task. It revises C001-REQ-0749, C001-IF-011 §9 and the doc comment of `PermissionRequest::suggestions` (C001-IF-001 §8), and it defines the scenarios. This task builds what the revised text states. It decides no rule form itself.
- **Scenarios:** the revision adds them under C001-AC-0749.1. After the G2 and G3 re-approval the planner writes their IDs into `verified_by`, and the test designer maps them to C001-TC-043 in `60-test-plan.md` (the C001-T-133 extension). Until then `verified_by` names only C001-TC-043.
- **Kept out:** a redirection target with an unquoted expansion cannot be resolved and reaches the ask outcome (C001-IF-011 §4.6). No Read or Edit rule approves it, so it stays excluded (open item of C001-REQ-0749). The calls of C001-IF-011 §9 "Ask rules and protected paths" keep an empty suggestion list (C001-T-130). So do unparseable commands and commands without a subcommand.
- **Size:** M (about one person-day: one branch of the suggestion step, its module checks and the revised scenarios in one test file).
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/permission/engine.rs` › `Inner::suggestions`, Bash branch (created by C001-T-045, changed by C001-T-130) | The Bash suggestion follows the revised Bash row of C001-IF-011 §9: the rules it adds for redirection and `tee` targets (D-012) and for subcommands with a leading assignment (D-013), in one `AddRules` update |
| modify | `crates/oxigent-core/src/permission/suggest.rs` › rule builders (created by C001-T-045, changed by C001-T-130) | Reuse the Read and Edit rule texts and the two-form rule of §9 "Both forms" for the target paths, if the revised row asks for them. No second path writer |
| add | `crates/oxigent-core/src/permission/engine.rs` › `#[cfg(test)]` module | Module-level checks: `make > /tmp/x`, `echo hi > /tmp/x`, a `tee` target, `FOO=bar make && cargo build`, and a target with an unquoted expansion. Each accepted suggestion approves the same call, except the excluded one |
| modify | `crates/oxigent/src/permission.rs` › doc comment of `PermissionRequest::suggestions` | Text of C001-IF-001 §8 as revised |
| modify | `crates/oxigent-core/tests/callback.rs` › tests (created by C001-T-045, extended by C001-T-046 and C001-T-130) | The scenarios of the D-012/D-013 revision, with the recording permission handler and a stub Bash tool under the built-in name; the accepted update approves the same call in turn 2 without a callback call |

## Preconditions

- C001-T-130 done. Through it, C001-T-046, C001-T-045 and the Bash analysis of C001-T-039 and C001-T-040 (redirection targets, C001-REQ-0736; leading assignments, C001-REQ-0732) are done.
- The spec revision for D-012 and D-013 is done: C001-REQ-0749, C001-IF-011 §9 and C001-IF-001 §8 are revised, the scenarios are defined, and G2 and G3 are approved again. This task's `verified_by` names those scenarios. Before then, the task does not start (`handoff.md`, rule "Defects D-012 and D-013").
- If the revision changes a `*.schema.json` file, its copy in `schemas/v1/` is part of this task (`handoff.md`, rule "Schema copies").

## Step outline (no production code)

1. Read the revised Bash row of C001-IF-011 §9 and the revised C001-REQ-0749. List the call kinds that now carry an approving suggestion and the ones that stay excluded.
2. Write the revised scenarios and the module-level checks first. Each checks that the suggested update, once accepted, approves the same call (the C001-REQ-0749 promise), not just the rule text.
3. In the Bash branch of the suggestion step, take the redirection and `tee` targets and their own check outcomes from the analysis that the decision used (C001-T-040, C001-IF-011 §4.6). That way the suggestion and the decision cannot disagree. Add the rules the revised row names for each target that asked, in the path texts of §9 "Paths in suggested rules" and both forms where they differ (§9 "Both forms", C001-T-130).
4. For a subcommand with a leading assignment that is not removed for allow rules (C001-IF-011 §4.3, C001-REQ-0732), add the rule the revised row names.
5. Keep every exclusion of the revised §9: unquoted expansions in a target, unparseable commands, commands without a subcommand, ask rules and protected paths (empty list).
6. Update the doc comment of `PermissionRequest::suggestions` to the revised C001-IF-001 §8.
7. Run the callback, engine and Bash-rule tests. C001-TS-07504, C001-TS-07505, C001-TS-07507, C001-TS-0764 and the Bash permission scenarios of C001-T-120 still pass. A failure there is a defect in this change, not a reason to change those scenarios.

## Verification

- `cargo test -p oxigent-core --test callback`
- `cargo test -p oxigent-core --lib permission::engine`
- `cargo test -p oxigent-core --lib permission::suggest`
- `cargo test -p oxigent-core --test bash_rules` (the C001-T-120 scenarios, unchanged)
- `cargo test -p oxigent --doc`

## Done when

- [ ] The scenarios of the D-012/D-013 revision pass on Linux, macOS and Windows (C001-DOD-007)
- [ ] C001-TS-0764, C001-TS-07504, C001-TS-07505, C001-TS-07507 and the C001-T-120 Bash scenarios still pass
- [ ] The module-level checks show the accepted suggestion approves the same call for redirection, `tee` and leading-assignment calls, and the unquoted-expansion target stays without an approving rule
- [ ] The task is reported `done` with the commit, so that the conductor can close D-012 and D-013 before C001-M-06 starts
- [ ] Progress reported
