---
id: "C001-T-133"
title: "Approving suggestions for Bash calls with redirection or tee targets and leading assignments"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-130]
implements: [C001-REQ-0749, C001-REQ-0732, C001-REQ-0726]
satisfies_ac: [C001-AC-0749.1, C001-AC-0732.1]
verified_by: [C001-TS-0743, C001-TS-07509, C001-TS-07510, C001-TS-07511, C001-TS-07512, C001-TS-07513, C001-TS-07514, C001-TC-037, C001-TC-043]
components: [C001-COMP-005]
risk_refs: [C001-RISK-029]
estimate: M
report: { commit: da405d7, completed_at: 2026-12-04, notes: "D-012/D-013/D-020 and the parenthesis drop fixed; suggestion built from the decision (BashParts); TS-07509..07514 without the TC-112 rows and TS-0743 rows 6-7 pass; red before fix: 07509, 07511, 07512, 07514; workspace 1406 passed" }
---

# C001-T-133 — Approving suggestions for Bash calls with redirection or tee targets and leading assignments

## Intent

Fix the suggestion defects of C001-REQ-0749 before the CLI saves suggestions (C001-T-085). As
built, the Bash suggestion names subcommands only: `make > /tmp/x` gets `Bash(make)` and
`echo hi > /tmp/x` gets none (D-012). A subcommand that keeps its leading assignment
(C001-REQ-0732) matches no allow rule, so `FOO=bar make && cargo build` gets only
`Bash(cargo build)` (D-013). A suggested path does not escape `{` and `}` (D-020), and a rule whose
text holds unbalanced parentheses is carried although it cannot be saved and read back
(parenthesis drop, Q-parenpath-02). After this task each suggestion approves the same call, or the
request carries an empty list where C001-IF-011 §9 excludes the call.

