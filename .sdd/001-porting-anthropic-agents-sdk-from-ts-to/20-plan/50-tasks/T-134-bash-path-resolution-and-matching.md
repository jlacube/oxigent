---
id: "C001-T-134"
title: "Bash path resolution and matching: redirections, evaluating parts, nesting bound, Git Bash mounts and HOME"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: todo
depends_on: [C001-T-133]
implements: [C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0733, C001-REQ-0734, C001-REQ-0736, C001-REQ-0738, C001-REQ-0773, C001-REQ-0774, C001-REQ-0723, C001-REQ-0749]
satisfies_ac: [C001-AC-0727.1, C001-AC-0728.1, C001-AC-0729.1, C001-AC-0730.1, C001-AC-0733.1, C001-AC-0734.1, C001-AC-0736.1, C001-AC-0773.1, C001-AC-0774.1, C001-AC-0723.1, C001-AC-0749.1]
verified_by: [C001-TS-07508, C001-TS-07515, C001-TS-07516, C001-TS-07517, C001-TS-07518, C001-TS-07519, C001-TS-07520, C001-TS-07522, C001-TS-07523, C001-TS-07524, C001-TS-07525, C001-TS-07526, C001-TS-07527, C001-TS-07534, C001-TS-07535, C001-TS-07537, C001-TS-07538, C001-TS-07539, C001-TS-07540, C001-TS-07541, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-0711, C001-TS-0712, C001-TS-0732, C001-TS-0747, C001-TS-07511, C001-TS-07512, C001-TC-109, C001-TC-110, C001-TC-111, C001-TC-112, C001-TC-113]
components: [C001-COMP-005, C001-COMP-016, C001-COMP-014]
risk_refs: [C001-RISK-006, C001-RISK-005, C001-RISK-029, C001-RISK-031]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-134 — Bash path resolution and matching: redirections, evaluating parts, nesting bound, Git Bash mounts and HOME

## Intent

Close the Bash-analysis defects that C001-IF-011 §11 gives to the path-resolution task split from
C001-T-133 (Q-t133split-01, 10-spec questions-log Round 33): D-019, D-021 to D-025, D-027, D-028,
D-030, D-031, D-032, D-036 and D-037. After this task deny and ask rules see every subcommand the
shell runs, whatever its quoting, wrappers, redirections or nesting; evaluating constructs and
evaluating subcommands are approved only by their exact rule; redirections of compound commands
and `>&WORD` writes are checked; a text nested beyond the bound is unparseable instead of
overflowing the stack; and a Bash word is checked as the file the shell opens, through the Git
Bash mount table (C001-REQ-0774) and the shell's own `HOME` (C001-REQ-0773).

