---
id: "C001-T-130"
title: "Suggested Read and Edit rules for both forms of a path"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-046]
implements: [C001-REQ-0749, C001-REQ-0768, C001-REQ-0772]
satisfies_ac: []
verified_by: [C001-TS-07504, C001-TS-07505, C001-TS-07507]
components: [C001-COMP-005]
risk_refs: []
estimate: M
report: { commit: 12b75df, completed_at: 2026-12-02, notes: "Two-form suggestions, none under ask rules; §8 allow step now per form (needed for TS-07505); TS-07504/07505/07507 pass" }
---

# C001-T-130 — Suggested Read and Edit rules for both forms of a path

## Intent

Fix defect D-008 (Q-suggestforms-01, 10-spec questions-log Round 18): C001-IF-011 §8 approves a
path call only when both the lexical and the resolved form of its path match an allow rule, so a
suggestion that names the lexical form only does not approve the same call through a symbolic
link, macOS `/var` or a Windows 8.3 name (C001-REQ-0749). The suggestion builder of C001-T-045 now
holds one rule per form when the forms differ, in one `AddRules` update, lexical first
(C001-IF-011 §9 "Both forms"); §8 stays unchanged. C001-T-045 is done, so the change is a new task;
accepting the update needs the session updates of C001-T-046. The task also removes the suggestions
from a call that an ask rule sent to the callback (Q-askrulesuggest-01, 10-spec questions-log Round
23; C001-REQ-0772).