- **Scope (Q-t133split-01, 10-spec questions-log Round 33):** this task keeps D-012, D-013, D-020 and the parenthesis drop (C001-IF-011 §11). The path and matching defects D-019, D-021 to D-025, D-027, D-028, D-030, D-031, D-032, D-036 and D-037 (`>&WORD`, Q-dupredirect-01, Round 37) are C001-T-134; the read-path defects D-026, D-029, D-033, D-034 and D-035 are C001-T-135 (Q-readonlypaths-01). Both run after this task.
- **Timing (P-01):** Q-redirfix-01 (20-plan questions-log Round 7) puts the fix before C001-M-06. Q-bashassignsuggest-01 (10-spec Round 24) folds D-013 into it; Q-bashassignrule-01 (Round 30) chose the exact rule with the assignment; Q-braceescape-01 and Q-parenpath-02 (Round 31) added D-020 and the drop.
- **Interfaces:** C001-IF-011 §4.3 item 1, §4.4, §9 "Bash suggestions", "Paths in suggested rules", "Excluded Bash calls", "Rules that cannot be written", §11; C001-IF-001 §8 (doc comment of `PermissionRequest::suggestions`).
- **Scenarios:** C001-TS-07509 and C001-TS-07510 (C001-AC-0732.1: the exact allow rule of a subcommand that keeps its assignment, and that it lifts no deny or ask rule), C001-TS-07511 to C001-TS-07514 (C001-AC-0749.1: the accepted suggestion approves the same call in turn 2; the excluded calls; balanced parentheses; escaped braces). All run in `callback.rs`, the C001-T-133 extension of C001-TC-043 (`60-test-plan.md` §4.3), without rows 1, 6 and 7 of each block of C001-TS-07511 (`make > /tmp/x`, `FOO=bar make > /tmp/x`, `make >&/tmp/x`) and rows 4 and 5 of the every-platform block of C001-TS-07512 (`make >&"$LOG"`, `> out.txt`): they need the words-only matching text of D-019, the `>&WORD` write of D-037 or the redirections-only rule of critic CR-82, and run in C001-TC-112 (C001-T-134; critic CR-90, `60-test-plan.md` §11 item 72). Rows 14 and 15 of C001-TS-07509 (`LANG=C` under `Bash(LANG=C)` and `Bash(*)`) are part of that extension. Rows 6 and 7 of C001-TS-0743 (`LANG=$X make release`, `LANG=C NOT_ON_LIST=1 make release`) run in `bash_rules.rs`, which this task extends in C001-TC-037; rows 1 to 5 stay as C001-T-120 built them (critic CR-93, `60-test-plan.md` §12).
- **Kept out:** a target with an unquoted expansion (`make > $OUT`) and a protected target keep an empty list, and so do unparseable commands, commands without a subcommand and calls sent by an ask rule (C001-T-130). The resolution of the target paths themselves (Git Bash mounts, `~`, targets the shell does not open as files, `>&WORD`) and the words-only text of every subcommand without leading assignments are C001-T-134; this task takes the targets as the analysis resolves them today.
- **Size:** M (six scenarios in one test file and two rows of C001-TS-0743 in another; one branch of the suggestion step, one matcher kind, two characters in `escape_pattern` and one parse-back check).
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/permission/engine.rs` › `Inner::suggestions`, Bash branch (created by C001-T-045, changed by C001-T-130) | The update is built from the decision of the same call: a `Bash` rule for each subcommand not yet approved, the exact text of a subcommand that keeps its assignments, and a Read or Edit rule for each redirection or `tee` target that asked, in one `AddRules` update (C001-IF-011 §9 "Bash suggestions"; D-012, D-013) |
| modify | `crates/oxigent-core/src/permission/bash/model.rs` › `SubCommand::stripped`, `SubCommand::matching_text` | A subcommand that keeps its leading assignments has its whole text, built from its words (no redirection, words joined by one space), as matching text for allow rules (C001-IF-011 §4.3 item 1, §4.4, §11 "Shared code"; D-013) |
| modify | `crates/oxigent-core/src/permission/bash/matcher.rs` › `approved_by_rules` | Such a subcommand matches an allow rule only by equality with the specifier, never as a pattern and never by a bare `Bash` rule; deny and ask matching unchanged (D-013) |
| modify | `crates/oxigent-core/src/permission/suggest.rs` › `escape_pattern` | `{` and `}` escaped (D-020) |
| modify | `crates/oxigent-core/src/permission/suggest.rs` › `add_rules` | No update when a rule's text form does not parse back to the same rule under C001-IF-011 §2 (Q-parenpath-02) |
| add | `crates/oxigent-core/src/permission/engine.rs`, `suggest.rs`, `bash/matcher.rs` › `#[cfg(test)]` modules | Module-level checks: `make > /tmp/x`, `echo hi > /tmp/x`, a `tee` target, `FOO=bar make && cargo build`, `FOO=bar timeout 5 make`, `FOO=bar` alone, `make > $OUT`, `/data/a{b}.txt`, an unbalanced `(` in a path and in a Bash text |
| modify | `crates/oxigent/src/permission.rs` › doc comment of `PermissionRequest::suggestions` | Text of C001-IF-001 §8 as revised |
| modify | `crates/oxigent-core/tests/callback.rs` › tests (created by C001-T-045, extended by C001-T-046 and C001-T-130) | C001-TS-07509 to C001-TS-07514, without the rows that C001-TC-112 runs, with the data of the C001-T-133 extension of C001-TC-043: recording permission handler, stub Bash and Read tools under the built-in names, the targets per platform, the files with parentheses and braces |
| modify | `crates/oxigent-core/tests/bash_rules.rs` › `…_ts_0743` (created by C001-T-120) | Rows 6 and 7 of C001-TS-0743 added (`LANG=$X make release`, `LANG=C NOT_ON_LIST=1 make release`); rows 1 to 5 unchanged (C001-TC-037; critic CR-93) |

## Preconditions

- C001-T-130 done. Through it, C001-T-046, C001-T-045 and the Bash analysis of C001-T-039 and C001-T-040 are done.
- The spec revision for D-012, D-013 and D-019 to D-037 is done: C001-REQ-0749, C001-REQ-0732, C001-IF-011 §4.3, §4.4, §9, §11 and C001-IF-001 §8 are revised, the scenarios are defined, and G2 and G3 are approved again (10-spec questions-log Rounds 29 to 38; `handoff.md`, rule "Bash analysis defects D-012, D-013 and D-019 to D-037").
- The revision changes no `*.schema.json` file, so this task copies none (`handoff.md`, rule "Schema copies").