- **Defects and spec sections (C001-IF-011 §11):** D-019 §4.4 "Redirections are not part of the matching text", "Empty matching text" (redirections only, critic CR-82), §3 "Bash rules that name a redirection" (`never_matches`, C001-REQ-0723, critic CR-83); D-021 §8 "Git Bash paths without a drive" (Q-gitbashmap-01: session table from the shell; C001-REQ-0774); D-022 §8 "`~` in Bash words" (Q-tildehome-01); D-023 §5 "Words the shell evaluates" (Q-readonlyeval-01); D-024 §4.2 (substitutions inside expansions, arithmetic `for` headers, `case` patterns; Q-analysisgaps-01); D-025 §5 "Literal words"; D-027 §4.2 "Evaluating constructs", "Evaluating subcommands" (item 3 limited to builtins that take a name, Q-subscripttest-01, critic CR-79), §4.4 "Matching text of an evaluating construct", §5 items 3 and 4, §9 "Bash suggestions" item 1 (Q-evalallow-01, Q-evalwords-01); D-028 §4.6 "Redirections of compound commands and functions"; D-030 §2 (bare rules), §4.4 "Empty matching text"; D-031 §4.1 "Nesting bound" (counted over the whole analysis, critic CR-80; exact kinds, critic CR-81); D-032 §4.6 "Targets the shell does not open as files", §7; D-036 §4.3 item 2, §4.4 "Texts for deny and ask rules" (Q-denyrewrite-01); D-037 §4.6 "`>&WORD` and duplications", §9 "Bash suggestions" item 2 (Q-dupredirect-01, 10-spec Round 37; test first). Each section's code note names the as-built symbols this task changes.
- **Bypass mode stays as built (Q-bypassunresolved-01, 10-spec Round 38):** in `bypassPermissions` an unparseable or over-nested command and a target that cannot be resolved are approved unless a deny or ask rule matches (C001-IF-011 §4.6 "In every mode but `bypassPermissions`"). No code change in `crates/oxigent-core/src/permission/engine.rs` › `Inner::bash_call`; rows 4 and 5 of C001-TS-0711 and rows 3 and 4 of C001-TS-0712 check the built behaviour after this task's changes.
- **Architecture:** C001-COMP-016 runs the session query of D-021 and D-022 and C001-COMP-005 depends on it (architecture §2, §8.1, and the Round 32 entries); the adapter stays the only module that names brush-parser types (C001-ADR-002).
- **Tests first (C001-IF-011 §11):** two confirmation runs come before any fix (step 1): D-023 in the real shell (the `shell_confirm_` group of C001-TC-111) and D-031 on a 2 MiB stack in debug and release builds (C001-TC-110). Then every scenario of the five test cases and the D-037 module-level check of C001-TC-112 (the `>&WORD` forms) are written, and the rows that D-019, D-024, D-027, D-030, D-036 and D-037 name fail on the code as built (C001-TC-109 note, C001-IF-011 §4.6 code note for D-037).
- **Scenarios:** 23 whole scenarios and 20 rows of six others, in C001-TC-109 to C001-TC-113 (`60-test-plan.md` §4.5, §11 item 72):
  - whole: C001-TS-07508, C001-TS-07515 to C001-TS-07520, C001-TS-07522 to C001-TS-07527, C001-TS-07534, C001-TS-07535 and C001-TS-07537 to C001-TS-07544 (C001-TS-07543 and C001-TS-07544 hold the Windows rows split from C001-TS-07540 and C001-TS-07541 for C001-REQ-0774, critic CR-78);
  - rows: rows 5 and 6 of C001-TS-0732 (C001-TC-109; `never_matches`, one warning); rows 7 to 9 of C001-TS-0747 (C001-TC-112; `>&2`, `make && > out.txt`, `> out.txt`, critic CR-82); rows 1, 6 and 7 of each block of C001-TS-07511 and rows 4 and 5 of the every-platform block of C001-TS-07512 (C001-TC-112, moved from C001-TC-043, critic CR-90); row 4 of C001-TS-0711 and row 3 of C001-TS-0712 (C001-TC-112) and row 5 of C001-TS-0711 and row 4 of C001-TS-0712 (C001-TC-110) (Q-bypassunresolved-01). The other rows of these six scenarios stay in the tasks that run them (C001-T-120, C001-T-121, C001-T-133).