- **Interfaces:** C001-IF-011 §6 (case rule), §8 "Text of the forms", "Absolute patterns", "Anchors of relative patterns", §9 "Paths in suggested rules", "Both forms", "Ask rules and protected paths"; C001-IF-001 §8 (`PermissionRequest::suggestions`, `DecisionReason`).
- **Critic fixes of the revision (10-spec `90-critic-report.md`):**
  - CR-47: the two rule texts are written in the text of §8 "Text of the forms" (`/` separators; on Windows no `\\?\` prefix before a drive path and an upper-case drive letter) and compared under the case rule of §6 at the path: without regard to case on Windows, exactly on Linux, and exactly on macOS (case rule unknown). Equal texts give the lexical rule only.
  - CR-46 and Q-askrulesuggest-01 ("No suggestion"): a call whose decision reason is `AskRule` or `ProtectedPath` gets an empty `suggestions` list, whatever the tool (C001-IF-011 §9 "Ask rules and protected paths", C001-REQ-0772, C001-REQ-0749). As built, `permission/engine.rs` › `Inner::suggestions` returns early only for `ProtectedPath` and builds the §9 suggestions for `AskRule`; this task changes that. The change is one more variant in the early return; nothing else in the suggestion step changes.
  - §9 table and "Paths in suggested rules" as revised: a Read or a Glob or Grep search path below the primary working directory gets the `/` form, used when the path's text starts with the text of that directory's lexical form followed by `/`, compared exactly; otherwise the `//` form.
- **Out of scope:** some Bash calls keep their as-built suggestion: a call that asks only because of a redirection or `tee` target (defect D-012; Q-bashredirsuggest-01, Round 23) and a subcommand with a leading assignment that no allow rule can match (defect D-013; Q-bashassignsuggest-01, Round 24) (C001-IF-011 §9). C001-T-133 fixes both at the end of C001-M-05, after their own spec revision (Q-redirfix-01, 20-plan questions-log Round 7).
- **Scenarios:** C001-TS-07504 (Read, Glob and Grep through a linked directory: one update, two rules in order, no add-directories update), C001-TS-07505 (the accepted two-rule update approves the same Read and Write call in turn 2 without a callback call) and C001-TS-07507 (five rows: ask rules on a Read, on a Write in mode `acceptEdits`, on a Bash call and on a protected-path Write, and a protected path with no rule; each asks the callback once with an empty suggestion list).
- **Size:** M (three scenarios, the two-form builder and a one-variant change in the engine).
- **Links on every platform:** a symbolic link on Linux and macOS, a directory junction on Windows (no elevated rights); the scenario paths map onto a per-test temporary root.
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/permission/suggest.rs` › suggestion builder (created by C001-T-045) | Rule for the lexical form, then the rule for the resolved form unless the two rule texts are equal under the case rule of §6 at the path; both in the text of §8 "Text of the forms" and escaped as §9 states; paths relative to the primary working directory are taken relative to the resolved form of that directory for the second rule; the `/` or `//` choice of §9 "Paths in suggested rules" made per form |
| modify | `crates/oxigent-core/src/permission/suggest.rs` › module documentation | Its last sentence names both cases without a suggestion: a call that an ask rule or a protected path sent to the callback (C001-REQ-0772) |
| add | `crates/oxigent-core/src/permission/suggest.rs` › `#[cfg(test)]` module | Module-level checks of the forms: Windows texts (no `\\?\`, upper-case drive letter, `//C:/…` for an absolute Read rule), forms differing only in letter case (one rule on Windows, two on Linux and macOS), a UNC path (two rules) |
| modify | `crates/oxigent-core/src/permission/engine.rs` › `Inner::suggestions` | The early return that gives no update for decision reason `ProtectedPath` also covers `AskRule`; the doc comment states both reasons and cites C001-IF-011 §9 "Ask rules and protected paths" and C001-REQ-0772 |
| add | `crates/oxigent-core/src/permission/engine.rs` › `#[cfg(test)]` module | Module-level checks of §9 "Ask rules and protected paths" (CR-46, Q-askrulesuggest-01): under the ask rule `Read(//work/proj/a.txt)`, with the primary working directory `/work/proj`, a Read of that file gets decision reason `AskRule` and no suggestion; a Write on a protected path gets decision reason `ProtectedPath` and no suggestion; a Read with no rule outside the working directories still gets its §9 suggestion |
| modify | `crates/oxigent/src/permission.rs` › doc comment of `PermissionRequest::suggestions` | Text of C001-IF-001 §8: no suggestion when the target is protected or an ask rule sent the call |
| modify | `crates/oxigent-core/tests/callback.rs` › tests (created by C001-T-045, extended by C001-T-046) | C001-TS-07504, C001-TS-07505 and C001-TS-07507 (five rows) with the recording permission handler and stub tools under the built-in names |

## Preconditions

- C001-T-046 done (session updates applied; through it C001-T-045 and the path normalisation of C001-T-038).

## Step outline (no production code)

1. Take both forms, as text, from the same path resolution the engine uses for §8 (C001-T-038, `permission/path.rs`, which already writes Windows forms without the `\\?\` prefix of a drive path and with an upper-case drive letter), so the suggestion and the decision cannot disagree.
2. Build the rule for each form with the table of §9: `/<path below the primary working directory>` taken below the lexical form of that directory for the lexical rule and below its resolved form for the resolved rule, `//<absolute path>` otherwise. The matching side needs no change: `permission/pattern.rs` (C001-T-038) already anchors a relative pattern at both forms of the directory, as §8 "Anchors of relative patterns" now states.
3. Compare the two rule texts under the case rule of §6 at the path (C001-T-038's case rule): equal on Windows when they differ only in letter case; exact on Linux; exact on macOS, where the rule is unknown. Write the resolved rule only when they differ; keep the order lexical, then resolved, in one `AddRules` update.
4. Apply §9 "Ask rules and protected paths" in `engine.rs` › `Inner::suggestions`: the decision reason alone decides, so the early return for `ProtectedPath` takes `AskRule` too, before any rule is built; update the doc comment. The ask rule decides at step 2 of C001-REQ-0715, so the request also carries no blocked path (C001-IF-011 §9). Leave as built the Bash calls of defects D-012 and D-013, which C001-T-133 fixes.
5. Write the module-level checks of the two module rows of the Targets (forms in `suggest.rs`, decision reasons in `engine.rs`).
6. Canonicalise the temporary root the tests map scenario paths onto, so that rows whose forms are equal (C001-TS-0793, C001-TS-0764, C001-TS-0794) still give one rule on macOS, where temporary directories live under `/var`.
7. Write C001-TS-07504 and C001-TS-07505; create the link per platform before each row.
8. Write C001-TS-07507: one row per example, each with a fresh recording callback; assert one callback call, the decision reason of the row and an empty suggestion list. Rows 1 and 2 need the ask rule to reach the callback at all (the built-in read approval and mode `acceptEdits` would approve them otherwise); row 4 reaches the ask rule before the protected-path check.
9. Run the existing callback scenarios whose ask row goes through an ask rule (row 4 of C001-TS-0788, the ask row of C001-TS-0728): they check no suggestion and still pass; a failure is a defect against that scenario, not a reason to keep a suggestion.

## Verification

- `cargo test -p oxigent-core --test callback`
- `cargo test -p oxigent-core --lib permission::suggest`
- `cargo test -p oxigent-core --lib permission::engine`

## Done when

- [ ] C001-TS-07504 and C001-TS-07505 pass on Linux, macOS and Windows, and C001-TS-0764, C001-TS-0793 and C001-TS-0794 still pass (C001-DOD-007)
- [ ] C001-TS-07507 passes on Linux, macOS and Windows, and C001-TS-0728 and C001-TS-0788 still pass
- [ ] A suggestion never holds an add-directories update (C001-REQ-0768)
- [ ] The module-level checks pass: Windows rule texts, case-only differences under the case rule of §6, a UNC path, and the ask-rule and protected-path calls of C001-IF-011 §9 carry no suggestion (CR-46, Q-askrulesuggest-01, C001-REQ-0772)
- [ ] Progress reported