## Step outline (no production code)

1. Read C001-IF-011 §9 "Bash suggestions", "Excluded Bash calls", "Rules that cannot be written" and §4.3 item 1. List the call kinds that carry an approving suggestion and the ones that keep an empty list.
2. Write C001-TS-07509 to C001-TS-07514, without the rows that C001-TC-112 runs (C001-T-134), rows 6 and 7 of C001-TS-0743 in `bash_rules.rs`, and the module-level checks first; run them and record which fail on the code as built. Each suggestion check accepts the update and checks that the same call is then approved, not just the rule text.
3. D-013 in the matcher: give a subcommand that keeps its assignments (nothing stripped, wrappers included) its whole text for allow matching, compared by equality only; keep it out of the read-only set; leave deny and ask matching on the text with the assignments removed (C001-REQ-0731). Build that text from the subcommand's words, without its redirections and with the words joined by one space: D-013's exact rule needs it, so this task builds it, not C001-T-134 (C001-IF-011 §11 "Shared code" and "Order of the tasks"; critic CR-90). Row 2 of C001-TS-07509 (`FOO=bar   make`) therefore stays in C001-TC-043. Every other subcommand keeps its as-built text; D-019 builds it in C001-T-134, which keeps this text.
4. D-012 in the suggestion step: take the redirection and `tee` targets and their own check outcomes from the analysis the decision used (C001-T-040, C001-IF-011 §4.6), so suggestion and decision cannot disagree; add the Read or Edit rule of each target that asked, in the path text of §9 "Paths in suggested rules" and both forms where they differ (§9 "Both forms", C001-T-130). Add the exact rule of each subcommand of step 3.
5. D-020: escape `{` and `}` in `escape_pattern`.
6. Parenthesis drop: in `add_rules`, write each rule's text form, parse it back under §2 and return no update when the result differs.
7. Keep every exclusion of §9: unquoted expansions in a target, protected targets, unparseable commands, commands without a subcommand, ask rules (empty list).
8. Update the doc comment of `PermissionRequest::suggestions` to C001-IF-001 §8.
9. Run the callback, engine and Bash-rule tests. Rows 1 to 5 of C001-TS-0743, C001-TS-07504, C001-TS-07505, C001-TS-07507, C001-TS-0764 and the Bash scenarios of C001-T-120 still pass. A failure there is a defect in this change, not a reason to change those scenarios.

## Verification

- `cargo test -p oxigent-core --test callback`
- `cargo test -p oxigent-core --lib permission::engine`
- `cargo test -p oxigent-core --lib permission::suggest`
- `cargo test -p oxigent-core --lib permission::bash`
- `cargo test -p oxigent-core --test bash_rules` (the C001-T-120 scenarios and C001-TS-0743 with its rows 6 and 7)
- `cargo test -p oxigent --doc`

## Done when

- [ ] C001-TS-07509 to C001-TS-07514 pass on Linux, macOS and Windows, each platform block on its leg (C001-DOD-007), without rows 1, 6 and 7 of each block of C001-TS-07511 and rows 4 and 5 of the every-platform block of C001-TS-07512, which pass in C001-TC-112 with C001-T-134; rows 2, 14 and 15 of C001-TS-07509 pass here
- [ ] C001-TS-0743 passes in `bash_rules.rs` with its rows 6 and 7 on Linux, macOS and Windows (C001-TC-037)
- [ ] Rows 1 to 5 of C001-TS-0743, C001-TS-0764, C001-TS-07504, C001-TS-07505, C001-TS-07507 and the C001-T-120 Bash scenarios still pass
- [ ] The module-level checks show the accepted suggestion approves the same call for redirection, `tee`, leading-assignment and brace-path calls, and the unquoted-expansion target, the protected target and the unbalanced-parenthesis rules leave an empty list
- [ ] The task is reported `done` with the commit, so that the conductor can close D-012, D-013 and D-020 before C001-M-06 starts
- [ ] Progress reported