- **Order with C001-T-133 and C001-T-135:** this task follows C001-T-133 and comes before C001-T-135. Every row of C001-TS-07541 and C001-TS-07544 and the rows of C001-TS-07511 that C001-TC-112 runs expect the Read or Edit rule of a redirection target that C001-T-133 adds (D-012), hence the edge C001-T-133 → C001-T-134. C001-T-133 also builds the words-only text of a subcommand that keeps its leading assignments (D-013), which this task keeps when it builds every other text from the words (C001-IF-011 §11 "Shared code", `SubCommand::matching_text`). C001-T-135 changes the same functions after this task (`model.rs` › `wrapper_len` for D-036 here, `readonly.rs` › `read_only_operands` for D-023 here, `redirect.rs` › `file_accesses` for D-022, D-028, D-032 and D-037 here, `engine.rs` › `Inner::operand_path` for D-021 and D-022 here), so it starts from this task's commit.
- **Size:** L. 23 whole scenarios are inside the 13-to-24 band of the sizing rule (`10-strategy.md` §6), at its top; the 20 rows of earlier scenarios reuse the data of the same five test cases; the implementation is large across the adapter, the matcher, the rule loader, the engine and the process runner. P-01 kept one task with an overrun rule (Q-t134size-01, 10-spec questions-log Round 36; C001-RISK-031).
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/permission/bash.rs` › `analyse` | A nesting check before each parse that counts levels over the whole analysis, each re-parsed text starting at the level where it stands, and over-counts only as C001-IF-011 §4.1 states; a text beyond the bound is unparseable (D-031, critic CR-80, CR-81) |
| modify | `crates/oxigent-core/src/permission/bash/adapter.rs` › `Walker::simple`, `Walker::pieces`, `Walker::compound`, `Walker::command`, `Collected::item`, `redirect_nested_text` | Words from their own source spans (D-019); operands of parameter expansions, arithmetic `for` headers and `case` patterns walked for substitutions (D-024); each word's value without quotes and escapes (D-036); evaluating expansions decided on the word pieces and evaluating constructs emitted with their matching text (D-023 item 1, D-027); redirections of compound commands and function bodies recorded (D-028); process-substitution words marked (D-025); `>&` and `<&` duplication targets walked for substitutions (D-037) |
| modify | `crates/oxigent-core/src/permission/bash/model.rs` › `SubCommand`, `SubCommand::matching_text`, `literal`, `wrapper_len` | A kind for evaluating constructs and evaluating subcommands (D-027); matching text of the words alone, keeping C001-T-133's text for a subcommand with leading assignments (D-019); a simple command of redirections only left out of the subcommands for allow rules and the read-only set (critic CR-82); the empty text of an assignments-only or redirections-only subcommand for deny and ask rules (D-030); the unquoted matching text with `exec` and `env` stripped for deny and ask rules only (D-036); `(`, `{`, `}` and a leading `=` not literal (D-025) |
| modify | `crates/oxigent-core/src/permission/bash/matcher.rs` › `restriction_matches`, `approved_by_rules` | Bare `Bash` and `*` deny or ask rules on every parsed command (D-030); deny and ask specifiers against both texts (D-036); evaluating kinds approved by an equal allow rule only, through the equality of C001-T-133's D-013 change (D-027) |
| modify | `crates/oxigent-core/src/permission/rules.rs` › `never_matches` | A Bash rule whose specifier names a redirection is ignored with the `permissions.rule_never_matches` warning, through a function of the Bash analysis that parses the specifier; arithmetic, `[[ … ]]`, process substitutions and the suggested construct rules kept (C001-REQ-0723, D-019, critic CR-83) |
| modify | `crates/oxigent-core/src/permission/bash/readonly.rs` › `NO_OPERANDS`, `read_only_operands` | The forms of C001-IF-011 §5 item 2 (`printf` options, `%n`, numeric conversions with a non-number word; `test` and `[` with `-v`, `-R` or an arithmetic operator), named file descriptors; no construct approved (D-023, D-027) |
| modify | `crates/oxigent-core/src/permission/bash/redirect.rs` › `file_accesses`, `access_of` | Redirections of compound commands and function bodies (D-028); `/dev/tcp/…`, `/dev/udp/…` and zsh's `>!` unresolvable (D-032); the tilde rule decided on the word as written (D-022); `[N]>&WORD` and `[N]<&WORD` decided on the value of WORD: digits, the move form and `-` are duplications, any other literal value after `>&` is a write, `<&WORD` no file access, a non-literal WORD unresolvable (D-037) |
| modify | `crates/oxigent-core/src/permission/engine.rs` › `Inner::operand_path`, `native`; `Inner::suggestions` | Git Bash paths without a drive mapped by the longest mount point of the session table, Bash words only (D-021); `~` from the shell's `HOME`, other tilde prefixes unresolvable, UNC exclusion on the result (D-022); the exact rule of each evaluating part in the suggestion (D-027); the Edit rule of a `>&WORD` write through the target rules of C001-T-133 (D-037). `Inner::bash_call` unchanged (Q-bypassunresolved-01) |
| modify | `crates/oxigent-core/src/permission/path.rs` › `from_git_bash` | Only the drive form stays here; paths without a drive go through the session table (D-021) |
| add | `crates/oxigent-core/src/process/shell.rs` › session query beside `SessionShell` (C001-COMP-016) | On Windows, one Git Bash run per session at the first check that needs it, without start-up files, with the session environment and a 10 000 ms limit, printing the `HOME` record (NUL-terminated) then `/proc/mounts`; the outcome, failure included, kept for the session (C001-IF-011 §8) |
| modify | `crates/oxigent/src/start.rs` › `engine` | The engine gets the session environment's `HOME` (from `tool_env`) on Linux and macOS instead of `std::env::home_dir()` for Bash words (D-022) |
| add | `crates/oxigent-core/src/permission/**` › `#[cfg(test)]` modules | Module-level checks per defect: matching text, unquoted text and subcommand list per row (C001-TC-109); `never_matches` per example of C001-IF-011 §3 "Bash rules that name a redirection", `Bash((( n > 1 )))` and `Bash(<<< $((n)))` kept (C001-TC-109); a test at the bound for each nesting kind on a 2 MiB stack, the bound spread over nested substitutions included (C001-TC-110); the `>&WORD` forms of §4.6 as file accesses or none, written before the fix (C001-TC-112, D-037); literal-word cases; mount-table parsing and longest-prefix mapping; the `HOME` record parsing |
| add | `crates/oxigent-core/tests/bash_matching.rs` | C001-TC-109: C001-TS-07508, C001-TS-07515 to C001-TS-07519, C001-TS-07522, C001-TS-07523, rows 5 and 6 of C001-TS-0732 |
| add | `crates/oxigent-core/tests/bash_nesting.rs` (own test binary) | C001-TC-110: C001-TS-07520 (rows 16 and 17: 81 levels over two texts, on a 2 MiB stack in the debug build), row 5 of C001-TS-0711, row 4 of C001-TS-0712 and the D-031 confirmation run |
| add | `crates/oxigent-core/tests/bash_readonly_eval.rs` | C001-TC-111: C001-TS-07524 to C001-TS-07527 and the `shell_confirm_` group (D-023) |
| add | `crates/oxigent-core/tests/bash_redirect_targets.rs` | C001-TC-112: C001-TS-07534, C001-TS-07535, rows 7 to 9 of C001-TS-0747, rows 1, 6 and 7 of each block of C001-TS-07511, rows 4 and 5 of the every-platform block of C001-TS-07512, row 4 of C001-TS-0711 and row 3 of C001-TS-0712, and the zsh `>!` module-level check |
| add | `crates/oxigent-it/tests/bash_shell_paths.rs` | C001-TC-113: C001-TS-07537 to C001-TS-07544 (Windows blocks prefixed `gitbash_`); every file below `<T>` carries the per-test prefix `<U>` |
| add | `crates/oxigent-it/src/bin/gitbash-recorder.rs` | Test helper of C001-TC-113: logs each start with its arguments and runs the real Git Bash; a mode that exits with status 1 for the session query |
| modify | `.github/workflows/ci.yml` › job `test` | A step `cargo test --release -p oxigent-core --test bash_nesting` (C001-TC-110, `60-test-plan.md` §7) |

## Preconditions

- C001-T-133 done (the Read and Edit rules of redirection targets in suggestions, which C001-TS-07541, C001-TS-07544 and the C001-TC-112 rows of C001-TS-07511 expect, and the D-013 text this task keeps).
- The spec revision for D-012, D-013 and D-019 to D-037 is approved (G2 and G3), as for C001-T-133.
- Git Bash on the `win-gb` runner, zsh where the runner has it (macOS legs); no new crate (`handoff.md`, rule "No `unsafe` code").

## Step outline (no production code)

1. **Confirmation runs, before any fix.** (a) D-023: write the `shell_confirm_` tests of C001-TC-111, which run the forms of items 2 and 3 of C001-IF-011 §5 in the real shell with a subscript holding a command substitution that creates a marker file; run them on bash (`unix`), Git Bash (`win-gb`) and zsh where present. (b) D-031: write the C001-TC-110 test that analyses a 10 000-level command of each nesting kind of §4.1, and 64 levels inside each of `MAX_DEPTH` nested substitutions, unquoted and inside double quotes, on a thread with a 2 MiB stack; run it in a debug and a release build. Record per form and per kind what happened in the task report note; both groups stay in the suite.
2. **Scenario tests first.** Write the scenarios and rows of C001-TC-109 to C001-TC-113 and the module-level checks of the Targets with the data of `60-test-plan.md` §4.5, among them the D-037 check of the `>&WORD` forms and rows 16 and 17 of C001-TS-07520; give every file below `<T>` in C001-TC-113 the per-test prefix `<U>`, so its tests can run at the same time. Run them and record the rows that fail on the code as built.
3. **D-031:** add the nesting check before each parse, counted over the whole analysis (critic CR-80): each re-parsed text counts one level and starts at the level where it stands in its enclosing text, quoted or not. When step 1 shows that 64 levels overflow a 2 MiB stack in a debug build, lower the bound (not below 16) or run the analysis on a thread with a larger stack, as §4.1 allows, and set C001-TS-07520's levels to match (note under C001-AC-0729.1).
4. **D-019 and D-036:** build the matching text from the words alone, each from its own span, keeping C001-T-133's text for a subcommand with leading assignments; leave a simple command of redirections only out of the subcommands for allow rules and the read-only set (critic CR-82); give each word its value and build the unquoted text with `exec` and `env` stripped, used by deny and ask rules beside the text as written; allow rules and the read-only set stay on the text as written. Have `never_matches` ignore a Bash rule whose specifier names a redirection (§3, critic CR-83).
5. **D-030:** match a bare `Bash` or `*` deny or ask rule on every parsed command, and a specifier on the empty text of an assignments-only or redirections-only subcommand.
6. **D-024 and D-025:** walk the operand texts of parameter expansions, arithmetic `for` headers and `case` patterns for substitutions; make `(`, `{`, `}`, a leading `=` and process-substitution words non-literal.
7. **D-023 and D-027:** apply item 2 of §5 in `read_only_operands`; decide evaluating expansions on the word pieces; emit each evaluating construct and mark each evaluating subcommand (item 3 only for the builtins that take a name, Q-subscripttest-01) with the kind the matcher compares by equality for allow rules and as a pattern for deny and ask rules; never read-only; the suggestion names each by its exact rule.
8. **D-028, D-032 and D-037:** check the redirections of compound commands and function bodies as file accesses; make `/dev/tcp/…`, `/dev/udp/…` and `>!` targets unresolvable (ask, empty suggestion list); decide `>&WORD` and `<&WORD` on the value of WORD as §4.6 lists, take the move form as a duplication, and walk duplication targets for substitutions.
9. **D-022:** take `HOME` from the session environment on Linux and macOS (no process) and from the session query on Windows; apply the tilde rules of §8 on the word as written; an unusable `HOME` makes each `~` word unresolvable.
10. **D-021:** build the session query in C001-COMP-016 (lazy, once per session, failure kept) and the mapping by the longest mount point in `operand_path` for Bash operands and targets only; the file tools stay unmapped. Build `gitbash-recorder` for C001-TS-07542, C001-TS-07543 and the failing-query rows.
11. Leave `Inner::bash_call` as built (Q-bypassunresolved-01); the bypass rows of C001-TS-0711 and C001-TS-0712 check it.
12. Add the release-build step to the `test` job.
13. Run the regression suites of the Verification list. C001-TS-0743, the Bash scenarios of C001-T-120 and C001-T-121 and the scenarios of C001-T-133 still pass; a failure there is a defect in this change, not a reason to change those scenarios. Leave `wrapper_len`, `read_only_operands`, `file_accesses` and `operand_path` with the D-036, D-023, D-022, D-028, D-032, D-037 and D-021 changes in place for C001-T-135 (C001-IF-011 §11 "Shared code").

## Verification

- `cargo test -p oxigent-core --test bash_matching`
- `cargo test -p oxigent-core --test bash_nesting` and `cargo test --release -p oxigent-core --test bash_nesting`
- `cargo test -p oxigent-core --test bash_readonly_eval`
- `cargo test -p oxigent-core --test bash_redirect_targets`
- `cargo test -p oxigent-it --test bash_shell_paths` (on `win-gb` with the `gitbash_` tests; filtered out in `win-nogb`)
- `cargo test -p oxigent-core --lib permission` and `cargo test -p oxigent-core --lib process`
- `cargo test -p oxigent-core --test bash_rules --test bash_readonly --test callback --test working_dirs --test modes --test rule_grammar` (regression; `rule_grammar` for the `never_matches` change)

## Done when

- [ ] The task report records the outcome of both confirmation runs: per form and shell for D-023, per nesting kind and build for D-031
- [ ] The D-037 module-level check of C001-TC-112 was written and run before the fix, and the report names the `>&WORD` forms that failed on the code as built
- [ ] C001-TS-07508, C001-TS-07515 to C001-TS-07520, C001-TS-07522 to C001-TS-07527, C001-TS-07534, C001-TS-07535 and C001-TS-07537 to C001-TS-07544 pass on Linux, macOS and Windows, each platform block on its leg, `gitbash_` tests on `win-gb` (C001-DOD-007)
- [ ] Rows 16 and 17 of C001-TS-07520 pass on a 2 MiB stack in the debug build (critic CR-80), and the release-build run of `bash_nesting` passes in the `test` job on the three platforms
- [ ] The rows of earlier scenarios pass in this task's test cases: rows 5 and 6 of C001-TS-0732 (C001-TC-109); rows 7 to 9 of C001-TS-0747, rows 1, 6 and 7 of each block of C001-TS-07511, rows 4 and 5 of the every-platform block of C001-TS-07512, row 4 of C001-TS-0711 and row 3 of C001-TS-0712 (C001-TC-112); row 5 of C001-TS-0711 and row 4 of C001-TS-0712 (C001-TC-110)
- [ ] Every file below `<T>` in C001-TC-113 carries the per-test prefix `<U>`, and the C001-TC-113 tests pass when run at the same time
- [ ] C001-TS-0743, the C001-T-120 and C001-T-121 Bash scenarios and the rows of C001-TS-07509 to C001-TS-07514 that C001-TC-043 runs still pass
- [ ] `Inner::bash_call` is unchanged (Q-bypassunresolved-01)
- [ ] No brush-parser type outside `adapter.rs` (C001-ADR-002); no new crate; no `unsafe`
- [ ] The task is reported `done` with the commit, so that the conductor can close D-019, D-021 to D-025, D-027, D-028, D-030, D-031, D-032, D-036 and D-037
- [ ] Progress reported
