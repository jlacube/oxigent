---
id: "C001-PLAN-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 20-plan
status: draft
reviewed_ids: [C001-T-134, C001-T-133, C001-T-135, C001-T-085, C001-T-039, C001-T-094, C001-T-048, C001-T-052, C001-T-122, C001-TC-109, C001-TC-110, C001-TC-111, C001-TC-112, C001-TC-113, C001-TC-115, C001-TC-037, C001-TC-043, C001-TS-07518, C001-TS-07520, C001-TS-07524, C001-TS-07533, C001-TS-07537, C001-TS-07538, C001-TS-07539, C001-TS-07540, C001-TS-07541, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-07545, C001-TS-0711, C001-TS-0712, C001-AC-0706.1, C001-AC-0728.1, C001-AC-0729.1, C001-AC-0773.1, C001-AC-0774.1, C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0733, C001-REQ-0736, C001-REQ-0738, C001-REQ-0749, C001-REQ-0773, C001-REQ-0774, C001-NFR-009, C001-IF-011, C001-COMP-005, C001-COMP-016, C001-M-05, C001-RISK-029, C001-RISK-031, C001-RISK-032, C001-RB-001]
---
# Critic report — CHG-001 20-plan

## Revision re-review — plan update for D-038 to D-041 (2026-12-05)

### Scope and checks

**Scope.** Focused re-review of the 20-plan changes made after G2 was approved again on 2026-12-05 (commit 2ba3b31, which closed 10-spec questions-log Round 39: Q-mountparse-01, Q-casenesting-01 and Q-ts07518rows-01, with D-039 a wording change only). The changes were committed with 2ba3b31 or sit in the working tree:
- C001-T-134: its status; the "Status" and "Size after Round 39" bullets; Targets; preconditions; the remaining steps 10, 3, 2, 12 and 13; "Done when". `verified_by` adds C001-TS-07545 and `risk_refs` adds C001-RISK-032.
- `70-risks.md`: C001-RISK-032 is new; C001-RISK-029 and C001-RISK-031 are updated.
- `handoff.md`: "Schema copies", the Bash-defects rule (state on 2026-12-05, rules 1, 2 and 7) and the C001-M-05 gate.
- `60-test-plan.md`: the §1 counts, C001-TC-109, C001-TC-110 and C001-TC-113, the CAP-07 platform-tag row, the C001-M-07 exit, §11 item 73, and the §12 prose and row.
- `10-strategy.md`: the §4.5 prose and its Round 39 row, and §6.

C001-T-133 changes only its status and report (done in 44b19d0). The review also covers the IDs linked to these changes; the set is in the frontmatter. CR-36 to CR-43 are re-verified (status lines in their section). P-01's Round 39 answers are taken as final. Known and not reported: "23 whole scenarios" in the description of C001-RISK-031.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 16 NFR, 135 tasks, 1012 of 1012 TS mapped); 4 open items.
- `git diff --stat ad8e7e2 -- 20-plan`: 7 files, 132 insertions, 61 deletions (`80-traceability.md` is generated). `git diff --stat` of the working tree: `10-strategy.md` and the T-134 "Size" bullet.
- Code state (data, read-only git): `git show --stat` of 22615f0, 0e311e5, 081be51 and 124258d; `git show 124258d -- .github/workflows/ci.yml`; `git log` with dates; `git status --short`; `crates/oxigent-core/tests/bash_readonly_eval.rs` at HEAD.
- Read in full: C001-T-134 and C001-T-135; the diffs above; `handoff.md:124-187` and `:232`; `10-strategy.md:98-103`, `:241-266` and `:336-455`; `00-index.md:20-34`; `75-rollout.md:72-91`.
- Spec text (data): `permission-rules.md` §4.1 (`:101-167`), §4.2 (`:169-300`), §5 "Words the shell evaluates" (`:910-979`) and §8 (`:1192-1390`); CAP-07 `acceptance.md:820-929`, `:1694-1955` and `:2955-2973`; `questions-log.md:1089-1124`; `nfr.md:112-120`; the defects in `change.md:15-56`.
- **Not verifiable here:** how the Git for Windows of the `windows-latest` image writes `/proc/mounts` and mounts `/tmp` (D-038 was seen in a local `win-gb` run, `change.md:53`); the parse time of 8 nested `case` commands.

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 5 |

| Finding | Severity | Owner |
|---|---|---|
| CR-44 | minor | planner |
| CR-45 | minor | planner; test designer |
| CR-46 | minor | test designer; planner |
| CR-47 | minor | planner |
| CR-48 | minor | planner; test designer |

### CR-44 — The resume record of C001-T-134 misses commit 124258d: step 12 is listed as remaining though done, the "uncommitted changes" do not exist, and the overrun judgement rests on "three commits within the hour"
- **Severity:** minor
- **Refs:** C001-T-134, C001-RISK-031, C001-TC-110, C001-TC-113, C001-M-05
- **Evidence:**
  - The task file names no commit for D-022 and lists step 12 as remaining: "D-022 is done on Linux and macOS. Remaining, in this order: …; then steps 12 and 13." — `20-plan/50-tasks/T-134-bash-path-resolution-and-matching.md:34`. And: "12. Add the release-build step to the `test` job (remaining: none of the three commits above changes `.github/workflows/ci.yml`)." — `T-134…:110`.
  - Commit 124258d is "C001-T-134: D-022 the shell session's HOME for a leading ~ of Bash path words; CI release step for bash_nesting", dated 2026-12-05 00:17, before the G2 commit 2ba3b31 at 00:34 (data from `git show 124258d`). It changes `.github/workflows/ci.yml | 2 +`, adding "name: Bash nesting bound in a release build (C001-TC-110, C001-T-134; defect D-031)" and "run: cargo test --release -p oxigent-core --test bash_nesting". It also adds "TC-113 tilde rows (TS-07538 to TS-07541; Windows blocks wait for D-021/D-038)" (`crates/oxigent-it/tests/bash_shell_paths.rs | 372 +++`), and changes `start.rs`, `redirect.rs`, `readonly.rs`, `model.rs` and `engine.rs`.
  - Step 2 records only "Done for C001-TC-109 to C001-TC-112 (0e311e5)" (`T-134…:90`). The Targets rows of `start.rs` and the tilde part of `redirect.rs` (`:62`, `:58`) are not marked done.
  - "The implementer's uncommitted changes on branch `c001-m-05-sessions` stay theirs; the task resumes from them." — `T-134…:77`; "The uncommitted changes in the working tree of branch `c001-m-05-sessions` belong to the implementer of C001-T-134; leave them to that implementer." — `handoff.md:151-152`. But `git status --short` lists only files under `.sdd/` and `.claude/`: no code change is uncommitted.
  - "C001-T-134 has used well under one: it started on 2026-12-04 at 17:37 and its three commits followed within the hour." — `T-134…:44`. In `git log`, 5af8b50 "C001-T-134 in progress" is at 2026-12-04 17:37:48 and 124258d at 2026-12-05 00:17:27, 6 h 40 min later. The status of C001-RISK-031 (`70-risks.md:49`) and the hand-off state (`handoff.md:141-143`) also name only 22615f0, 0e311e5 and 081be51.
- **Why it matters:** the hand-off sends the implementer to this record ("Its task file lists what is done and what remains", `handoff.md:149`); step 12 as written invites a second release-build step, and the precondition tells the implementer to resume from changes no longer in the working tree. 124258d commits the TC-113 tilde tests together with the D-022 fix; step 2 requires that rows failing on the code as built be recorded, and nothing says where the D-022 outcome is. P-01 decides at G3 whether the task stays whole (Q-t134size-01, C001-RISK-031) on the time used; the stated basis leaves out the commit 6 h 40 min after the start.
- **Suggested fix:** in T-134, name 124258d in the "Status" bullet (D-022 on Linux and macOS, the Linux and macOS rows of C001-TS-07538 to C001-TS-07541 in C001-TC-113, the release-build step); mark step 12 done (124258d) and the Linux and macOS part of step 9, step 2 and the `start.rs` and `redirect.rs` Targets rows "done in 124258d"; state where the task report records the D-022 test-first outcome; replace the "uncommitted changes" sentences (`T-134…:77`, `handoff.md:151-152`) with "the task resumes from 124258d"; restate the time used in `T-134…:44` and in the status of C001-RISK-031 (in progress since 2026-12-04 17:37; last commit 2026-12-05 00:17), and add 124258d to the hand-off state (`handoff.md:141-143`).
- **Status:** fixed 2026-12-05 by the planner (T-134 Status bullet, time used, "resumes from 124258d", done marks on Targets rows and steps 2, 9 and 12, D-022 test-first record; `handoff.md:141-153`; C001-RISK-031 status); not re-verified

### CR-45 — Two rules for the `shell_confirm_` test of the D-039 form: C001-T-134 keeps recording, C001-TC-111 asserts once the defect is decided
- **Severity:** minor
- **Refs:** C001-T-134, C001-TC-111, C001-REQ-0727, C001-REQ-0733, C001-TS-07524
- **Evidence:**
  - "**D-039 (no code change):** … `unset 'a[$(id)]'` stays an evaluating subcommand; the `shell_confirm_` test of that form keeps recording its outcome instead of asserting it (step 1 (a) outcome rule), and the report notes that D-039 needed no code." — `T-134…:98`. Hand-off rule 2 agrees: "and that shell's test records instead of asserting" (`handoff.md:157-159`).
  - "the test records that outcome and prints a notice instead of failing, and the task report raises it to the conductor, until the D-023 defect record decides that form for that shell; from then on the test asserts the decided outcome." — C001-TC-111, `60-test-plan.md:204`; §11 item 72 the same (`:1527-1528`).
  - The decision exists: "bash evaluates the subscript of `unset 'a[$(id)]'` only when `a` already is an indexed or associative array (defect D-039, bash 5.2.26), and the same command can create that array first (`a=(x); unset 'a[$(id)]'`), so the subcommand counts as evaluating whatever the shell's variables" — `10-spec/50-interfaces/permission-rules.md:252-256`.
  - C001-TC-111's list of forms names no `unset` form (`60-test-plan.md:204`). The group as built runs two: `("unset", format!("unset '{SUB}'"), &["bash", "zsh"])` and `"unset (array)", format!("a=(1); unset '{SUB}'")` (`crates/oxigent-core/tests/bash_readonly_eval.rs:61-64` at HEAD, data). Its `fn confirm` (`:91`) prints one line per form, including "NOTICE: listed for this shell but did not run its substitution" (`:107`); the first `assert` in the file is at `:223`, in the scenario tests.
- **Why it matters:** two contradicting rules for the same test; under C001-T-134's rule no test of the group can fail, and the group that C001-TC-111 names "the evidence for the rows of C001-TS-07524" gives no regression signal for the case §4.2 item 3 rests on (an array created in the same command).
- **Suggested fix:** one rule in T-134 step 7, hand-off rule 2 and the C001-TC-111 row; recommended, following C001-TC-111: name both `unset` forms in C001-TC-111; on Git Bash (the bash 5.2.26 that §4.2 item 3 names) assert that `a=(x); unset 'a[$(…)]'` creates the marker; keep recording the bare form with the shell's version on every leg.
- **Status:** fixed 2026-12-05 by the planner (T-134 step 7, `handoff.md:157-163`) and the test designer (C001-TC-111, §11 items 72 and 73): on `win-gb` the array form `a=(1); unset 'a[$(…)]'` is asserted to run its substitution; the bare form is recorded on every leg; not re-verified

### CR-46 — Check (f) of C001-TC-113 now asserts two facts that C001-IF-011 §8 item 3 leaves open: raw spaces only, and `/tmp` on the `usertemp` directory
- **Severity:** minor
- **Refs:** C001-TC-113, C001-T-134, C001-REQ-0774, C001-AC-0773.1, C001-IF-011
- **Evidence:**
  - Check (f): "and, as item 3 states after D-038, the spaces and `/tmp`: the line of `/` names the Git installation directory with its spaces written as they are (`C:/Program Files/Git` on the runner), and with `TMP` and `TEMP` of the session's environment set to a directory `<T>/<U> t` the `/tmp` line carries the option `usertemp` and names `<T>`, the Windows user's temporary directory, not `<T>/<U> t`." and "A difference from item 3 fails the test, and the task reports it to the conductor as a defect of C001-IF-011 before the mapping is written" — `60-test-plan.md:206`. §11 item 73: "Checks (f) and (g) of C001-TC-113 assert the format and the `/cygdrive` outcome that step 1 found (D-038)" (`:1541-1542`).
  - Item 3 allows both spellings of a space: "Git For Windows writes a space inside the Windows path or the mount point as it is (…; defect D-038), and another build may escape it." — `permission-rules.md:1233-1235`. It records `/tmp` as an observation only: "In the run of C001-T-134 step 1c (D-038), Git for Windows' `/tmp` mount (option `usertemp`) named the Windows user's temporary directory although the started shell's `TMP` and `TEMP` named another directory. The mapping does not depend on where `/tmp` is mounted: it takes every mount as the table gives it." — `:1249-1252`.
  - The observation came from a "local win-gb run of C001-T-134 step 1c" (`change.md:53`); the CI's Git for Windows is the image's ("# windows-latest ships Git for Windows, so its Bash is present (Q-winshell-01).", `.github/workflows/ci.yml:67`, data).
  - The task text turns the observation into a property: "`<T>` of C001-AC-0773.1 is the `usertemp` directory" (`T-134…:40`); "`/tmp` is the `usertemp` directory, never derived from TMP or TEMP" (`:108`). The spec says "`<T>` comes from `cygpath -m /tmp` whatever that mount is" (`acceptance.md:1703`).
- **Why it matters:** on a Git for Windows that escapes spaces, or mounts `/tmp` from the started shell's `TMP`, check (f) fails although item 3 holds and the parser maps correctly; the `test` job turns red on `win-gb` and blocks the C001-M-05 exit, and the stated route (a defect against C001-IF-011) would target a section that already allows that output. Check (g) is different: whether `/cygdrive/c/…` opens `C:\…` changes the file the engine checks (rows 6 and 7 of C001-TS-07537), so asserting it is right.
- **Suggested fix:** in (f), assert only what item 3 requires: the record kinds and their order; for each mount line with at least six fields, its last four fields; no line that more than one split fits; an entry for `/`; a space inside a field written raw or as `\040`. Print the `/` line, and the `/tmp` line with its options under `TMP` and `TEMP` set to `<T>/<U> t`, for the task report, without asserting them. Reword `T-134…:40` and `:108` to the spec's terms.
- **Status:** fixed 2026-12-05 by the test designer (C001-TC-113 check (f), §11 item 73) and the planner (T-134 :40, :68, :93, :108); not re-verified

### CR-47 — The D-040 record of the analysis time has no outcome rule, and C001-RISK-032 quotes an estimate as the time of 8 nested `case` commands
- **Severity:** minor
- **Refs:** C001-RISK-032, C001-T-134, C001-REQ-0729, C001-TS-07520, C001-NFR-009
- **Evidence:**
  - Step 3: "Rows 8, 18 and 19 of C001-TS-07520 pass on a 2 MiB stack in the debug and the release build; the report records the analysis time of 8 nested `case` commands in both builds (C001-RISK-032)." — `T-134…:94`; "Done when": "and the report records the analysis time of 8 nested `case` commands in both (D-040)" (`:127`).
  - C001-RISK-032 (`70-risks.md:50`): description "each `case` counts 8 levels, so at most 8 nested `case` commands reach the parser (about 0.05 s in a debug build)"; trigger "a report finds a text inside the nesting bound whose analysis takes more than 1 s in a release build"; mitigation "A further slow construct is raised as a defect against C001-IF-011 §4.1 (`sdd defect add`), not fixed silently".
  - The 0.05 s is the estimate in the option P-01 chose (`10-spec/questions-log.md:1108`). D-040 measured another form: "'( case x in a) …;; esac )' nested 12 levels takes 0.36 s, 16 levels 3.1 s, 20 levels 50 s" (`change.md:55`); the bound still admits 7 steps of that form ("9 levels per step, is unparseable from its 8th step on", `permission-rules.md:166-167`).
- **Why it matters:** the record that closes D-040 has no pass or fail rule; if 8 nested `case` commands, or 7 steps of the measured form (63 levels), take more than the trigger's 1 s, the task does not say whether D-040 closes or a defect is raised, and the mitigation covers only a "further" construct. The figure in the risk reads as a measurement, but no run has made it.
- **Suggested fix:** in step 3 and "Done when", record the analysis time of 8 nested `case` commands and of 7 steps of `( case x in a) …;; esac )`, in the debug and the release build; when either takes more than 1 s in the release build, raise a defect against C001-IF-011 §4.1 before D-040 closes; in C001-RISK-032, mark "about 0.05 s" as the estimate of Q-casenesting-01, to be replaced by the figure in the C001-T-134 report.
- **Status:** fixed 2026-12-05 by the planner (T-134 step 3 and "Done when"; C001-RISK-032) and the test designer (C001-TC-110 data, C001-M-05 exit row); not re-verified

### CR-48 — Records lag Round 39: the C001-M-05 exit of `10-strategy.md` §3, the index, the §4.5 heading, the rollout note and C001-RISK-031 still end at D-037, and no exit names the D-040 time record
- **Severity:** minor
- **Refs:** C001-M-05, C001-T-134, C001-RISK-031, C001-RB-001, C001-REQ-0773
- **Evidence:**
  - "the spec revision for D-012, D-013 and D-019 to D-037 is done with G2 and G3 approved again" and "and the conductor has closed D-012, D-013 and D-019 to D-037 (Q-redirfix-01)" — `10-strategy.md:101`. The hand-off gate goes to D-041 (`handoff.md:232`), and hand-off rule 7 points to §3 for D-041 (`handoff.md:185-186`).
  - The three exits (`10-strategy.md:101`, `handoff.md:232`, `60-test-plan.md:501`) name the D-023, D-031, session-query, `/cygdrive` and D-037 outcomes; none names "the analysis time of 8 nested `case` commands", which "Done when" requires (`T-134…:127`).
  - "C001-T-135 (read paths, Q-readonlypaths-01) follow it and fix D-019 and D-021 to D-037" — `00-index.md:28`. "### 4.5 Spec revision of 2026-12-04 (defects D-012, D-013 and D-019 to D-037)" — `10-strategy.md:241`.
  - The rollout note "### Fix of D-012, D-013 and D-019 to D-037 in `v0.1.0-alpha.5`" (`75-rollout.md:74-86`) names neither that a command with more than 8 nested `case` commands now asks (D-040) nor that on Windows a mount line that two splits fit leaves the session without mount table and `HOME` (D-038, item 6).
  - "C001-T-134 carries thirteen defects (D-037 added by the critic's re-review)" — `70-risks.md:49`; with D-038 to D-041 it carries seventeen.
  - The §12 row lists "C001-REQ-0728, C001-REQ-0729, C001-REQ-0774; C001-AC-0774.1" (`60-test-plan.md:1682`), omitting C001-REQ-0773 and C001-AC-0773.1, which the §4.5 row lists (`10-strategy.md:266`) and whose error cell row 7 of C001-TS-07545 fills (`acceptance.md:2968-2969`).
- **Why it matters:** the test plan holds that "`10-strategy.md` §3 and the hand-off gates name the same set" (`60-test-plan.md:329`); a gate check against §3, where rule 7 sends the reader, misses D-038 to D-041 and the D-040 record. The CHANGELOG of `v0.1.0-alpha.5` would leave out two behaviour changes users meet.
- **Suggested fix:** `10-strategy.md:101`: add the Round 39 revision, "D-019 to D-041", and the D-040 time record (also in `handoff.md:232` and `60-test-plan.md:501`); `00-index.md:28`: "D-019 and D-021 to D-041"; `10-strategy.md:241`: name the Round 39 revision in the heading; `75-rollout.md:74-86`: "D-019 to D-041" plus the two behaviour changes; `70-risks.md:49`: "seventeen defects (D-037 added by the critic's re-review, D-038 to D-041 by the task itself)", with "24 whole scenarios"; `60-test-plan.md:1682`: add C001-REQ-0773 and C001-AC-0773.1.
- **Status:** fixed 2026-12-05 by the planner (`10-strategy.md:101` and §4.5 heading, `handoff.md:236`, `00-index.md:28`, `75-rollout.md:74-91`, C001-RISK-031) and the test designer (`60-test-plan.md` C001-M-05 exit and §12 row); not re-verified. Left: T-085, T-101, T-133, T-135 and `10-strategy.md:342`, `:419` still say "D-019 to D-037" where they describe the first revision (T-101:44 lists the defects to close before the archive)

### Brief-specific checks

1. **Agreement with the approved spec (pass, except CR-45 and CR-46).** §4.1: step 3 (`T-134…:94`), the `nesting.rs` row (`:52`) and C001-TC-110 (`60-test-plan.md:203`) count each `case` as 8 levels; 8 nested parse, 9 do not, and the D-040 form is unparseable from its 8th step on (`permission-rules.md:127-138`, `:164-167`); rows 18–19 of C001-TS-07520 are generated without a subshell at 64 and 72 levels; the "lowered bound" alternative of C001-TC-110 does not apply. §4.2 item 3: no code change, rule stays. §8 items 3, 4, 6: step 10 (`T-134…:101-108`) and the `shell.rs` row (`:61`) follow item 3's three steps, item 6's "not available" cases and "takes every mount as the table gives it"; `from_git_bash` keeps the drive form only; the parser checks (`T-134…:63`) cover each line of C001-TS-07545, a line with fewer than six fields, a line with no split, an escaped space, `\011`, `\012`, `\134`, and outputs without `/` or without `HOME`. C001-TS-07518 rows 2–3 with `$(make)` are the data of C001-TC-109 and step 2. C001-TS-07537 rows 6–7: C001-TC-113 checks that `C:\oxi-deny` and `<G>/cygdrive` are absent, and the callback denies. C001-TS-07545: the answering mode of `gitbash-recorder` (`T-134…:69`; `60-test-plan.md:206`) does what the Given asks (`acceptance.md:1923`).
2. **Agreement between the files (pass, except CR-48).** 24 whole and 6 partial scenarios make 30 in `verified_by` (`T-134…:12`; `60-test-plan.md:1535`); 1012 of 1012 mapped, 995 in the default CI (`60-test-plan.md:10`, `:34`); 93 integration test cases unchanged. Order of remaining work (step 10 with step 9 on Windows, step 3, the D-041 rows, then steps 12 and 13) agrees between `T-134…:82` and `handoff.md:143-149`; the D-038, D-021 and D-040 tests of step 2 come before their fixes (`T-134…:90-93`). "Done when" lists D-021, D-022 and D-038 to D-041 as open (`T-134…:137`), matching `change.md`. Split line: `T-134…:44`, C001-RISK-031 and `10-strategy.md:451-453` name the same Windows block.
3. **Code state (CR-44).** The "done" marks match 22615f0, 0e311e5 and 081be51; 124258d is not named.
4. **Size and overrun rule.** C001-T-134 holds 17 defects, 6 open; 24 whole scenarios (top of the band), 30 in `verified_by`. The planner keeps the task whole under C001-RISK-031, whose trigger has fired; no estimate changes (`10-strategy.md:447`). The basis of the judgement is CR-44.
5. **Risks (pass, except CR-47).** C001-RISK-032 covers the parse-time hotspot; C001-RISK-029 extends to D-038 to D-041; the status of C001-RISK-031 records the fired trigger.
6. **Not raised.** C001-RISK-032's table position (order only); the §4.5 Round 39 row not citing C001-REQ-0727 for D-039 (wording only); hand-off rule 2 placing the D-037 check under step 1 (predates this revision); a hypothetical split along the Windows block would list the TS-07538 to 07541 scenarios in both tasks.

### Rubric

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 459 / 459; C001-T-134 implements C001-REQ-0727 to 0729, 0773 and 0774, `satisfies_ac` holds C001-AC-0728.1, 0729.1, 0773.1 and 0774.1 |
| plan | P2 Each task has targets, verification and done-checks | CR-44, CR-45, CR-47; otherwise each open defect has a target, a step and a check |
| plan | P3 Dependency graph acyclic, milestones coherent | pass: no edge changed; TR-11 acyclic; order agrees across files |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 1012 / 1012; check (f) assertions are CR-46; exit records CR-48 |
| plan | P5 Risks cover the hotspots touched | CR-47; otherwise pass |
| plan | P6 Rollout and rollback stated | CR-48; C001-RB-001 still withdraws `v0.1.0-alpha.5` as a whole |
| plan | P7 ADRs for every remaining technical decision | pass: the `case` weight and the mount-line parsing are spec decisions; no new crate; no `/cygdrive` branch |
| brief | 1 Agreement with the approved spec | CR-45, CR-46; otherwise pass |
| brief | 2 Agreement between the files | CR-48; otherwise pass |
| brief | 3 Code state named in C001-T-134 | CR-44 |
| brief | 4 Size and overrun rule | pass on the counts; basis of the judgement is CR-44 |
| brief | 5 CR-36 to CR-43 | all verified (status lines) |

### G3 readiness

- **Blockers:** none. **Major:** none.
- **Fix before C001-T-134 resumes:** CR-44 (resume record), CR-45 and CR-46 (what the remaining tests assert), CR-47 (the rule that closes D-040). **Before the C001-M-05 gate:** CR-48. All five are plan-text edits; none changes an estimate or an edge.
- **At the approval, P-01 sees:** C001-T-134 holds 17 defects (D-021, D-022, D-038 to D-041 open), 24 whole scenarios and 30 in `verified_by`; C001-RISK-031's trigger has fired, the task stays whole with the Windows session-query block as split line; the task has been in progress since 2026-12-04 17:37 with its last commit at 2026-12-05 00:17 (CR-44), and the Windows block has not started; no estimate changes (190 person-days, about 188 working days), and each day waiting for G3 adds to the calendar (C001-RISK-029); `v0.1.0-alpha.5` brings two behaviour changes the rollout note must name (CR-48); the D-038 facts come from a local run, the CI runner's Git for Windows is the image's (CR-46).

## Revision re-review — plan update for D-012, D-013, D-019 to D-037 (2026-12-04)

### Scope and checks

**Scope.** This is a focused re-review of what changed in `20-plan/` since the G3 approval of
2026-12-04 (commit 7e8e770). It is checked against the 10-spec approved again at G2 in 92bf755
(10-spec questions-log Rounds 29 to 38; C001-IF-011 §11). The changes:
- C001-T-133, narrowed;
- C001-T-134 and C001-T-135, new;
- C001-T-085 and C001-T-101;
- `00-index.md`, `10-strategy.md` (§2, §3, §4.4, §4.5, §6), `40-work-breakdown.md`, `60-test-plan.md`
  (§1, §4.3, §4.5, §5, §7, §8, §11 item 72, §12), `70-risks.md` (C001-RISK-002, 005, 006, 029 and
  the new 031), `75-rollout.md` and `handoff.md`.

The review also covers the IDs linked to them; the set is in the frontmatter. The set of the D-016
to D-018 re-review is the frontmatter at commit 7e8e770. Nothing outside the set is judged again;
CR-22 to CR-35 keep their recorded status. P-01's answers in Rounds 33 to 38 are taken as final.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 459 REQ, 16 NFR, 135 tasks, 1011 of
  1011 TS mapped); 4 open items.
- `git diff --stat 7e8e770 -- 20-plan`: 16 files, 629 insertions, 174 deletions. Of these,
  C001-T-075, C001-T-076 and C001-T-124 change only status and report, and `80-traceability.md`
  is generated.
- `git diff --stat 7e8e770 92bf755 -- 10-spec`: no `*.schema.json` changed, as the hand-off rule
  "Schema copies" states.
- Read in full: C001-T-133, C001-T-134, C001-T-135; the diffs of C001-T-085, C001-T-101 and of the
  plan files listed above.
- Spec text (data):
  - `permission-rules.md` §4.1 (`:101-152`), §5 "Words the shell evaluates" (`:891-970`),
    "Directory changes" (`:1060-1120`), §8 (`:1180-1352`), §11 (`:1775-1864`);
  - CAP-07 `requirements.md:205-479`;
  - CAP-07 `acceptance.md:199-243`, `:555-660`, `:930-1030`, `:1221-1530`, `:1681-1896`,
    `:2143-2311`;
  - questions-log Rounds 33 to 38 (`:909-1088`); `architecture.md:640-770`; the defects in
    `change.md`.
- Code (data), read as evidence only:
  - `crates/oxigent-core/src/tools/dispatch.rs:25-60`, `:240-245`;
  - `crates/oxigent-core/src/permission/gate.rs:16-25`;
  - `crates/oxigent-core/src/permission/engine.rs:65-82`;
  - `crates/oxigent/src/start.rs:1171-1183`;
  - `crates/oxigent-core/src/process/shell.rs:159-172`. A configured Git Bash path needs only an
    existing file, so the `gitbash-recorder` helper is accepted.
- **Not verifiable here:**
  - how the runner's Git for Windows handles `/cygdrive` and the mount-table escapes;
  - which `bash` the macOS runners put first on `PATH`.

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 1 | 7 |

| Finding | Severity | Owner |
|---|---|---|
| CR-36 | major | planner; test designer |
| CR-37 | minor | planner; test designer |
| CR-38 | minor | test designer; planner |
| CR-39 | minor | planner |
| CR-40 | minor | planner; test designer |
| CR-41 | minor | planner |
| CR-42 | minor | planner |
| CR-43 | minor | planner; test designer |

### CR-36 — C001-T-134 does not plan the check that C001-IF-011 §8 assigns to it: the format of the session query's output and whether Git Bash opens `/cygdrive/<letter>/…` as a drive
- **Severity:** major
- **Refs:** C001-T-134, C001-REQ-0774, C001-IF-011, C001-TC-113, C001-M-05
- **Evidence:**
  - The spec: "C001-T-134, the task split from C001-T-133 (Q-t133split-01), verifies this format on the Windows runner with the pinned Git for Windows, as C001-T-052 verified `pwd -W` (C001-IF-012 §9). It also checks whether Git Bash opens `/cygdrive/c/x` as `C:\x` although the mount table lists no `/cygdrive` entry; if it does, `/cygdrive/<letter>` is a drive form like `/<letter>`." — `10-spec/50-interfaces/permission-rules.md:1219-1223`.
  - C001-T-134 names the output only as a target: "printing the `HOME` record (NUL-terminated) then `/proc/mounts`" — `20-plan/50-tasks/T-134-bash-path-resolution-and-matching.md:56`.
  - Its step 10 builds the query and nothing more: "build the session query in C001-COMP-016 (lazy, once per session, failure kept) and the mapping by the longest mount point in `operand_path` for Bash operands and targets only" (`:84`).
  - The `path.rs` row keeps the drive form as built: "Only the drive form stays here; paths without a drive go through the session table (D-021)" (`:55`).
  - No step, test case or done-check (`:101-111`) names the format check or `/cygdrive`. The word "cygdrive" occurs nowhere in `20-plan/`.
  - The precedent that the spec cites was planned: "Verify `pwd -W` on the Windows runner with the pinned Git for Windows; if it is not available there, use the `cygpath -m` form that C001-IF-012 §9 names." — `T-052-bash-shell-state.md:61`.
  - The C001-M-05 exit asks C001-T-134 only for "the outcomes of the D-023 and D-031 confirmation runs and of the D-037 test-first check" — `10-strategy.md:101`.
- **Why it matters:**
  - "The root entry `/` matches every path, so every such path maps" (`permission-rules.md:1199`). Suppose Git Bash opens `/cygdrive/c/x` as `C:\x` and the engine does not know it. The engine then checks `<G>/cygdrive/c/x` while the shell writes `C:\x`, so a deny rule or a protected path under `C:/` is missed. This is the class of gap that D-021 closes.
  - No scenario row uses `/cygdrive` (C001-TS-07537, C001-TS-07543), so only this check would find it.
  - Row 2 of C001-TS-07537 runs the root entry, and with Git in `C:\Program Files\Git` also the `\040` escape. No planned check covers the other fields or the `H`/`U` record against the pinned Git for Windows.
  - The outcome can add a code change (a second drive form in `from_git_bash`) to the task that P-01 kept as one at the top of the L cap (C001-RISK-031).
- **Suggested fix:**
  - Add a third run to C001-T-134 step 1, before any fix, on `win-gb`:
    - run the session query's fixed script with the runner's Git for Windows and compare its output with C001-IF-011 §8 item 3 (record kinds, field order, escapes);
    - have Git Bash test or write a `/cygdrive/c/…` path under a test directory, and record whether it reaches the `C:` path.
  - Outcome rules:
    - if Git Bash opens it, map `/cygdrive/<letter>` as a drive form in `permission/path.rs` › `from_git_bash` (extend the row at `:55`) and add a module-level check;
    - if the format differs from §8, raise a defect against C001-IF-011 §8 instead of adapting the parser in code.
  - Add a `gitbash_` module-level test to C001-TC-113 (`60-test-plan.md:206`) and a done-check that the report records both outcomes.
  - Add that record to hand-off rule 2 (`handoff.md:137-140`) and to the C001-M-05 exits (`10-strategy.md:101`, `60-test-plan.md:501`, `handoff.md:199`).
- **Status:** fixed 2026-12-04 by the planner (C001-T-134 step 1 (c), Targets, Done when, hand-off rule 2, C001-M-05 exits) and the test designer (C001-TC-113 checks (f) and (g)); verified 2026-12-05: step 1 (c) and its outcome rules (`T-134…:87-89`), the `path.rs` row (`:60`), "Done when" (`:125`), checks (f) and (g) (`60-test-plan.md:206`), hand-off rule 2 (`handoff.md:162-166`) and the C001-M-05 exits (`10-strategy.md:101`, `60-test-plan.md:501`, `handoff.md:232`) are in place, and the run in 22615f0 applied the outcome rule (D-038 raised, parser not adapted to the observed output); the new assertions of check (f) are CR-46

### CR-37 — The D-023 confirmation run has no outcome rule for a form that does not run its substitution, and the bash of the macOS legs is not named
- **Severity:** minor
- **Refs:** C001-T-134, C001-TC-111, C001-REQ-0733, C001-TS-07524
- **Evidence:**
  - "(a) D-023: write the `shell_confirm_` tests of C001-TC-111, which run the forms of items 2 and 3 of C001-IF-011 §5 in the real shell with a subscript holding a command substitution that creates a marker file; run them on bash (`unix`), Git Bash (`win-gb`) and zsh where present." and "Record per form and per kind what happened in the task report note; both groups stay in the suite." — `T-134-bash-path-resolution-and-matching.md:75`.
  - The test case asserts the marker: "check the marker for each form that §5 lists for that shell; they stay in the suite as the evidence for the rows of C001-TS-07524". Its environment is "`shell_confirm_`: bash on `unix`" — `60-test-plan.md:204`.
  - C001-T-135 has the rule this run lacks: "if it does not appear, record what ran instead and raise a defect against the scenario before step 6, rather than changing its data." — `T-135-bash-read-paths-and-repository-check.md:67`.
  - D-023 is "not yet confirmed by a test" — `change.md:38`.
- **Why it matters:**
  - If a listed form does not run in one shell, an assertion that stays in the suite fails, and the task has no rule for that case: drop the assertion, change the data, or raise a defect.
  - The case is plausible. `unix` includes the macOS legs, whose own `/bin/bash` is version 3.2, and bash added `test -v` only in 4.2. There `[ -v 'a[$(cmd)]' ]` cannot run `cmd`, unless the image puts a newer bash first on `PATH`.
  - The read-only exclusion holds whatever the outcome ("One rule for bash and zsh", `architecture.md:643`). Only the evidence and the test are at stake.
- **Suggested fix:**
  - In step 1(a) and the C001-TC-111 row, name the bash of each leg: the `bash` first on `PATH`, with its `--version` in the report.
  - Add an outcome rule: when a form that §5 lists does not run its substitution in a shell, record the shell, its version and the form. Raise a defect against C001-IF-011 §5 before step 7. For that shell the test records the result instead of asserting until the defect is decided. The exclusion stays.
- **Status:** fixed 2026-12-04 by the planner (C001-T-134 step 1 (a)) and the test designer (C001-TC-111); verified 2026-12-05: step 1 (a) names the shell of each leg with its `--version` line and has the outcome rule (`T-134…:85`), as C001-TC-111 does (`60-test-plan.md:204`); the rule was applied (D-039 raised); the behaviour of the test of the decided form is CR-45

### CR-38 — The D-031 confirmation run cannot give a result per nesting kind: the first stack overflow aborts the whole test process
- **Severity:** minor
- **Refs:** C001-T-134, C001-TC-110, C001-REQ-0729, C001-TS-07520
- **Evidence:**
  - "`crates/oxigent-core/tests/bash_nesting.rs` (own test binary, because a stack overflow aborts the whole binary)" and "before the fix, a test runs the analysis of a 10 000-level command of each kind of §4.1 …, on a thread with a 2 MiB stack, in a debug and a release build, and the task report records per kind whether it overflowed" — `60-test-plan.md:203`.
  - "(b) D-031: write the C001-TC-110 test that analyses a 10 000-level command of each nesting kind of §4.1, … run it in a debug and a release build. Record per form and per kind what happened in the task report note" — `T-134-bash-path-resolution-and-matching.md:75`.
- **Why it matters:**
  - libtest runs the tests of one binary as threads of one process, and an overflow on any thread ends that process.
  - A single test over all kinds stops at the first kind that overflows. The later kinds give no result, and neither do the tests running beside it in the same binary.
  - The report then cannot hold the per-kind outcomes that decide step 3: lower the bound, or give the analysis a larger stack.
- **Suggested fix:**
  - Write one test per kind and form, named after it.
  - Run each test in its own process before the fix: either one `cargo test [--release] -p oxigent-core --test bash_nesting -- <name> --exact` per test, or a parent test that starts the binary once per kind and reads the exit status.
  - The report lists kind × build × outcome. After the fix, the tests run together as planned.
- **Status:** fixed 2026-12-04 by the planner (C001-T-134 step 1 (b)) and the test designer (C001-TC-110); verified 2026-12-05: one test per nesting kind and form, each in its own process, in debug and release builds (`T-134…:86`, `60-test-plan.md:203`), built in 22615f0 ("every case in its own process on a 2 MiB stack")

### CR-39 — The overrun rule of C001-RISK-031 does not say what happens to the failing tests written first, nor how a split reaches the plan and the defect closures
- **Severity:** minor
- **Refs:** C001-RISK-031, C001-T-134, C001-T-135, C001-RISK-029, C001-M-05
- **Evidence:**
  - "Overrun rule: a task that has used its 2 days with test cases still failing stops at a commit boundary with the passing test cases kept, and the implementer reports it `blocked` with the remaining test cases named; the planner then splits those test cases into a follow-up task in C001-M-05, still before C001-M-06." — `70-risks.md:49`, rated "| high | medium |". Hand-off rule 6 refers to it (`handoff.md:149-151`).
  - All tests come first: "Write the scenarios and rows of C001-TC-109 to C001-TC-113 … Run them and record the rows that fail on the code as built." — `T-134-bash-path-resolution-and-matching.md:76`.
  - One test case holds rows of several defects. C001-TC-109 holds "the rows that D-019, D-024, D-027, D-030 and D-036 name" and a D-037 row ("also for row 5 of C001-TS-07508, `echo hi >&$(rm -rf build)`, D-037") — `60-test-plan.md:202`. D-037 is also in C001-TC-112 (`:205`).
  - "The conductor closes each defect when its task is done" — `70-risks.md:48`. C001-T-134 names its defects for closure at `done` (`:110`).
- **Why it matters:**
  - The rule is likely to apply, since the overrun is rated high.
  - At the stop, the tests of the test cases still to do exist and fail. Committed as they are, they turn the `test` job red for every later commit on the milestone branch. Left out, the test-first record is lost.
  - A split adds a task file and changes `verified_by`, the test-case owners and the C001-M-05 exits. That makes the approved 20-plan stale, and the rule says nothing about the G3 wait.
  - Because test cases span defects, neither the blocked task nor the follow-up says which defects the conductor may close.
- **Suggested fix:** Add three points to C001-RISK-031 and hand-off rule 6:
  1. The failing tests of the split-off test cases stay in the commit as `#[ignore = "<follow-up task ID>"]`, which the follow-up removes first.
  2. The split is a plan revision, approved at G3 before the follow-up starts; the wait adds to the calendar, as in C001-RISK-029.
  3. The original task, with its reduced `verified_by`, is reported `done`. Each defect closes with the task that holds its last failing row, which the follow-up's "Done when" names.
- **Status:** fixed 2026-12-04 by the planner (C001-RISK-031, hand-off rule 6); verified 2026-12-05: C001-RISK-031 (`70-risks.md:49`) and hand-off rule 6 (`handoff.md:177-184`) hold the `#[ignore = "<follow-up task ID>"]` marks, the G3 approval of a split, the `done` report with a reduced `verified_by` and the closure of each defect with the task that holds its last failing row

### CR-40 — `implements` and `satisfies_ac` of the three tasks are out of step with the revised requirements
- **Severity:** minor
- **Refs:** C001-T-133, C001-T-134, C001-T-135, C001-REQ-0726, C001-REQ-0736, C001-REQ-0749, C001-REQ-0738, C001-AC-0706.1
- **Evidence:**
  - **C001-T-135 lacks two requirements.**
    - It lists "implements: [C001-REQ-0730, C001-REQ-0734, C001-REQ-0735, C001-REQ-0738, C001-REQ-0740, C001-REQ-0742]" (`T-135-bash-read-paths-and-repository-check.md:10`).
    - The spec gives it parts of C001-REQ-0736: "`cd src && echo hi > out.txt` is checked as Edit calls on `out.txt` below each directory the shell can be in. Code change in C001-T-135." (`CAP-07-permissions/requirements.md:337`).
    - It also gives it parts of C001-REQ-0749: "a `git` subcommand that the repository check keeps out of the read-only command set gets its `Bash` rule, such as `Bash(git -C x status)` (C001-REQ-0734; defect D-035; Q-gitconfig-01, Round 35; C001-T-135)" and "a relative redirection or `tee` target checked against several directories the shell can be in gets one rule per directory (C001-REQ-0736; defect D-026; C001-T-135)" (`:470-471`).
    - Its scenarios check both: row 3 of C001-TS-07530 expects "Bash(make)", "Edit(/out.txt)", "Edit(/src/out.txt)" (`CAP-07-permissions/acceptance.md:1330`), and C001-TS-07533 "Then the suggestion "Bash(git -C x status)" approves the same call" (`:1433`).
  - **C001-REQ-0726 changed, but no open task lists it.**
    - Its statement changed in this revision: "other than the specifier of an allow rule against a subcommand that only an exact rule approves" (`requirements.md:238`).
    - Its exceptions name "C001-T-133" (`:240`) and "C001-T-134" (`:241`).
    - Only the done tasks list it (`T-039-bash-analysis-adapter.md:10`, `T-120-permission-scenarios-bash-and-directories.md:10`). C001-T-133 and C001-T-134 do not (`T-133…:10`, `T-134…:10`).
  - **C001-T-134 keeps "C001-REQ-0738".**
    - It is in `implements` (`T-134…:10`) but C001-AC-0738.1 is not in `satisfies_ac` (`:11`).
    - The split moved the Bash part of C001-REQ-0738 to C001-REQ-0773 and C001-REQ-0774, and C001-REQ-0738 now ends "Code change in C001-T-135." (`requirements.md:356`).
    - The §4.5 row repeats the old list: "C001-REQ-0736, C001-REQ-0738, C001-REQ-0773; C001-TC-109 to C001-TC-113" (`10-strategy.md:255`), and so does §11 item 72 (`60-test-plan.md:1485`).
  - **C001-T-134 verifies an AC it does not list.** It verifies C001-TS-0711 and C001-TS-0712 (`T-134…:12`), which are scenarios of "C001-AC-0706.1" (`acceptance.md:201-219`). Its `satisfies_ac` (`:11`) does not hold C001-AC-0706.1.
- **Why it matters:**
  - TR-06 and TR-07 only count links, so they pass.
  - `sdd trace` and the archive of C001-T-101 then:
    - attribute the revised C001-REQ-0726 to tasks whose tests predate its exact-rule exception;
    - attribute C001-REQ-0738 to a task that changes none of its text;
    - hide that C001-T-135 makes part of C001-REQ-0736 and C001-REQ-0749 true.
  - A reviewer of C001-T-135 finds no pointer to the per-directory suggestion that the task must keep.
- **Suggested fix:**
  - C001-T-135: add C001-REQ-0736 and C001-REQ-0749 to `implements`. Its scenarios stay under C001-AC-0734.1 and C001-AC-0735.1.
  - C001-T-133 and C001-T-134: add C001-REQ-0726 to `implements`. C001-AC-0726.1 points to C001-TS-07509 and C001-TS-07515 for the exceptions.
  - C001-T-134: drop C001-REQ-0738, also at `10-strategy.md:255` and `60-test-plan.md:1485`, or state which part of it the task implements.
  - C001-T-134: add C001-AC-0706.1 to `satisfies_ac`.
- **Status:** fixed 2026-12-04 by the planner (task frontmatter, `10-strategy.md` §4.5) and the test designer (`60-test-plan.md` §11 item 72); verified 2026-12-05: C001-T-133 implements C001-REQ-0726 (`T-133…:10`); C001-T-134 implements C001-REQ-0726, not C001-REQ-0738, and lists C001-AC-0706.1 in `satisfies_ac` (`T-134…:10-11`); C001-T-135 implements C001-REQ-0736 and C001-REQ-0749 (`T-135…:10`); `10-strategy.md:257` and `60-test-plan.md:1484-1487` agree

### CR-41 — C001-T-135 plans both ends of the start-directory input but not the path between them, and its regression checks leave out C001-TC-113
- **Severity:** minor
- **Refs:** C001-T-135, C001-COMP-012, C001-COMP-005, C001-REQ-0734, C001-TC-113
- **Evidence:**
  - The two ends:
    - "`crates/oxigent-core/src/permission/gate.rs` › `GateRequest` | Carries the Bash tool's start directory with each Bash permission check (D-026)";
    - "`crates/oxigent-tools/src/bash/shell_state.rs` › `ShellState` (C001-COMP-012) | Passes the session's current directory to the gate request (D-026)".
    — `T-135-bash-read-paths-and-repository-check.md:43-44`.
  - The dispatcher builds the request ("let check = self.gate.check(GateRequest {", with `tool_name`, `input`, `tool_use_id` and `session_id` only; `crates/oxigent-core/src/tools/dispatch.rs:240-245`, data).
  - It reaches tools through "The runtime's view of a tool handler; the facade adapts the public `Tool` trait to it." (`:48`, data). `ShellState` lives in the `oxigent-tools` crate (`crates/oxigent-tools/src/bash/shell_state.rs:44`, data).
  - Regression list: "`cargo test -p oxigent-core --test bash_rules --test bash_readonly --test bash_matching --test bash_nesting --test bash_readonly_eval --test bash_redirect_targets --test callback` (regression)" (`T-135…:90`). Done-check: "The scenarios of C001-T-120, C001-T-133 and C001-T-134 still pass" (`:98`).
  - C001-TC-113 is `crates/oxigent-it/tests/bash_shell_paths.rs` (`60-test-plan.md:206`). C001-T-135 changes `Inner::operand_path` (`T-135…:49`) right after the D-021 and D-022 changes of C001-T-134.
- **Why it matters:**
  - The handover crosses from the Bash tool's crate to the dispatcher and the gate. Without a plan the implementer chooses in code: a method on the internal `ToolHandler`, a shared handle in the engine, or a change to the public `Tool` trait of C001-IF-001, which no revision approved. The L estimate does not count this work.
  - C001-TC-113 is the only suite of `~` and drive-less Git Bash paths, which the relative-path change can break. The task's own checks do not run it.
- **Suggested fix:**
  - Add a Targets row for `crates/oxigent-core/src/tools/dispatch.rs` › `ToolHandler` and the gate call: a method with a default that returns no directory, answered by the Bash tool's handler from `ShellState`.
  - State that the public `Tool` trait does not change.
  - Add `cargo test -p oxigent-it --test bash_shell_paths` to Verification (on Windows in `win-gb`, with the `gitbash_` tests).
- **Status:** fixed 2026-12-04 by the planner (C001-T-135 Targets, step 2, Verification); verified 2026-12-05: the `ToolHandler` row with the public `Tool` trait unchanged (`T-135…:44`), step 2 (`:70`) and the `bash_shell_paths` regression line on `win-gb` (`:93`)

### CR-42 — C001-T-135 names C001-T-052 and C001-T-122 as done "through" C001-T-134, but no edge leads there; C001-T-134 also uses C001-T-048's option outside its dependency closure
- **Severity:** minor
- **Refs:** C001-T-135, C001-T-134, C001-T-052, C001-T-122, C001-T-048
- **Evidence:**
  - "C001-T-134 done; through it C001-T-133 and the Bash tool's shell state of C001-T-052 and C001-T-122 are done." — `T-135-bash-read-paths-and-repository-check.md:61`.
  - The chain has no such task: "depends_on: [C001-T-134]" (`:9`); "depends_on: [C001-T-133]" (`T-134…:9`); "depends_on: [C001-T-130]" (`T-133…:9`); "depends_on: [C001-T-046]" (`T-130-suggestion-both-path-forms.md:9`). C001-T-052 has `milestone: "C001-M-04"` (`T-052-bash-shell-state.md:7`).
  - C001-TC-113 uses "the helper binary `gitbash-recorder` of `crates/oxigent-it/src/bin/`, named by the Git Bash path option" (`60-test-plan.md:206`). C001-T-048 adds that option: "`crates/oxigent/src/options.rs` › Git Bash path option" (`T-048-shell-location.md:37`).
  - The plan's rule: "the scenario as written runs in the first task" "whose `depends_on` closure has every part its steps need" — `10-strategy.md:53-54`.
- **Why it matters:** The precondition is false as written. The graph that P3 and the critical-path notes rest on does not show what the two tasks build on. No date moves: the C001-M-04 exit precedes C001-M-05, and these tasks are done.
- **Suggested fix:** Choose one of two:
  - add the edges C001-T-052 → C001-T-135, C001-T-122 → C001-T-135 and C001-T-048 → C001-T-134 (in the diagram, the task table and the C001-T-134/C001-T-135 paragraph of the critical path); or
  - write the precondition as "C001-M-04 exit met: C001-T-048, C001-T-052 and C001-T-122 are done", with the same reason for the real Write and Bash tools of C001-TC-115 and C001-TC-116.
- **Status:** fixed 2026-12-04 by the planner (preconditions of C001-T-134 and C001-T-135: "C001-M-04 exit met"); verified 2026-12-05: both tasks state "C001-M-04 exit met: C001-T-048, C001-T-052 and C001-T-122 are done" (`T-134…:74`, `T-135…:63`), and C001-T-135 no longer names them as done through C001-T-134 (`T-135…:62`)

### CR-43 — Records lag the re-review: the index omits D-037, the hand-off gate omits the C001-TC-037 extension, the test-plan exit omits two test-first records, and a §4.4 row is still in the future tense
- **Severity:** minor
- **Refs:** C001-M-05, C001-T-133, C001-T-134, C001-T-135, C001-TC-037
- **Evidence:**
  - The index: "C001-T-135 (read paths, Q-readonlypaths-01) follow it and fix D-019 and D-021 to D-036" — `20-plan/00-index.md:28`. D-037 belongs to C001-T-134 (`handoff.md:134`).
  - The hand-off gate lists "the C001-T-133 extension of C001-TC-043 (without the rows that C001-TC-112 runs), C001-TC-109 to C001-TC-113 of C001-T-134" with no C001-TC-037 (`handoff.md:199`). The other two exits include it:
    - strategy: "C001-TS-0743 passes in C001-TC-037 with its rows 6 and 7 (C001-T-133, critic CR-93)" (`10-strategy.md:101`);
    - test plan: "the C001-T-133 extensions of C001-TC-043 … and of C001-TC-037" (`60-test-plan.md:501`).
  - The test-plan exit records only "the test-first confirmation runs of D-023 and D-031 (C001-TC-111, C001-TC-110; §12)" (`60-test-plan.md:501`). Strategy and hand-off also require "the D-037 test-first check, and the report of C001-T-135 the test-first run of C001-TS-07533" (`10-strategy.md:101`; `handoff.md:199`).
  - Strategy §4.4: "C001-REQ-0749, C001-IF-011 §9 and C001-IF-001 §8, as that revision will state; new scenarios under C001-AC-0749.1" — `10-strategy.md:212`. That revision is approved (G2, 92bf755).
- **Why it matters:** The test plan says "`10-strategy.md` §3 and the hand-off gates name the same set (§11 item 42)" (`60-test-plan.md:329`). Someone who checks the gate against one exit checks less than the others require. The index sends readers to the wrong set of defects.
- **Suggested fix:**
  - `00-index.md:28`: "D-019 and D-021 to D-037".
  - `handoff.md:199`: add "and of C001-TC-037 (rows 6 and 7 of C001-TS-0743)".
  - `60-test-plan.md:501`: add "and the D-037 test-first check (C001-TC-112); the report of C001-T-135 records the test-first run of C001-TS-07533 (C001-TC-115)".
  - `10-strategy.md:212`: "as revised (§4.5); C001-TS-07509 to C001-TS-07514 under C001-AC-0732.1 and C001-AC-0749.1".
- **Status:** fixed 2026-12-04 by the planner (`00-index.md`, `handoff.md` gate, `10-strategy.md` §4.4) and the test designer (`60-test-plan.md` §8 exit); verified 2026-12-05 for the items it named: D-037 in `00-index.md:28`, the C001-TC-037 extension in the hand-off gate (`handoff.md:232`), the D-037 and C001-TS-07533 test-first records in the test-plan exit (`60-test-plan.md:501`), and the past tense in §4.4 (`10-strategy.md:212`); the same index line and the §3 exit now lag D-038 to D-041 (CR-48)

### Brief-specific checks

1. **Each defect has its task and its scenarios (pass).** Every assignment matches the table of C001-IF-011 §11 (`permission-rules.md:1797-1820`), hand-off rule 1 (`handoff.md:132-134`) and the "Done when" of each task (`T-133…:87`, `T-134…:110`, `T-135…:100`).

   | Defects | Task | Scenarios and rows | Test cases |
   |---|---|---|---|
   | D-012, D-013, D-020, parenthesis drop | C001-T-133 | C001-TS-07509 to C001-TS-07514 (rows 1, 6 and 7 of each block of C001-TS-07511 and rows 4 and 5 of C001-TS-07512 excepted); rows 6 and 7 of C001-TS-0743 | C001-TC-043 and C001-TC-037 extensions |
   | D-019 | C001-T-134 | C001-TS-07508; rows 5 and 6 of C001-TS-0732; rows 8 and 9 of C001-TS-0747; rows 1 and 6 of C001-TS-07511; row 5 of C001-TS-07512 | C001-TC-109, C001-TC-112 |
   | D-021, D-022 | C001-T-134 | C001-TS-07537 to C001-TS-07544 | C001-TC-113 (CR-36) |
   | D-023, D-025 | C001-T-134 | C001-TS-07524 to C001-TS-07527; `shell_confirm_` | C001-TC-111 (CR-37) |
   | D-024, D-027, D-030, D-036 | C001-T-134 | C001-TS-07515 to C001-TS-07519, C001-TS-07522, C001-TS-07523 | C001-TC-109 |
   | D-031 | C001-T-134 | C001-TS-07520; row 5 of C001-TS-0711 and row 4 of C001-TS-0712; confirmation run | C001-TC-110 (CR-38) |
   | D-028, D-032 | C001-T-134 | C001-TS-07534 rows 1 to 10, C001-TS-07535; rows 4 and 3 of C001-TS-0711 and C001-TS-0712 | C001-TC-112 |
   | D-037 | C001-T-134 | row 5 of C001-TS-07508, row 7 of C001-TS-07511, row 4 of C001-TS-07512, row 11 of C001-TS-07534, row 7 of C001-TS-0747; module-level check | C001-TC-109, C001-TC-112 |
   | D-026, D-029 | C001-T-135 | C001-TS-07521, C001-TS-07528 to C001-TS-07531 | C001-TC-114 |
   | D-035 | C001-T-135 | C001-TS-07532 (rows 1 to 12), C001-TS-07533 | C001-TC-115 |
   | D-033, D-034 | C001-T-135 | C001-TS-07536; two rows of C001-TS-0756 | C001-TC-116, C001-TC-039 extension |

   - The 37 new scenarios split 6, 23 and 8 across the three tasks. 974 + 37 = 1011 (`60-test-plan.md:9`, `:25`).
   - Every requirement that §11 names for a defect is in the `implements` of its task. D-026's C001-REQ-0740 is the known CLI-owned reference.
2. **`implements`, `satisfies_ac`, `verified_by` and the test plan.**
   - `verified_by` matches the Further TS columns:
     - C001-T-133: 7 TS and 2 TC.
     - C001-T-134: 23 whole scenarios plus 6 with rows, "29 scenarios in all" (§11 item 72), and 5 TC.
     - C001-T-135: 9 TS and 4 TC.
   - The gaps in the requirement and AC lists are CR-40.
3. **Order, dependencies and shared code (pass, except CR-42).**
   - Edges: C001-T-133 → C001-T-134 → C001-T-135, and all three → C001-T-085, are in the frontmatter, the diagram (`40-work-breakdown.md:355-356`, `:412-414`) and the task table. TR-11: acyclic.
   - Every function of §11 "Shared code" has a Targets row in the task that §11 names: `matching_text`, `wrapper_len`, `approved_by_rules`, `restriction_matches`, `read_only_operands`, `file_accesses`, `operand_path`, `suggestions`, `never_matches`, and the adapter split.
   - Not raised: the D-022 code note names `read_only_operands` (`permission-rules.md:1350`), which the readonly row of C001-T-134 does not. Step 9 ("apply the tilde rules of §8 on the word as written") covers it.
   - Critical path: C001-T-134 runs on days 27 to 29, C001-T-135 ends on day 31, C001-T-085 runs on days 31 to 33, and all are leaves before C001-T-101 on day 39. The path stays at 39.5 days (`40-work-breakdown.md:763-770`).
4. **Sizes and the overrun rule.**
   - C001-T-133 is M: 6 scenarios and 2 rows.
   - C001-T-134 is L: 23 whole scenarios, at the top of the 13-to-24 band, plus 20 rows, 13 defects, two confirmation runs, a helper binary and a CI step.
   - C001-T-135 is L: 8 scenarios and 2 rows, with a large implementation.
   - The totals agree across `10-strategy.md` §6, `40-work-breakdown.md:653` and C001-RISK-002 (`70-risks.md:21`): 135 tasks, 16 S, 56 M, 63 L, 190 person-days and about 188 working days.
   - Q-t134size-01 was asked on "twelve Bash defects and 21 scenarios" (`10-spec/questions-log.md:1036`). The plan says so and keeps the answer.
   - The overrun rule is CR-39. CR-36 adds work to C001-T-134.
5. **Test-first runs.** Each run is in a step and a done-check:
   - D-023: step 1(a) and `:101`; the outcome rule is CR-37.
   - D-031: steps 1(b) and 3, and `:101`, `:104`; recording per kind is CR-38.
   - D-037: step 2 and `:102`; pass.
   - D-035 marker: C001-T-135 step 1 and `:94`, with an outcome rule; pass.
   - The session-query checks that §8 assigns to C001-T-134 are missing: CR-36.
6. **Windows and Git Bash in the test cases (pass).**
   - C001-TC-111 `shell_confirm_` and C001-TC-113 carry the `gitbash_` prefix on `win-gb`, with the runner's real Git Bash and the `gitbash-recorder` helper.
   - C001-TC-115: the junction row runs on `win-gb`, and Git for Windows' `sh` runs the fsmonitor script.
   - C001-TC-116 runs on `win-gb` without Git Bash. C001-TC-110 runs on a 2 MiB stack on the three platforms, plus a release-build step.
   - On Windows, rows of C001-TC-112 and C001-TC-114 with `~` or a drive-less path start the runner's Git Bash through the session query. They run only in the `test` job; `win-nogb` runs `nogitbash_` tests only, whose commands are `echo hi`.
7. **Hand-off (pass, except CR-43).**
   - Rule 1 matches §11 (21 defects and the parenthesis drop). Rules 2 to 7 are consistent with the tasks.
   - "Schema copies": no schema changed. The reading order puts C001-T-133 to C001-T-135 at positions 102 to 104. The definition of change done runs to C001-T-135.
   - The C001-M-05 gate row: CR-43.
8. **Leftovers.**
   - CR-40 (C001-REQ-0738) and CR-43.
   - Not raised:
     - the §12 history rows of `60-test-plan.md` keep the references from before the split;
     - in `change.md:34`, `:36` and `:37`, D-019, D-021 and D-022 say "fix in C001-T-133". These are P-01's answers before the split, in CLI-owned records; §11 and hand-off rule 1 name C001-T-134;
     - C001-T-075, C001-T-076 and C001-T-124 change only status and report.

### Rubric

The rows apply to the set in the frontmatter.

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 459 / 459; every requirement that §11 names for a defect is in `implements` of its task (check 1); list gaps in CR-40 |
| plan | P2 Each task has targets, verification and done-checks | CR-36, CR-37, CR-38, CR-41; otherwise every §11 code change has a target, a step and a check (check 3) |
| plan | P3 Dependency graph acyclic, milestones coherent | CR-42; TR-11 acyclic; the new edges sit in C001-M-05 and lead to C001-M-06; the critical path holds (check 3) |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 1011 / 1011; each new scenario and row runs in a test case of its task (check 1); exit records in CR-43 |
| plan | P5 Risks cover the hotspots touched | pass: C001-RISK-029 widened, C001-RISK-031 added for size and confirmation outcomes, C001-RISK-005 and C001-RISK-006 name C001-T-134 and C001-T-135; the overrun rule text in CR-39 |
| plan | P6 Rollout and rollback stated | pass: `75-rollout.md:74` names the user-visible changes of `v0.1.0-alpha.5`; C001-RB-001 withdraws it as a whole |
| plan | P7 ADRs for every remaining technical decision | pass: no new crate; the bound-or-stack choice of D-031 follows the outcome rule of §4.1 and goes into the report; the start-directory path is CR-41 |
| brief | 1 Defects, tasks, scenarios | pass |
| brief | 2 Lists against the test plan | CR-40 |
| brief | 3 Order and shared code | CR-42; otherwise pass |
| brief | 4 Sizes and overrun rule | CR-39; CR-36 adds work |
| brief | 5 Test-first runs | CR-36, CR-37, CR-38; D-035 and D-037 pass |
| brief | 6 Windows and Git Bash in test cases | pass |
| brief | 7 Hand-off rules | CR-43; otherwise pass |
| brief | 8 Leftovers | CR-40, CR-43 |

The ideation, stories, requirements, NFR, acceptance, domain, DoD and index rubrics apply to the
earlier phases, not to this plan re-review. The 10-spec critic reviewed the spec side of Rounds 29
to 38.

### G3 readiness

- **Blockers:** none.
- **Major:** CR-36. Fix it before G3. It adds a check, and possibly a mapping change, to C001-T-134, the task that P-01 kept as one at the top of the L cap.
- **Minors:** CR-37 to CR-43 are plan-text edits; none changes an estimate, and the edges of CR-42 move no date. Fix:
  - CR-39, CR-40 and CR-43 before C001-T-133 starts;
  - CR-37 and CR-38 before C001-T-134 starts;
  - CR-41 and CR-42 before C001-T-135 starts.
- **At the approval, P-01 sees:**
  - The revision adds 4 person-days: 186 to 190, and about 184 to 188 working days of calendar. The critical path stays at 39.5 days; C001-T-085 starts on day 31 instead of day 30.
  - C001-RISK-029's trigger has been reached. Every other C001-M-05 task is done (C001-T-076 in 775d0bc, 2026-12-04), so each day until G3 adds directly to the calendar.
  - C001-T-134 has grown since Q-t134size-01 was asked on 12 defects and 21 scenarios. It now has 13 defects, 23 whole scenarios and 20 rows, two confirmation runs, the D-037 check, a helper binary and a CI step, and CR-36 adds the session-query checks. The plan keeps it at L under the overrun rule, which C001-RISK-031 rates likely.
  - `v0.1.0-alpha.5` changes behaviour for users of `v0.1.0-alpha.4.1` (`75-rollout.md:74`): more Bash commands ask, deny rules match more, and on Windows there is one extra Git Bash start in some sessions.
  - Records outside the plan: the defect summaries of D-019, D-021 and D-022 say "fix in C001-T-133", while §11 and the hand-off name C001-T-134. D-026's reference C001-REQ-0740 is the known CLI-owned item.

**Reviewed set of this re-review (2026-12-04).** The frontmatter now holds the set of the D-038 to D-041 re-review, so this set is reproduced here: [C001-T-133, C001-T-134, C001-T-135, C001-T-085, C001-T-101, C001-T-130, C001-T-120, C001-T-121, C001-T-045, C001-T-048, C001-T-052, C001-T-122, C001-TC-109, C001-TC-110, C001-TC-111, C001-TC-112, C001-TC-113, C001-TC-114, C001-TC-115, C001-TC-116, C001-TC-035, C001-TC-037, C001-TC-038, C001-TC-039, C001-TC-040, C001-TC-043, C001-TS-07508, C001-TS-07509, C001-TS-07510, C001-TS-07511, C001-TS-07512, C001-TS-07513, C001-TS-07514, C001-TS-07515, C001-TS-07516, C001-TS-07517, C001-TS-07518, C001-TS-07519, C001-TS-07520, C001-TS-07521, C001-TS-07522, C001-TS-07523, C001-TS-07524, C001-TS-07525, C001-TS-07526, C001-TS-07527, C001-TS-07528, C001-TS-07529, C001-TS-07530, C001-TS-07531, C001-TS-07532, C001-TS-07533, C001-TS-07534, C001-TS-07535, C001-TS-07536, C001-TS-07537, C001-TS-07538, C001-TS-07539, C001-TS-07540, C001-TS-07541, C001-TS-07542, C001-TS-07543, C001-TS-07544, C001-TS-0711, C001-TS-0712, C001-TS-0732, C001-TS-0743, C001-TS-0747, C001-TS-0756, C001-AC-0706.1, C001-AC-0723.1, C001-AC-0726.1, C001-AC-0727.1, C001-AC-0728.1, C001-AC-0729.1, C001-AC-0730.1, C001-AC-0732.1, C001-AC-0733.1, C001-AC-0734.1, C001-AC-0735.1, C001-AC-0736.1, C001-AC-0738.1, C001-AC-0742.1, C001-AC-0749.1, C001-AC-0773.1, C001-AC-0774.1, C001-REQ-0706, C001-REQ-0723, C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0732, C001-REQ-0733, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736, C001-REQ-0738, C001-REQ-0740, C001-REQ-0742, C001-REQ-0749, C001-REQ-0773, C001-REQ-0774, C001-IF-011, C001-IF-001, C001-COMP-005, C001-COMP-012, C001-COMP-014, C001-COMP-016, C001-DOD-007, C001-M-05, C001-M-06, C001-RISK-002, C001-RISK-005, C001-RISK-006, C001-RISK-029, C001-RISK-031, C001-RB-001]

## Revision re-review — plan re-mapping for defects D-016 to D-018 (10-spec Rounds 27 and 28)

### Scope and checks

**Scope.** This is a focused re-review of the 20-plan edits that re-map the plan to the D-016 to
D-018 spec revision (10-spec questions-log Rounds 27 and 28; 10-spec critic CR-61 to CR-75; G2
approved again in c8a7969). The edits are the uncommitted working tree of `20-plan/` and the
`60-test-plan.md` edits committed with c8a7969 (§1, §4.5, §8 exits, §12). The review also covers
the IDs linked to them. The set is in the frontmatter:
- the changed tasks C001-T-067, 068, 069, 070, 074 and 093; the linked tasks C001-T-031 (session
  lock), C001-T-071 (C001-REQ-0925), C001-T-117 (C001-TS-01099) and C001-T-101 (only dependant of
  C001-T-070);
- the test cases C001-TC-068, 069, 070, 075, 096 and 016;
- the scenarios C001-TS-0906, 0908, 0909, 0946, 0947, 0948, 0530, 01088, 01099 and 0922, with
  C001-AC-0901.1, 0903.1, 0905.1 and 0911.1;
- C001-REQ-0901, 0145, 0903, 0905, 0911, 0917, 0919, 0921 and 0925; C001-NFR-008, C001-DOD-023,
  C001-IF-009, C001-IF-010, C001-COMP-007, C001-M-05, C001-RISK-002 and C001-RISK-030;
- the records: `10-strategy.md` §3 (C001-M-05), §4.4 and §6; `40-work-breakdown.md`; `handoff.md`
  ("Schema copies", the D-016 to D-018 rule, the C001-M-05 gate); `70-risks.md`; `75-rollout.md`;
  `78-observability.md`; `60-test-plan.md` §1, §2, §4.5, §5, §6, §7, §8, §11 item 71 and §12.

The set of the D-014 / D-015 re-review is the frontmatter at commit def4a03. Nothing outside the
set is judged again; CR-28 to CR-30 keep their recorded status. P-01's answers in Rounds 27 and 28
are taken as final.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 16 NFR, 133 tasks, 974 of
  974 TS mapped); 4 open items.
- `git diff --stat -- 20-plan`: 14 files, 261 insertions, 77 deletions. `git show c8a7969 --
  20-plan/60-test-plan.md`.
- `git diff --no-index --stat` of `schemas/v1/transcript-record.schema.json` against the 10-spec
  file: "1 insertion(+), 1 deletion(-)", which is the description that c8a7969 changed. The copy is
  still pending.
- Estimates counted from the task frontmatter: 16 S and 61 L, so 56 M of 133 tasks.
- Read in full: C001-T-067 to C001-T-070, C001-T-031 and C001-T-071; the diffs of C001-T-074 and
  C001-T-093; `handoff.md:56-124`. Read in part: the sections of `60-test-plan.md` named above.
- Spec text (data): C001-IF-010 §1, §4, §5 (`storage-layout.md:15-176`); `architecture.md:431-492`;
  CAP-09 acceptance `:49-124`, `:142-155`, `:287-304`; `nfr.md:102-110`; `70-dod.md:71`;
  questions-log Rounds 27 and 28; 10-spec critic `:576-600`, `:963-996`, `:1145-1167`; `change.md`.
- Code and history (data), read as evidence only: `crates/oxigent/tests/bash_env.rs:398-442`;
  `crates/oxigent-core/tests/transcript.rs:1-21`, `:85-89`; `crates/oxigent-it/tests/support/mod.rs:54-55`;
  `crates/oxigent/src/start.rs:671-687`; `crates/oxigent-core/src/session/mod.rs:105`;
  `crates/oxigent-core/src/store/lock.rs:49-80`; `crates/oxigent/src/options.rs:515`;
  `crates/oxigent-core/Cargo.toml:39`; `git show --stat 6b9b7b8`.
- **Not verifiable here:** whether a pull request has run the `metadata` job since c8a7969. That
  job fails until step 0 of C001-T-067 copies the schema.

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 5 |

| Finding | Severity | Owner |
|---|---|---|
| CR-31 | minor | planner; test designer |
| CR-32 | minor | test designer; planner |
| CR-33 | minor | test designer |
| CR-34 | minor | planner |
| CR-35 | minor | planner |

### CR-31 — Check (c) of C001-TC-068, the prompt record before the history, has no Targets row in C001-T-067 and needs a writer seam that no target builds
- **Severity:** minor
- **Refs:** C001-T-067, C001-TC-068, C001-REQ-0145, C001-REQ-0903, C001-IF-010
- **Evidence:**
  - The tests row names three checks: "Module-level checks of the replaced file, the kept lock and the cut line" — `20-plan/50-tasks/T-067-transcript-writing.md:55`. Step 7 adds a fourth: "a failed prompt append leaves the prompt out of the history." — `:81`.
  - Check (c) relies on "a transcript writer that the test injects returns an `io::Error` on the append of turn 2's prompt record" — `20-plan/60-test-plan.md:184`.
  - The session holds a concrete writer: "pub transcript: Option<Arc<Transcript>>," (`crates/oxigent-core/src/session/mod.rs:105`, data). No Targets row (`T-067-transcript-writing.md:45-57`) adds a way to inject one.
- **Why it matters:** Check (c) is the only planned check of the CR-70 rule for a failed prompt append, because C001-TS-0947 fails on a file before the append. The implementer must either add an unplanned seam to production code or drop (c). A reviewer who compares Targets with the diff cannot tell which one was intended.
- **Suggested fix:** Add "the prompt record before the history" to the tests row at `:55`. Then do one of two things:
  - add a Targets row for the seam; or
  - change the data of (c) to a file fault that needs no seam. The transcript is made read-only after turn 1 (the read-only attribute on Windows, mode 0400 on Linux and macOS, test not run as root, as C001-TS-0946 does) and writable again before turn 3.
- **Status:** open

### CR-32 — The kill loop of C001-TS-0906 does not keep its random kill point inside the child's run, and its 200 runs per platform run in every pull-request job that runs the tests
- **Severity:** minor
- **Refs:** C001-TS-0906, C001-TC-070, C001-T-069, C001-NFR-008, C001-DOD-023, C001-TC-096, C001-T-093
- **Evidence:**
  - **Where the kill point starts.**
    - "kills a child process at a seeded random point. The point falls after the child has reported its first completed record" — `T-069-resume.md:31`.
    - "wait for its first reported record; kill at a seeded random delay after it" — `T-093-nfr007-nfr008-files.md:47`.
    - The C001-TC-070 row has the same start and "200 runs per platform" (`60-test-plan.md:186`).
    - No text sets the end of the window, and none requires that the child is still running at the kill.
  - **What the kill must hit.** The NFR covers a kill "while a session runs" (`10-spec/30-nfr/nfr.md:104`). The child runs "against the mocked model client" (`T-069-resume.md:31`), whose delays are optional ("delays on the tokio clock", `60-test-plan.md:43`).
  - **Where the loop runs.**
    - §1 puts "NFR loops in the `nfr` job" (`60-test-plan.md:29`), and C001-TC-096 runs the method there (`:220`, `:282`).
    - The C001-TC-070 loop is in `resume.rs`. On each pull request it runs in the `test` job on three platforms (`:275`), in `msrv` (`:278`) and in `coverage` (`:265`, `:280`).
- **Why it matters:**
  - A scripted 5-turn session without model delays ends within milliseconds. A delay drawn past that end kills a child that has already exited, and the run passes without testing a kill.
  - So 200 of 200 runs can pass with few real kills. This holds for C001-TC-070 and for the C001-DOD-023 evidence of C001-TC-096, which draws its kill points the same way.
  - Five jobs per pull request start the debug test binary 200 times each. This goes against §1, and the plan states no time bound.
- **Suggested fix:**
  - In the C001-TC-070 and C001-TC-096 rows, in C001-T-069 step 6 and in C001-T-093 step 2:
    - the child's mocked model answers with delays;
    - the kill point is drawn between the first report and the child's expected end;
    - each run records whether the child was still running (its exit status) and draws again when it was not;
    - the report counts the kills that fell inside the run.
  - In §1 and the C001-TC-070 row, say which job runs the 200-run loop and its expected time. Otherwise mark the loop `#[ignore]` for the `slow-tests` or `nfr` job, and name that run in the C001-M-05 exit.
- **Status:** open

### CR-33 — Three test-plan records disagree with the revision: the harness location in §2, the `@unit` row in §5 and one sentence in §12
- **Severity:** minor
- **Refs:** C001-T-067, C001-TC-068, C001-TS-0947, C001-TS-0948
- **Evidence:**
  - **§2.** "(in `crates/oxigent-it/src/` and in the `oxigent-core` test helpers) therefore sets persistence off" — `60-test-plan.md:62-63`.
    - C001-T-067 targets instead "`crates/oxigent-it/tests/support/mod.rs` and the option builders of `crates/oxigent/tests/*.rs`" — `T-067-transcript-writing.md:54`.
    - In the code (data), the shared builder is "Options::builder()" in `crates/oxigent-it/tests/support/mod.rs:54`. `crates/oxigent-it/src/` has no `Options` builder.
  - **§5.** "| `@unit` | C001-TS-0682 (C001-TC-102); C001-TS-02096 (C001-TC-012, C001-T-127 extension) |" — `60-test-plan.md:232`. C001-TS-0948 is tagged `@unit` (`CAP-09-sessions/acceptance.md:65`), and §1 already names it (`60-test-plan.md:28`).
  - **§12.** "no task lists them in `verified_by` yet" — `60-test-plan.md:1464-1465`. The sentence is about C001-TS-0947 and C001-TS-0948, which `T-067-transcript-writing.md:12` now lists.
- **Why it matters:**
  - An implementer who follows §2 for step 6 looks in the wrong places. They can miss the facade tests in `crates/oxigent/tests/`, where persistence is on by default.
  - §5 is the list a reader uses to find the scenarios that run below the system boundary.
  - The §12 sentence contradicts the task file.
- **Suggested fix:**
  - §2: name the two places listed at `T-067-transcript-writing.md:54`.
  - §5: add "C001-TS-0948 (C001-TC-068, module level in the start code, C001-T-067)", with the reason given in the note under the scenario.
  - §12: replace the sentence with "C001-T-067 lists them (§11 item 71)".
- **Status:** open

### CR-34 — §4.4 says the other tasks of the D-016 to D-018 rows are not started, but its D-018 row keeps the changed C001-TS-01099 in the done C001-T-117 without stating the exception
- **Severity:** minor
- **Refs:** C001-T-117, C001-TS-01099, C001-T-067, C001-TC-016
- **Evidence:**
  - The rule: "where the owning task is done, the change and the new or changed scenarios go to a new task in C001-M-04 that depends on it, and the changed scenario leaves the done task's `verified_by`" — `10-strategy.md:182-183`.
  - The lead sentence: "The other tasks of those rows are not started yet and take their changes as they are built." — `:189-190`.
  - The D-018 row: "`crates/oxigent-it/tests/diagnostics.rs` sets persistence off (applied in `6b9b7b8`); … | C001-T-067 (C001-T-117 stays done)" — `:221`.
  - C001-T-117 has "status: done" and C001-TS-01099 in `verified_by` (`T-117-retry-and-diagnostics-scenarios.md:8`, `:12`). The C001-T-067 commit 6b9b7b8 changed `crates/oxigent-it/tests/diagnostics.rs` (`git show --stat 6b9b7b8`).
- **Why it matters:** The rule, the lead sentence and the row disagree, so a reader cannot tell whether the exception is deliberate. No done-check names C001-TS-01099 after its Given changed. Only the `cargo test --workspace` line of C001-T-067 runs it (`T-067-transcript-writing.md:88`).
- **Suggested fix:**
  - At `10-strategy.md:189-190`, write "The other tasks of those rows, except C001-T-117 (done), are not started yet".
  - In the D-018 row, give the reason for the exception: the Then is unchanged, the new Given is the CAP-01 convention, and the test changed under C001-T-067 in 6b9b7b8.
  - Add to the C001-T-067 done-check at `:96` that C001-TS-01099 passes.
- **Status:** open

### CR-35 — No task plans the persistence-off case of a resumed or continued start: the lock is planned, the skipped interrupted-call append is not
- **Severity:** minor
- **Refs:** C001-T-069, C001-T-068, C001-T-071, C001-REQ-0925, C001-REQ-0917, C001-IF-010
- **Evidence:**
  - The spec: "after the lookup of §4, the session lock of §5, persistence on or off, and the transcript append of the interrupted-call result (C001-REQ-0917; none with persistence off, C001-REQ-0925) run at start" — `10-spec/50-interfaces/storage-layout.md:57-60`. The clause came with c8a7969 (`git log -S"none with persistence off"`).
  - C001-T-068 plans the lock "whether persistence is on or off" (`T-068-session-lookup-and-locks.md:56`) and checks it (`:68`).
  - C001-T-069 appends with no condition: "Interrupted-call result appended at start through the transcript append of C001-T-067" — `T-069-resume.md:41`. Its step 3 (`:53-55`) and its done-checks (`:66-67`) have no persistence-off case.
  - C001-T-071 owns C001-REQ-0925 ("Skip transcript creation and appends when persistence is off" — `T-071-persistence-off.md:44`). Its dependency closure has no resume: "depends_on: [C001-T-054, C001-T-067]" (`:9`).
- **Why it matters:**
  - Take a resume or continue with persistence off, of a session whose transcript ends with an unanswered call. The start could append the interrupted-call result, against C001-REQ-0925 ("SHALL NOT create or append to any transcript file", `CAP-09-sessions/requirements.md:248`).
  - With a read-only transcript, the same start could fail with `Error::Storage`.
  - No scenario combines resume and persistence off, so no planned check would catch either case.
- **Suggested fix:**
  - In C001-T-069 step 3, add: "With persistence off no interrupted-call result is appended (C001-REQ-0925; C001-IF-010 §1), so this step cannot fail the start".
  - Add a module-level done-check: a resume and a continue with persistence off, of a session whose read-only transcript ends with an unanswered call, start without error, leave the transcript byte-identical and take the lock.
- **Status:** open

### Brief-specific checks

1. **D-016 moves and `verified_by` (pass).**

   | Scenario | Task, test case, file | Parts in the `depends_on` closure | Result |
   |---|---|---|---|
   | C001-TS-0906 | C001-T-069, C001-TC-070, `resume.rs` | resume (C001-T-069); transcript append with the cut line (C001-T-067 through C001-T-068, `T-069-resume.md:9`); the child is the test binary | pass; kill window in CR-32 |
   | C001-TS-0909 | C001-T-069, C001-TC-070 | resume; the cut line is removed at the first append (`T-069-resume.md:54`) | pass |
   | C001-TS-0908 without the summary | C001-T-067, C001-TC-068, `transcript.rs` | as built (`transcript.rs:404`) | pass |
   | C001-TS-0908, summary part | C001-T-074, C001-TC-075, `compaction.rs` | compaction; C001-T-067 in `depends_on` (`T-074-compaction.md:9`), which brings the tool calls and the denied call | pass |

   - The lists match. C001-T-067 and C001-TC-068 hold 14 scenarios each; C001-T-069 and C001-TC-070 hold 16 each; C001-T-074 and C001-TC-075 hold 16 each (`60-test-plan.md:184`, `:186`, `:191`).
   - C001-TS-0908 counts once both parts pass (`:421`). Rule 4 speaks of outline rows, but C001-TS-0856 was split by steps the same way, and Q-sessionscenarios-01 orders this split (`10-spec/questions-log.md:762`). Not raised.
2. **C001-TS-0946, 0947 and 0948 (pass).**
   - C001-TS-0946 runs in C001-T-069. Its parts are all in that closure: the lock and the continue lookup (C001-T-068 step 5) and the interrupted-call append (C001-T-069 step 3).
   - C001-TS-0947 runs in C001-T-067. Its parts: the Client session of `oxigent-core` (`start_client`, `transcript.rs:21`), `turn_setup_failed` (C001-T-018 through C001-T-019), the project key (C001-T-031) and the retry of step 3.
   - C001-TS-0948 runs in C001-T-067, all three rows:
     - step 2 resolves the storage directory before any resume step, so the resume row fails before any lookup exists (`T-067-transcript-writing.md:36`);
     - the `resume` option already exists (`crates/oxigent/src/options.rs:515`);
     - C001-T-068 keeps the scenario passing (`T-068-session-lookup-and-locks.md:31`, `:69`).
3. **Code changes: target, step, check and spec section.**

   | Change of C001-T-067 | Target | Step | Check | Spec cited | Result |
   |---|---|---|---|---|---|
   | (a) prompt record before the history | `:48` | 1 | (c) | C001-IF-010 §1; §6.2 (`architecture.md:466`) | CR-31 |
   | (b) storage directory first, home-resolver seam | `:49-50` | 2 | C001-TS-0948 | C001-IF-010 §1; ERR-STO-001; §6.2 (`:446`) | pass |
   | (c) a new session's files and lock at setup, retried | `:53` | 3 | C001-TS-0947, (d) | C001-IF-010 §1, §5 | pass |
   | (d) a file that is no transcript replaced | `:51` | 4 | (a) | C001-IF-010 §1, §4; §6.2 (`:479`) | pass |
   | (e) cut line removed before each append | `:52` | 5 | (b); C001-TS-0909 | C001-IF-009; §6.2 (`:488`) | pass |
   | (f) CAP-01 harness default | `:54` | 6 | `:96`; `cargo test --workspace` | CAP-01 conventions (CR-68) | pass; location in CR-33 |

   - C001-T-068: steps 1, 4 and 5 have targets (`:40`, `:42`), done-checks (`:68`) and check (e). Pass.
   - C001-T-069: steps 3 and 6 have targets (`:41-43`) and checks (C001-TS-0946, 0909 and 0906; `:67`). Pass, except CR-35.
   - C001-T-070: steps 1 to 3 have targets (`:38-39`) and the done-check at `:61`. Pass.
   - **Lock ownership is consistent.**
     - C001-T-031 built `SessionLock` (`T-031-storage-directory.md:39`; `store/lock.rs:49-80`).
     - C001-T-067 takes a new session's lock at setup (`T-067-transcript-writing.md:38`).
     - C001-T-068 takes the start lock of a resumed or continued session (`T-068-session-lookup-and-locks.md:30`).
     - A fork's new session gets its lock through the setup of C001-T-067 (`T-070-fork-sessions.md:29`).
     - §4.4 (`10-strategy.md:216-218`), §11 item 71 and `40-work-breakdown.md:645-648` say the same. The 10-spec G2 readiness allowed either task (`10-spec/90-critic-report.md:1165`).
4. **Schema copy (pass).** The copy is the first Targets row, step 0 and a done-check of C001-T-067 (`:45`, `:66`, `:94`). The "Schema copies" rule names the task (`handoff.md:61-62`), and the CHANGELOG names the change (`75-rollout.md:94`). The published file differs from the spec file only by this revision (Checks run).
5. **C001-TS-0906 against C001-NFR-008, C001-DOD-023 and C001-TC-096.**
   - The C001-TC-070 row follows the Method of C001-NFR-008 (`nfr.md:107`): a child process, a kill after the first reported record, a resume, the comparison, and 200 runs per platform.
   - C001-TC-096 stays the evidence of C001-DOD-023 (`60-test-plan.md:220`, `:261`; `78-observability.md:43`). C001-T-093 depends on C001-T-069 (`T-093-nfr007-nfr008-files.md:9`).
   - The seeded random kill point needs no new crate: `proptest` is already a dev-dependency of `oxigent-core` (`crates/oxigent-core/Cargo.toml:39`).
   - Not raised, as an implementation detail: the child reports from inside a libtest test and is killed before the test ends, so it must write its reports past the test output capture.
   - The kill window and the job placement are CR-32.
6. **Consistency of the records.**
   - The C001-M-05 exits agree: `10-strategy.md:100`, `handoff.md:179` and `60-test-plan.md:475`. C001-TS-0946 is covered by "C001-TC-068 to C001-TC-077" in the hand-off gate.
   - The counts agree: 16 S, 56 M, 61 L, 186 person-days and about 184 working days (`10-strategy.md:308`, `:329`, `:332`; `40-work-breakdown.md:118`, `:604`, `:645`; `70-risks.md:21`). The History entry (`10-strategy.md:381-389`) and the critical-path note (`40-work-breakdown.md:748-751`) hold.
   - These records are consistent with each other: the hand-off rule (`handoff.md:102-124`), C001-RISK-030 (`70-risks.md:49`), the rollout section (`75-rollout.md:83-97`), the observability row (`78-observability.md:43`) and §11 item 71 (`60-test-plan.md:1416-1434`).
   - Two disagreements are findings: §4.4 (CR-34) and the test-plan records (CR-33).
   - Not raised: "states whether D-016, D-017 and D-018 are closed" (`75-rollout.md:97`) sits beside an exit that requires the closure. The report then simply states it.
7. **C001-TS-0530 (pass).** The test is `bash_env_values_stay_out_of_diagnostics_and_transcripts_ts_0530`, with `.persist_session(true)` (`crates/oxigent/tests/bash_env.rs:425`, `:442`). The C001-TC-068 location (`60-test-plan.md:184`), the C001-T-067 target and verification (`:56`, `:86`) and the header of `transcript.rs:5-6` all agree.

### Rubric

The rows apply to the revision set in the frontmatter.

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 457 / 457; the requirements of the set stay in `implements` of C001-T-067 to C001-T-071 |
| plan | P2 Each task has targets, verification and done-checks | CR-31, CR-35; otherwise every change has a target, a step and a check (check 3) |
| plan | P3 Dependency graph acyclic, milestones coherent | pass: TR-11; no new edge; every moved scenario runs in a closure that has its parts (checks 1 and 2) |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 974 / 974; CR-32 for the kill window of C001-TS-0906; CR-33 for the records |
| plan | P5 Risks cover the hotspots touched | pass: C001-RISK-030 covers the setup order, the leftover file, the narrowed kill method, the partial fork and a CAP-01 regression |
| plan | P6 Rollout and rollback stated | pass: `75-rollout.md:83-97`; C001-RB-001 withdraws `v0.1.0-alpha.5` as a whole |
| plan | P7 ADRs for every remaining technical decision | n/a: the decisions are the architect's §6.2 entries and P-01's answers; the child mode and the home seam are test design and add no crate |
| brief | 1 D-016 moves | pass |
| brief | 2 C001-TS-0946 to 0948 | pass |
| brief | 3 Code changes and lock ownership | CR-31, CR-35; lock ownership pass |
| brief | 4 Schema copy | pass |
| brief | 5 C001-TS-0906 | CR-32 |
| brief | 6 Records | CR-33, CR-34 |
| brief | 7 C001-TS-0530 | pass |

The ideation, stories, requirements, NFR, acceptance, domain, DoD and index rubrics apply to the
earlier phases, not to this plan re-review. The 10-spec critic reviewed the spec side of Rounds 27
and 28.

### G3 readiness

- **Blockers:** none. **Majors:** none.
- **Minors:** CR-31 to CR-35 are plan-text edits. None changes an edge or an estimate.
  - Fix CR-31 and CR-33 before C001-T-067 resumes, since it is the first task to resume.
  - Fix CR-32 and CR-35 before C001-T-069 starts.
- **At the approval, P-01 sees:**
  - C001-T-070 rises from S to M. That adds 0.5 person-day, for 186 in total and about 184 working days.
  - A point that is new since G2. A fork whose session ends before a later setup completes a partial copy keeps a transcript that lacks some of the original's records, and C001-IF-010 §1 does not cover this case. The plan builds nothing for it and raises a defect only if a test or a review needs one (`T-070-fork-sessions.md:31`; C001-RISK-030). P-01 may prefer to raise the defect now.
  - C001-T-067 resumes with six changes to code built at 6b9b7b8 and keeps its L estimate.
  - The 200 kill runs of C001-TS-0906 run on every pull request, in addition to C001-TC-096 in the `nfr` job (CR-32).
  - D-016 to D-018 close as part of the C001-M-05 exit (`handoff.md:123-124`).

## Revision re-review — plan re-mapping for defects D-014 and D-015 (10-spec Rounds 25 and 26)

### Scope and checks

**Scope.** This is a focused re-review of the 20-plan edits that re-map the plan to the D-014 / D-015
spec revision (10-spec questions-log Rounds 25 and 26; 10-spec critic CR-57 to CR-59). The edits
were committed with the G2 approval in 5c9a817 (Gate log: "D-014, D-015 (P-01 2026-12-02): re-map
after the 10-spec revision; …"). The review also covers the IDs linked to those edits. The full set
is in the frontmatter:
- the changed tasks C001-T-125 (schema copy; C001-TS-01111 as written; C001-TS-01112 to
  C001-TS-01114) and C001-T-127 (C001-TS-02096 at module level);
- the tasks they name for parts, defects and order: C001-T-006, 008, 013, 015, 024, 116, 117 and
  126;
- the test cases C001-TC-002, 004, 012, 013 and 022;
- `60-test-plan.md` §1, §5 (`@unit`), §8 (the "ten more test cases" paragraph, the rows of
  C001-T-013, 014 and 024, and the C001-M-04 and C001-M-07 entries), §11 item 70 and §12;
- `10-strategy.md` §3 (C001-M-04), §4.4 (the lead and the D-014 and D-015 rows) and §6;
- `handoff.md` ("Schema copies", the rule for the 2026-12-02 revision, the C001-M-04 gate) and
  `75-rollout.md` "C001-M-04 revision pre-release";
- the spec items they verify: C001-REQ-0117, 0118, 0123 and 0219; C001-AC-0123.1 and
  C001-AC-0219.1; C001-TS-01111 to 01114, C001-TS-02036, 02095 and 02096; C001-IF-003, 014 and 015;
  C001-DOD-001 and 002.

The set of the earlier 2026-12-02 review (Rounds 17 to 23) is the frontmatter at commit 5c9a817
(`git show 5c9a817:.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/90-critic-report.md`).
Nothing outside the set is judged again. P-01's decisions in Rounds 25 and 26 are taken as final.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 and TR-11 at 100 % (74 US, 457 REQ, 16 NFR, 133 tasks, 971 of
  971 TS mapped); 4 open items.
- `git show --stat 5c9a817` and `git diff 5c9a817~1 -- 20-plan`:
  - the plan files changed are `10-strategy.md`, C001-T-125, C001-T-127, `60-test-plan.md`,
    `handoff.md` and the generated `80-traceability.md`;
  - no plan file is changed in the working tree.
- `git diff --no-index --stat` of `schemas/v1/message.schema.json` against the 10-spec file:
  - result "31 insertions(+), 9 deletions(-)", which is exactly the revision's change to the spec
    file in 5c9a817;
  - no other schema file changed in 5c9a817.
- Read in full: C001-T-125, C001-T-127 and `handoff.md:40-139`. Read in part: the rows of
  C001-TC-004, 012, 013 and 022, the §8 rows of C001-T-013, 014 and 024, §11 item 70, §12 and
  `10-strategy.md` §6.
- Spec text (data):
  - CAP-01 acceptance `:456-470` and `:550-617`; CAP-02 acceptance `:726-783`;
  - `message.schema.json:492-530`;
  - questions-log Rounds 25 and 26;
  - `change.md` (D-014, D-015 and the Gate log).
- Code and history (data), read only as evidence for the "no code change expected" statements:
  - stream-event forwarding: `crates/oxigent-core/src/session/mod.rs:743-787` (blame c4fd0df,
    "C001-T-024: Partial messages and raw stream events");
  - the `error` event: `crates/oxigent-model/src/http.rs:381-398` (blame 5bb5926, "C001-T-013:
    HTTPS transport, authentication headers, base URL validation and the SSE parser");
  - the mocked model client accepts any `RawEvent`: `crates/oxigent-model/src/seam.rs:83-88`,
    `mock.rs:118`;
  - the schema helper is included by path in `crates/oxigent-core/tests/trust.rs:9`, and
    `jsonschema` is a dependency in `crates/oxigent-core/Cargo.toml:19` and
    `crates/oxigent-model/Cargo.toml:39`;
  - `git show --stat a978dcb`;
  - the test names in `crates/oxigent-model/tests/request.rs:359`, `:397` and the models in
    `crates/oxigent-it/tests/request_shape.rs:206-229`.
- **Not verifiable here:** whether a pull request of the branch has run the `metadata` job since
  5c9a817. That job fails until C001-T-125 step 1 copies the schema.

### Status of the earlier findings

| Finding | Severity | Status | Evidence |
|---|---|---|---|
| CR-1 to CR-21 | 10 major, 11 minor | resolved, as recorded in the section below | This revision changes none of the fixes |
| CR-22 to CR-27 | 2 major, 4 minor | resolved before the G3 approval of 2026-12-02 (re-checked by presence only) | CR-22: "The plan critic fixes CR-22, CR-24 and CR-25 add a schema copy to C001-T-126" (`10-strategy.md:361-363`). CR-23: C001-T-133 and the rule "Defects D-012 and D-013 (before C001-M-06)" (`handoff.md:100-109`). CR-24: "the CR-24 revision of the two task files now holds them" (`60-test-plan.md:1274-1275`). CR-25: "depends_on: [C001-T-018, C001-T-027, C001-T-030, C001-T-037]" (`50-tasks/T-132-error-scope-and-protocol-conversions.md:9`). CR-26: "C001-T-001 to C001-T-133" (`00-index.md:22`), "Rounds 17 to 24" (`75-rollout.md:68`), "items 65 to 69 are marked "(Applied.)"" (`60-test-plan.md:1416`). CR-27: "is recorded by the architect's 2026-12-02 note under C001-ADR-009" (`handoff.md:54`) |

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 0 | 3 |

| Finding | Severity | Owner |
|---|---|---|
| CR-28 | minor | planner; test designer |
| CR-29 | minor | planner; test designer |
| CR-30 | minor | planner; test designer |

### CR-28 — The "No code change expected" text of C001-T-125 names the wrong owner for the `error` event and omits the task's own production change
- **Severity:** minor
- **Refs:** C001-T-125, C001-TS-01114, C001-TS-01111, C001-T-013, C001-T-024, C001-COMP-002, C001-REQ-0123
- **Evidence:**
  - **The plan credits the session task.**
    - "For C001-TS-01114 the session task drops the `error` event as built and ends the response
      as a failure (C001-IF-014 §7); a failure is a defect of C001-T-024, or of C001-T-015 when the
      retry does not happen, fixed there." — `20-plan/50-tasks/T-125-protocol-json-rows-as-built.md:34`
    - "\"No code change expected\" still holds: the session task drops the `error` event as built
      (it ends the response as a failure, C001-IF-014 §7); a failure is a defect of C001-T-024" —
      `20-plan/60-test-plan.md:1394-1396`
    - "C001-TS-01114 (critic CR-59) is the same drop rule for an `error` event" appears in the §8
      row of C001-T-024 (`60-test-plan.md:389`). The row of C001-T-013 (`:378`) does not name
      C001-TS-01114.
  - **In the code (data), the HTTP transport of C001-T-013 does it.**
    - "if raw.event == \"error\" {" and "return Err(ModelFailure::StreamError {" —
      `crates/oxigent-model/src/http.rs:383`, `:392`, from commit 5bb5926 ("C001-T-013: HTTPS
      transport, …").
    - The session task of C001-T-024 drops only `ping`: "if self.spec.partial_messages &&
      event.event != \"ping\" {" — `crates/oxigent-core/src/session/mod.rs:752` (commit c4fd0df).
    - The session task therefore never receives an `error` event. It receives a retry notice or a
      failure instead.
  - **The task has already changed production code.**
    - The task says: "The schema copy is the only non-test change." — `T-125-protocol-json-rows-as-built.md:34`
    - Its report says: "all other rows pass; is_synthetic now always written" (`:16`).
    - Its commit a978dcb changed "crates/oxigent-protocol/src/message.rs | 18 ++++---" (`git show
      --stat a978dcb`).
    - No Targets row names that file (`:39-45`).
- **Why it matters:**
  - If C001-TS-01114 fails, the hand-off sends the fix to "the module of the task that built the
    rule, with its module-level test extended" (`handoff.md:46-47`). The plan points to the
    session module of C001-T-024. The rule actually lives in `oxigent-model` › `http.rs` ›
    `to_item` (C001-T-013, C001-COMP-002), and that module's tests are where the regression check
    belongs.
  - A reviewer of C001-T-125 reads "the only non-test change" and then finds a change to
    `message.rs` in the task's own commit that no target, step or done item covers.
- **Suggested fix:**
  - In `T-125-protocol-json-rows-as-built.md:34` and in §11 item 70 (`60-test-plan.md:1394-1397`),
    write: "For C001-TS-01114 the HTTP transport of C001-T-013 turns the `error` event into a
    failure as built (`oxigent-model` › `http.rs`, C001-IF-014 §7), so no stream event reaches the
    session task; a failure is a defect of C001-T-013, or of C001-T-015 when the retry does not
    happen, fixed there."
  - In the §8 table, name C001-TS-01114 in the row of C001-T-013 (`60-test-plan.md:378`), or say in
    the row of C001-T-024 (`:389`) that C001-T-013 owns the conversion of the `error` event.
  - Replace "The schema copy is the only non-test change." with "Besides the schema copy, the only
    non-test change is the one already made in a978dcb: `is_synthetic` always written in
    `crates/oxigent-protocol/src/message.rs` (C001-TS-01111, user row), a fix in the protocol
    module."
  - Add that file to the Targets as a row marked done in a978dcb. Optionally add C001-COMP-002 to
    `components`.
- **Owner:** planner (C001-T-125, `60-test-plan.md` §8); test designer (§11 item 70)
- **Status:** open

### CR-29 — C001-T-127 and C001-TC-012 describe the C001-TS-02095 rows as "test model entries", while D-015 rests on `query()` taking no other table and the rows run on release-table models
- **Severity:** minor
- **Refs:** C001-T-127, C001-TS-02095, C001-TS-02096, C001-TC-012, C001-REQ-0219, C001-RISK-009
- **Evidence:**
  - **What the plan says.**
    - "C001-TS-02095 only, against `mock-api` with the recording diagnostics sink and a test model
      entry per row, provided the way the existing unsupported-parameter tests (C001-TS-02036)
      provide theirs" — `20-plan/50-tasks/T-127-disabled-thinking-rule.md:41`
    - "For C001-TS-02095: test model-table entries with each `thinking.disabled` rule, offering
      every effort level, the thinking mode disabled" — `20-plan/60-test-plan.md:104`
  - **The same task gives the reason for D-015.**
    - "because no release model has the table entry it needs and `query()` takes no other table
      (D-015, Q-ts02096level-01)" — `T-127-disabled-thinking-rule.md:32`
    - "No release model has that entry, and `query()` takes no other table" — `10-spec/questions-log.md:726`
  - **The tests (data) use release models.**
    - "/// C001-TS-02095 through `query()`: each row on a release-table model with the row's" —
      `crates/oxigent-it/tests/request_shape.rs:206`.
    - The rows use "claude-sonnet-5" ("accepted"), "claude-opus-4-8" ("absent"),
      "claude-opus-5-5" ("rejected") and "claude-haiku-5-5" ("up_to_effort_high") (`:211-229`).
    - C001-TS-02036 also names release model IDs (`:21-25`).
- **Why it matters:**
  - The two statements cannot both hold. Read literally, the T-127 row and the C001-TC-012 data
    ask for a way to give `query()` a test entry, which D-015 says does not exist. An implementer
    or reviewer may look for one, or build one.
  - The plan does not show that C001-TS-02095 is tied to four entries of the release table.
    C001-RISK-009 says thinking support "changes with model releases" (`70-risks.md:28`). A table
    review that changes one of those entries would break C001-TS-02095, and no plan text tells the
    reviewer to pick a new model for that row.
- **Suggested fix:**
  - `T-127-disabled-thinking-rule.md:41`: "C001-TS-02095 only, against `mock-api` with the
    recording diagnostics sink, each row on a release-table model whose entry has the row's
    `thinking.disabled` rule and every effort level, as C001-TS-02036 uses release models".
  - `60-test-plan.md:104`: "For C001-TS-02095: one release-table model per `thinking.disabled`
    rule whose entry offers every effort level, …".
  - Add to C001-RISK-009 that a changed entry of one of these models means picking a new model for
    that row of C001-TS-02095.
- **Owner:** planner (C001-T-127, C001-RISK-009); test designer (C001-TC-012)
- **Status:** open

### CR-30 — Records lag the re-mapping: item 70 is not marked applied, and the rollout, the hand-off revision rule and the effort history stop at Round 24
- **Severity:** minor
- **Refs:** C001-M-04, C001-T-125, C001-T-127, C001-RISK-002
- **Evidence:**
  - **§11 and §12 of the test plan.**
    - "70. The D-014 / D-015 revision (10-spec `questions-log.md` Rounds 25 and 26, §12). Both
      tasks are" — `20-plan/60-test-plan.md:1366`. The item has no "(Applied.)", although its
      changes are already in the task files (`50-tasks/T-125-protocol-json-rows-as-built.md:10-13`,
      `:41-45`, `:49-50`; `50-tasks/T-127-disabled-thinking-rule.md:32`, `:40-41`).
    - §12 still reads "Item 64 needs no change; items 65 to 69 are marked "(Applied.)" once they
      are in the task files." (`:1416-1417`).
  - **The rollout.**
    - "The milestone report of step 5 names the revision decisions (10-spec questions-log Rounds
      17 to 24)" — `20-plan/75-rollout.md:67-68`.
    - The C001-M-04 exit that this tag closes now requires "the revised `message.schema.json`
      copied by C001-T-125 (D-014), D-014 and D-015 are closed" (`10-strategy.md:99`).
    - The copy changes the published schema: it accepts `ping` and event types added after this
      release, but not `error`.
  - **The hand-off revision rule.**
    - "P-01 revised the spec once more after the C001-M-04 tag (10-spec questions-log Rounds 17 to
      24 and the critic findings CR-43 to CR-55;" — `20-plan/handoff.md:76-77`.
    - Its step 3, "then do C001-T-125 and C001-T-127 to C001-T-132" (`:86`), now also governs the
      resumption for Rounds 25 and 26.
  - **The effort history.**
    - `10-strategy.md` §6 "History" ends with the CR-22, CR-24 and CR-25 fixes, "with no change to
      any estimate" (`:361-363`). It has no entry for this revision.
    - Yet C001-T-125 grows from three to six scenarios in four test files of three crates, plus the
      schema copy, and keeps "estimate: S" (`T-125-protocol-json-rows-as-built.md:12`, `:15`,
      `:39-45`).
    - For C001-T-131 the same section counts "tests in five files of three crates: "a large
      implementation"" (`:348-349`).
- **Why it matters:**
  - The "(Applied.)" marks are how a reader of §11 tells open task changes from done ones. CR-26
    fixed the same drift for items 66 and 69.
  - A `v0.1.0-alpha.4.1` milestone report and CHANGELOG written from the rollout text would leave
    out the schema change that consumers of `schemas/v1/message.schema.json` see.
  - Without a History entry, a reader cannot tell whether the S of C001-T-125 was judged again.
    S is defensible: three of the six scenarios already pass according to the task's report, and
    no production code remains. The plan does not say so.
- **Suggested fix:**
  - Mark item 70 "(Applied.)" and write "items 65 to 70" in §12 (`60-test-plan.md:1416`).
  - `75-rollout.md:68`: write "Rounds 17 to 26", and name the schema change of D-014 and
    Q-streamevent-01 in the CHANGELOG of step 3.
  - `handoff.md:77`: write "Rounds 17 to 26 and the critic findings CR-43 to CR-59".
  - Add to `10-strategy.md` §6 History one line saying that the D-014 / D-015 re-mapping adds
    C001-TS-01112 to C001-TS-01114 and the schema copy to C001-T-125, and moves C001-TS-02096 within
    C001-T-127, with no change to any estimate, and why.
- **Owner:** planner (`10-strategy.md`, `75-rollout.md`, `handoff.md`); test designer
  (`60-test-plan.md` §11, §12)
- **Status:** open

### Brief-specific checks

1. **Every new or moved scenario has a runner and a task.**

   | Scenario | Test case | File | Task | Parts in the closure | Result |
   |---|---|---|---|---|---|
   | C001-TS-01111 (stream-event row as written) | C001-TC-004 | `crates/oxigent-protocol/tests/schema_messages.rs` | C001-T-125 | Protocol types and harness through C001-T-008 (`T-125-protocol-json-rows-as-built.md:9`); the revised copy of step 1 | pass |
   | C001-TS-01112 | C001-TC-022 | `crates/oxigent-core/tests/partial_messages.rs` | C001-T-125 | Partial messages (C001-T-024, milestone entry); the mocked model client accepts any `RawEvent`; the schema helper by path with `jsonschema` in `oxigent-core`; the revised copy | pass |
   | C001-TS-01113 | C001-TC-022 | same file | C001-T-125 | `ping` dropped as built by C001-T-024 (`session/mod.rs:752`) | pass |
   | C001-TS-01114 | C001-TC-013 | `crates/oxigent-it/tests/retry_http.rs` | C001-T-125 | `mock-api`, `query()` and the retry loop through C001-T-117 (C001-T-029), and C001-T-024, by the milestone entry | pass; the owner of the `error` conversion is in CR-28 |
   | C001-TS-02096 (`@unit`) | C001-TC-012, module level | `crates/oxigent-model/tests/request.rs` | C001-T-127 | Request assembly (C001-T-014), table types and schema (C001-T-126), `jsonschema` in `oxigent-model` | pass. Its test name `request_golden_an_effort_left_out_does_not_count_ts_02096` (`request.rs:397`) matches the filter of `cargo test -p oxigent-model request` |
   | C001-TS-02095 | C001-TC-012 | `crates/oxigent-it/tests/request_shape.rs` | C001-T-127 | unchanged | pass; its description is in CR-29 |

   - §5 lists C001-TS-02096 under `@unit` (`60-test-plan.md:224`). §1 says it adds no test case
     (`:28`).
   - The data match the spec. For C001-TS-01112, the three example events, and for C001-TS-01113,
     the two `ping` positions (`60-test-plan.md:115` against CAP-01 acceptance `:586-600`). For
     C001-TS-01114, the two Then steps (`:105` against `:609-610`).
2. **Preconditions and milestone order: pass.**
   - C001-T-024 and C001-T-117 are C001-M-02 tasks with "status: done"
     (`T-024-partial-messages.md:8`, `T-117-retry-and-diagnostics-scenarios.md:8`). C001-T-125 is
     a C001-M-04 task, and rule 2 of §8 gives a later-milestone task "every task of earlier
     milestones done (the milestone entry)" (`60-test-plan.md:353-354`).
   - C001-T-008 stays in `depends_on`. The preconditions name both tasks and the G2 and G3
     re-approvals (`T-125-protocol-json-rows-as-built.md:49-50`).
   - Unlike the CR-25 fix, no edge is added. That is acceptable because both tasks are done, so the
     graph cannot start C001-T-125 against unfinished work. The new scenarios add no edge, so the
     critical path is unchanged.
   - C001-T-127 depends on C001-T-116 and C001-T-126, both done. The hand-off resumes C001-T-125
     before it (`handoff.md:60`).
3. **The schema-copy rule of `handoff.md`: satisfied.**
   - The rule asks the plan to name the copying task (`handoff.md:57-58`). C001-T-125 is named,
     with the copy as its first commit (`:59-60`).
   - The task carries the copy as its first Targets row, step 1, the Verification
     `python3 scripts/ci/check_schemas.py` and the first done item
     (`T-125-protocol-json-rows-as-built.md:41`, `:54`, `:64`, `:72`).
   - C001-TS-01111 and C001-TS-01112 validate against `schemas/v1/`, so the copy must come first,
     as `60-test-plan.md:90` and `:115` state.
   - The copy is still pending. The published file differs from the 10-spec file only by the
     revision (Checks run).
   - The C001-M-04 exit includes the copy (`10-strategy.md:99`, `handoff.md:153`).
4. **Counts and exits: consistent.**
   - The revision adds three scenarios (C001-TS-01112, 01113, 01114): 968 + 3 = 971. These places
     agree with `sdd trace`: `60-test-plan.md:10`, `:34` ("971 of 971 … 954 scenarios run in the
     default CI; the 17 `@oracle`", and 971 − 17 = 954), `:468` (C001-M-07 exit) and
     `10-spec/00-index.md:107`.
   - Moving C001-TS-02096 changes no level count (unit 7, integration 85).
   - "ten more test cases" (`60-test-plan.md:321`): C001-TC-002, 004, 013, 022, 008, 012, 014, 016,
     035 and 043 are ten.
   - The C001-M-04 exits name the same C001-T-125 extensions (C001-TC-002, 004, 013, 022) in
     `10-strategy.md:99`, `handoff.md:153` and both columns of `60-test-plan.md:465`.
   - The §12 preamble (`:1419-1424`) matches its four rows (`:1446-1449`).
   - The §4.4 rows for D-014 and D-015 (`10-strategy.md:208-209`) name the same tasks, scenarios
     and code change as the task files.
5. **"No code change expected", checked against the code.**
   - C001-TS-01112 and C001-TS-01113: it holds. The session task forwards every event other than
     `ping` with its data unchanged (`session/mod.rs:752-758`).
   - C001-TS-01114: it holds, but through C001-T-013, not C001-T-024 (CR-28).
   - C001-TS-01111: a production change was already made (CR-28).
6. **Round 25 and 26 instructions: carried out.**
   - Q-pingevent-01: C001-T-125 is named as the copying task.
   - Q-ts02096level-01:
     - C001-T-127 dropped its `request_shape.rs` row for C001-TS-02096
       (`T-127-disabled-thinking-rule.md:41`);
     - the test plan places the scenario in `request.rs` (`60-test-plan.md:104`, `:379`, `:1448`);
     - "D-014 and D-015 close after G2 and G3 are approved again" is part of the C001-M-04 exit.
   - Q-streamevent-01 gives the plan no instruction; C001-TS-01112 runs it.

### Rubric

The rows apply to the revision set in the frontmatter.

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 457 / 457; C001-REQ-0123 is now also in `implements` of C001-T-125 (`T-125-protocol-json-rows-as-built.md:10`) |
| plan | P2 Each task has targets, verification and done-checks | CR-28 (the no-code-change paragraph of C001-T-125), CR-29 (the C001-TS-02095 data of C001-T-127). Otherwise every new or moved scenario has a target, a command and a done item |
| plan | P3 Dependency graph acyclic, milestones coherent | pass: TR-11 acyclic; C001-T-024 and C001-T-117 come through the milestone entry, both done; no new edge; critical path unchanged |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 971 / 971; brief-specific check 1 |
| plan | P5 Risks cover the hotspots touched | pass with CR-29: C001-RISK-009 covers the table-bound rows of C001-TS-02095 but does not name them |
| plan | P6 Rollout and rollback stated | CR-30: the `v0.1.0-alpha.4.1` report names Rounds 17 to 24 only; C001-RB-001 unchanged and still applies |
| plan | P7 ADRs for every remaining technical decision | n/a: the re-mapping takes no technical decision; the schema changes are P-01's spec decisions (Q-pingevent-01, Q-streamevent-01) and need no new crate |
| brief | New or moved scenarios have a runner and a task | pass |
| brief | Preconditions and milestone order (C001-T-024 and C001-T-117 before C001-T-125) | pass |
| brief | The schema-copy rule of `handoff.md` | pass |
| brief | Counts and exits | pass; CR-30 for the records outside the counts |
| brief | "No code change expected" against the code | CR-28 |

The ideation, stories, requirements, NFR, acceptance, domain, DoD and index rubrics apply to the
earlier phases, not to this plan re-review. The 10-spec critic reviewed the spec side of Rounds 25
and 26.

### G3 readiness

- **Blockers:** none. **Majors:** none.
- **Minors:** CR-28 to CR-30 are plan-text edits only; none of them changes a task's scope, an edge
  or an estimate. Fix CR-28 first, because C001-T-125 is the next task to resume, and its first
  commit is the schema copy.

## Revision re-review — plan update for the spec revision of 2026-12-02 (10-spec Rounds 17 to 23)

### Scope and checks

**Scope.** A focused re-review of what changed in 20-plan since its approval of 2026-11-29, for the
spec revision of 2026-12-02 (`docs/handoffs/chg-001-spec-revision-handoff.md`; 10-spec
questions-log Rounds 17 to 23), and of the IDs linked to those changes. The full set is in the
frontmatter:
- the new tasks C001-T-125 to C001-T-132;
- the edited tasks C001-T-006, 007, 010, 014, 016, 018, 028, 030, 037, 043, 045, 046, 050, 051,
  064, 065, 066, 078, 079, 081, 085, 087, 101, 119 and 123;
- the tasks that the new dependencies and edges name (C001-T-008, 027, 029, 031, 073, 116 and 118)
  and, for the status of CR-19 and CR-20, C001-T-032, 033, 035, 036, 044 and 056;
- the amendments of C001-ADR-001 and C001-ADR-007, and C001-ADR-009 for its test root certificate;
- `10-strategy.md` §1 to §4.4, §5 ("Crates added after C001-T-003") and §6; `40-work-breakdown.md`;
  `60-test-plan.md` §1, §4 (the test cases in the frontmatter), §7, §8, §11 items 64 to 69 and §12;
  `70-risks.md` C001-RISK-002, 009, 011, 024 and 025; `75-rollout.md` ("C001-M-04 revision
  pre-release", C001-RB-001, C001-RB-003); `handoff.md`; `00-index.md`;
- the new and adjusted scenarios of `60-test-plan.md` §12, the CLI flag scenarios moved out of
  C001-T-078, and the requirements they verify.

**Checks run.**
- `sdd lint 001 --phase 20-plan --json`: 0 errors, 0 warnings, 0 info.
- `sdd trace 001`: TR-01 to TR-08 at 100 % (74 US, 457 REQ, 16 NFR, 132 tasks, 968 of 968 TS
  mapped); TR-11 acyclic; 4 open items.
- `git diff HEAD` on `20-plan/` (HEAD f254486; the plan update is uncommitted) and
  `git diff --stat HEAD` on `10-spec/50-interfaces/`.
- Recomputed from the frontmatter of all 132 task files:
  - Estimates: 17 S, 54 M, 61 L, 184.5 person-days. The rows of `10-strategy.md` §6 match
    (C001-M-04: 29 tasks, 6 S, 8 M, 15 L, 41 days; C001-M-06: 13 tasks, 2 S, 5 M, 6 L, 18 days) and
    sum to the total of `10-strategy.md:306`.
  - Scenarios per changed task: C001-T-030 24, C001-T-079 24, C001-T-087 23, C001-T-081 14,
    C001-T-131 8, C001-T-078 6, C001-T-130 3. All fit the sizing rule of `10-strategy.md` §6.
  - Hand-off order: the new tasks (items 83 to 90) and the tasks with new edges (C001-T-079 at
    104, C001-T-087 at 113) come after every task they depend on.
  - Edges: every new edge points forward or stays inside its milestone.
- Read in full: C001-T-125 to C001-T-132, C001-T-050, C001-T-051, C001-T-118 and `handoff.md`.
  The other changed files were read through their diffs, and `60-test-plan.md` through the §4 rows
  of the frontmatter test cases, the §8 table, §11 items 64 to 69 and §12.
- Spec and hand-off text (data): 10-spec questions-log Rounds 17 to 23; the `defects` of
  `change.md`; hand-off §1 to §6; C001-TS-01087; C001-REQ-0219, C001-REQ-0232 and C001-TS-02095 to
  C001-TS-02099; C001-TS-0512; C001-TS-0788; C001-TS-1250 to C001-TS-1264, C001-TS-1282,
  C001-TS-1309, C001-TS-1335 and C001-REQ-1216; C001-IF-004 "Rule values"; C001-IF-011 §2;
  C001-DOD-001.
- Repository files (data): `.github/workflows/ci.yml:248-258`, `scripts/ci/check_schemas.py`,
  `schemas/SOURCE` and `schemas/v1/`; the presence of every test and source file that the new and
  resumed tasks name; `crates/oxigent-core/src/permission/pattern.rs:22`, `:167-200` (relative
  patterns already anchored at both path forms, as C001-T-130 step 2 states);
  `crates/oxigent/src/client.rs:130` (`Client::interrupt`); no platform `cfg` in
  `crates/oxigent/src`.
- **Not verifiable here:** Anthropic's current prices and disabled-thinking support (C001-T-126
  step 1); how and when the conductor closes D-002, D-003 and D-005 to D-011 after G2 (hand-off §6
  step 2).

### Status of the earlier findings

| Finding | Severity | Status | Evidence |
|---|---|---|---|
| CR-1 to CR-11 | 7 major, 4 minor | resolved, as recorded on 2026-11-29 | Table "Status of the earlier findings" of the earlier report (see "Earlier reviews" below); CR-11 was re-checked then only for the recording proxy and `schemas/SOURCE`. This revision changes none of the fixes |
| CR-12 to CR-18 | 3 major, 4 minor | resolved, as recorded on 2026-11-29 | Table "Status of CR-12 to CR-18" of the earlier report; CR-17 for its plan part. Unchanged by this revision |
| CR-19 | major | resolved | C001-TS-0608 and C001-TS-0609 left C001-T-044 (`50-tasks/T-044-web-tool-rules.md:12`) and run in C001-T-119 (`50-tasks/T-119-permission-scenarios-rules-and-paths.md:12`). C001-T-032 keeps "verified_by: [C001-TS-0810, C001-TC-030]" (`50-tasks/T-032-settings-sources.md:12`) and C001-T-033 "verified_by: [C001-TS-0827, C001-TS-0854, C001-TC-031]" (`50-tasks/T-033-settings-validation.md:12`). C001-TS-0802 to C001-TS-0807, C001-TS-0821, C001-TS-0822 and C001-TS-0825 run in C001-T-035 (`50-tasks/T-035-workspace-trust.md:12`) and C001-TS-0801 in C001-T-036 (`50-tasks/T-036-sensitive-keys.md:12`). C001-TS-0764 and C001-TS-0794 left C001-T-045 for C001-T-046 (`50-tasks/T-045-permission-callback.md:12`, `50-tasks/T-046-permission-updates.md:12`) |
| CR-20 | minor | resolved | "estimate: L" in `50-tasks/T-056-read-size-limits.md:15` and `50-tasks/T-081-cli-json-output.md:15`; "C001-T-056 and C001-T-081 raised from M to L, because each lists 13 scenarios" (`10-strategy.md:325`) |
| CR-21 | minor | resolved | "C001-T-005 owns it (record correction); C001-T-064 keeps it green." (`60-test-plan.md:295-296`); C001-RB-003 lists "C001-T-083, C001-T-084, C001-T-087" (`75-rollout.md:89`) |

### Summary

| blocker | major | minor |
|---|---|---|
| 0 | 2 | 4 |

| Finding | Severity | Owner |
|---|---|---|
| CR-22 | major | planner |
| CR-23 | major | planner; conductor (P-01's timing) |
| CR-24 | minor | planner; test designer |
| CR-25 | minor | planner |
| CR-26 | minor | planner; test designer |
| CR-27 | minor | architect; planner |

### CR-22 — The revised model-table schema has no task that copies it to `schemas/v1/`: the required `metadata` job fails, and C001-TS-02099 validates against the old copy
- **Severity:** major
- **Refs:** C001-T-126, C001-T-008, C001-IF-015, C001-TS-02099, C001-TC-008, C001-REQ-0219, C001-REQ-0232
- **Evidence:**
  - **The revision changes the schema file, not its copy.** `git diff --stat HEAD` on
    `10-spec/50-interfaces/` lists "model-table.schema.json  |  32 ++++-"; `git status` shows no
    change under `schemas/`.
  - **The copies, their check and their readers.**
    - "1. Copy the schema files into `schemas/v1/` with a CI check that they stay byte-identical to
      the spec files." — `20-plan/50-tasks/T-008-schema-harness.md:49`
    - "Loads `schemas/v1/`, registers each under its `$id`, validates a `serde_json::Value`" —
      `20-plan/50-tasks/T-008-schema-harness.md:38`
    - Repository (data): "- name: Schema copies byte-identical to the spec (C001-T-008)" with
      "run: python3 scripts/ci/check_schemas.py" in the pull-request job `metadata` —
      `.github/workflows/ci.yml:257-258`; the script fails when
      "spec[name].read_bytes() != published[name].read_bytes()" — `scripts/ci/check_schemas.py:32`.
  - **C001-T-126 relies on the revised schema but does not copy it.** Its Targets name
    `model-table.json`, `data/README.md`, `table.rs` and `tests/table.rs` only
    (`20-plan/50-tasks/T-126-model-table-tiers-thinking-reviewed.md:37-40`), including
    "C001-TS-02099: the release table and its five variants validated against the revised schema
    through the C001-T-008 harness" (`:40`). Its precondition reads "10-spec G2 approved again with
    the revised `model-table.schema.json`." (`:45`).
  - **The old schema refuses the new fields:** "the review date T-010 step 1 asks to record in the
    file (no extra fields allowed)" — `change.md:17` (D-002).
  - **No other file names the copy.** The code-change column of the D-002 row reads "table data and
    types; request assembly; per-request pricing" (`20-plan/10-strategy.md:189`); a search of
    `20-plan/` finds `schemas/v1` only in C001-T-008, C001-T-098 and C001-T-101.
  - "all pull-request jobs of C001-T-002 must be green." — `20-plan/handoff.md:49-50`
- **Why it matters:**
  - Once the revised spec is committed, the `metadata` job fails on every pull request until
    someone copies the file. The first pull requests after the revision are those of the five
    resumed tasks, which do not touch the model table, and the hand-off forbids merging them red.
  - Until the copy happens, the harness validates against the old schema. The "reviewed" row of
    C001-TS-02099 and the release table with `price_tiers` and `thinking.disabled` then fail against
    a correct implementation, so C001-T-126 cannot meet its done criterion as written.
  - The copies are what C001-T-098 publishes with the documentation; an unowned copy can ship stale.
  - This is an implied change of Q-modeltable-01 that lands in no task.
- **Suggested fix:**
  - Add to C001-T-126 the Targets row "modify | `schemas/v1/model-table.schema.json` › copy of
    C001-IF-015 | byte-identical to `10-spec/50-interfaces/model-table.schema.json` (check of
    C001-T-008)", a first step and the done item "the schema check of the `metadata` job passes".
  - C001-T-126 comes after the resumed tasks, so also state the order: in the `handoff.md` rule "The
    spec revision of 2026-12-02", step 1, say that the copy lands in the first pull request after the
    revision. Alternatively, have the conductor's commit of the revised spec include the copy.
  - Name the copy in the code-change column of `10-strategy.md:189`.
  - Optionally, add a general hand-off rule: a spec revision that changes a `*.schema.json` file
    names the task that re-copies it.
- **Owner:** planner (C001-T-126, `handoff.md`, `10-strategy.md` §4.4)
- **Status:** open

### CR-23 — Defect D-012 stays open with no task, risk or slot, while C001-T-101 and the definition of change done require that no defect is open
- **Severity:** major
- **Refs:** C001-REQ-0749, C001-T-101, C001-M-07, C001-M-06, C001-T-085, C001-REQ-1216, C001-T-130
- **Evidence:**
  - **P-01's answer leaves the timing open.** "1. Defect, fix later (Recommended) — record a defect
    on C001-REQ-0749 and exclude redirect-only asks from the promise for now." and
    "**Answer:** Defect, fix later (Recommended)" — `10-spec/questions-log.md:681`, `:684`.
  - **The plan schedules nothing.**
    - "no task now: defect D-012 stays open on C001-REQ-0749 ("fix later", P-01); C001-T-130 leaves
      these calls as built" — `20-plan/10-strategy.md:199`
    - "defect D-012 is open and has no task in this revision" — `20-plan/handoff.md:78`
    - In `20-plan/`, D-012 appears only at `10-strategy.md:199`, `handoff.md:78`,
      `50-tasks/T-130-suggestion-both-path-forms.md:38`, `:64` and `60-test-plan.md:1342`.
      `70-risks.md` has no entry for it.
  - **The end state requires it closed.**
    - "- `70-dod.md` evidence is filled for every DoD item; `sdd defect` lists no open defect." —
      `20-plan/50-tasks/T-101-archive-change.md:44`
    - "- No defect is open (`sdd status`), and P-01 has approved the implementation gate." —
      `20-plan/handoff.md:293`
    - The C001-M-07 exit ends with "the change is archived (C001-T-101)" — `20-plan/10-strategy.md:101`.
  - **The CLI saves the suggestion.** "WHEN the user chooses allow always, THE CLI app SHALL answer
    the permission request with an allow decision that carries the permission updates suggested for
    the call (C001-REQ-0749)" — `10-spec/20-capabilities/CAP-12-cli-app/requirements.md:176`.
    C001-T-085 builds this in C001-M-06.
- **Why it matters:**
  - As planned, C001-T-101 cannot run and the C001-M-07 exit cannot be met. No task, milestone or
    estimate covers the fix, the spec revision it needs, or its tests, and the 184.5 person-days of
    `10-strategy.md` §6 leave it out.
  - Without a risk or a trigger, nothing prompts anyone to schedule it. The implementer would first
    meet the defect at the archive step.
  - From C001-M-06 the gap is visible to users. For `make > /tmp/x`, "allow always" saves
    `Bash(make)`, which never approves the call, so the user is asked again. P-01 chose to fix the
    same class of problem now for ask rules (Q-askrulesuggest-01, critic CR-46).
  - The visibility asked for in the brief holds: the hand-off, `10-strategy.md` §4.4 and C001-T-130
    all name the defect. What is missing is its closure.
- **Suggested fix:**
  - Ask P-01 when D-012 is fixed (question Q-redirfix-01 in the hand-back). The recommendation is
    before C001-M-06, because C001-T-085 saves suggestions.
  - Add a placeholder task in the chosen milestone, "Fix D-012 after its spec revision". It covers
    the Edit and Read rules for redirection and `tee` targets in the Bash row of C001-IF-011 §9,
    keeping the unquoted-expansion case excluded. Mark it `blocked` until the revision. Give it an
    edge to C001-T-085 if it lands in C001-M-06, and an edge to C001-T-101 in any case. Count it in
    `10-strategy.md` §6.
  - Add a risk row whose trigger is "C001-M-06 (or C001-T-099) starts with D-012 open".
- **Owner:** planner (task, edges, estimate, risk); conductor (P-01's timing)
- **Status:** open

### CR-24 — Two resumed task files still differ from the test plan, which marks the correction applied: C001-T-050 names a test target that does not exist, and C001-T-051 lacks the `git` and `rg` precondition
- **Severity:** minor
- **Refs:** C001-T-050, C001-T-051, C001-TC-049, C001-TC-015, C001-TC-050, C001-TS-02020, C001-TS-0512
- **Evidence:**
  - **The test plan marks both corrections applied.**
    - "65. (Applied.) Targets, Verification and "Done when" that still differ from §4:" —
      `20-plan/60-test-plan.md:1271`
    - "- C001-T-050: the key-helper tests live in `crates/oxigent/tests/key_helper.rs`
      (C001-TC-015, C001-TC-049), where the code has them." — `:1295-1296`
    - "- C001-T-051: Preconditions name `git` and `rg` on `PATH` of every `OS3` leg
      (C001-TS-0512)." — `:1297`
  - **C001-T-050 was not changed.**
    - "| add | `crates/oxigent-core/tests/key_helper.rs` › tests with script helpers | Every
      scenario; the extension of C001-TC-015; the key-helper row of C001-TS-01054 |" —
      `20-plan/50-tasks/T-050-key-helper.md:40`
    - Its Verification reads "- `cargo test -p oxigent-core --test key_helper`" — `:56`.
    - The repository holds `crates/oxigent/tests/key_helper.rs` and no `key_helper.rs` under
      `crates/oxigent-core/tests/`. The C001-TC-049 row names "`crates/oxigent/tests/key_helper.rs`"
      (`60-test-plan.md:150`).
  - **C001-T-051 was not changed.**
    - Its Preconditions read "- C001-T-022, C001-T-039, C001-T-043 and C001-T-049 done." —
      `20-plan/50-tasks/T-051-bash-run-timeouts-output.md:46`.
    - C001-TC-050 needs "`git` and `rg` on `PATH` of every `OS3` leg" (`60-test-plan.md:151`) for
      the rows "rg zzz file.txt" and "git diff --exit-code" of C001-TS-0512
      (`10-spec/20-capabilities/CAP-05-bash-tool/acceptance.md:168`, `:174`).
- **Why it matters:**
  - C001-T-050 and C001-T-051 are among the first tasks resumed after the revision.
    - The Verification command of C001-T-050 fails, because `oxigent-core` has no test target
      `key_helper`. The C001-TS-02020 change is described in a file other than the one that holds
      the test.
    - On a runner without `rg`, a row of C001-TS-0512 fails against a correct implementation, and
      the task file gives no warning.
  - The "(Applied.)" marks in §11 are what the planner and the critic rely on. Here two bullets
    carry the mark without having been applied.
- **Suggested fix:**
  - In C001-T-050, change the Targets row and the Verification to
    `crates/oxigent/tests/key_helper.rs` and `cargo test -p oxigent --test key_helper`. Check the
    `sensitive_keys.rs` row as well: the repository has that file in both `crates/oxigent-core/tests/`
    and `crates/oxigent/tests/`.
  - In C001-T-051, add the precondition "`git` and `rg` on `PATH` of every `OS3` leg".
  - Mark item 65 "(Applied.)" only once every bullet is in its task file.
- **Owner:** planner (C001-T-050, C001-T-051); test designer (§11 item 65)
- **Status:** open

### CR-25 — C001-T-132 runs C001-TS-01087, which lists `Client::interrupt`, without C001-T-030 in its dependency closure; its intent credits C001-T-027 with that method
- **Severity:** minor
- **Refs:** C001-T-132, C001-TS-01087, C001-T-030, C001-T-027, C001-REQ-0144
- **Evidence:**
  - **The scenario needs `Client::interrupt`.** "And the list holds at least "Client::connect",
    "Client::send", "Client::interrupt", "OptionsBuilder::build" and the item type of the stream
    returned by "query"" — `10-spec/20-capabilities/CAP-01-query-api-and-agent-loop/acceptance.md:1059`
  - **C001-T-132 credits the wrong task and lacks the edge.**
    - "depends_on: [C001-T-018, C001-T-027, C001-T-037]" —
      `20-plan/50-tasks/T-132-error-scope-and-protocol-conversions.md:9`
    - "C001-TS-01087 lists `Client::connect`, `Client::send`, `Client::interrupt`,
      `OptionsBuilder::build` and the `query` stream, which C001-T-027 builds" — `:29-30`
  - **C001-T-030 builds the method.**
    - C001-T-027's report says: "settings setters, interrupt, set_permission_mode left to their
      tasks" — `20-plan/50-tasks/T-027-facade.md:16`.
    - C001-T-030 has the target "| modify | `crates/oxigent/src/client.rs` › `interrupt()`,
      `cancel()`, `close()`, `Drop` | Public operations |"
      (`20-plan/50-tasks/T-030-interrupt-cancel-drop.md:39`) and is "status: blocked" (`:8`).
    - No task in the closure of C001-T-132 depends on C001-T-030.
  - **The plan's own rule:** "the scenario as written runs in the task whose `depends_on` closure
    first has every part its steps need" — `20-plan/handoff.md:43-44`.
- **Why it matters:**
  - The risk is small today. The method is in the code (`crates/oxigent/src/client.rs:130`,
    written under C001-T-030), and the hand-off resumes C001-T-030 before C001-T-132
    (`handoff.md:70-73`).
  - The graph alone, however, lets `sdd` start C001-T-132 while C001-T-030 is still `blocked`.
    One assertion of the scenario then depends on unfinished work.
  - The timing note "C001-T-132 on day 14.5 (after C001-T-027)" (`40-work-breakdown.md:714-715`)
    leaves out this dependency.
- **Suggested fix:**
  - Add C001-T-030 to `depends_on` of C001-T-132 and add the edge to `40-work-breakdown.md`.
  - Reword the intent to "`Client::interrupt`, which C001-T-030 builds".
- **Owner:** planner
- **Status:** open

### CR-26 — Navigation and release records lag the revision: the index stops at C001-T-124, the report of the C001-M-04 revision pre-release names only Rounds 17 to 22, and §11 and §12 of the test plan disagree about their own items
- **Severity:** minor
- **Refs:** C001-M-04, C001-T-125, C001-T-130, C001-T-132
- **Evidence:**
  - **The index stops at C001-T-124.** "5. The task files in `50-tasks/`, C001-T-001 to C001-T-124,
    in the order of `handoff.md`" — `20-plan/00-index.md:22`. The hand-off lists 132 tasks
    (`handoff.md:138-269`).
  - **The rollout names Rounds 17 to 22 only.** "The milestone report of step 5 names the revision
    decisions (10-spec questions-log Rounds 17 to 22)" — `20-plan/75-rollout.md:67-68`.
    - The revision runs to Round 23 (`10-strategy.md:174-176`).
    - Round 23's Q-askrulesuggest-01 changes shipped behaviour through C001-T-130.
  - **§11 and §12 of the test plan disagree.**
    - "§11 items 64 to 68 list what the task files still need." — `20-plan/60-test-plan.md:1363-1364`
    - Item "69. (Applied.) C001-TC-079 placement after the planner's last task revision" lies
      outside that range (`:1343`).
    - Item 66 (`:1298`) has no "(Applied.)", though `10-strategy.md:98` and `handoff.md:129` hold
      its content.
- **Why it matters:**
  - The index sends a reader to a task list that ends eight tasks early.
  - A `v0.1.0-alpha.4.1` milestone report written from the rollout text would leave out the
    ask-rule suggestion change and the deferral of D-012.
  - The "(Applied.)" marks no longer show what is still open (see also CR-24).
- **Suggested fix:**
  - In `00-index.md`, write "C001-T-001 to C001-T-132" and add "C001-T-125 to C001-T-132 carry the
    spec revision of 2026-12-02 (`10-strategy.md` §4.4)".
  - In `75-rollout.md`, write "Rounds 17 to 23".
  - In `60-test-plan.md` §12, write "items 64 to 69", and mark item 66 "(Applied.)".
- **Owner:** planner (`00-index.md`, `75-rollout.md`); test designer (`60-test-plan.md` §11, §12)
- **Status:** open

### CR-27 — The plan records `rcgen` as a crate added outside the ADRs, while the hand-off rule and C001-RISK-011 still say that no task picks a library
- **Severity:** minor
- **Refs:** C001-T-064, C001-ADR-009, C001-RISK-011
- **Evidence:**
  - **The rules forbid it.**
    - "- **No `unsafe` code** (C001-CON-16) and no library choice outside the ADRs." —
      `20-plan/handoff.md:51`
    - "no task picks a new library" — `20-plan/70-risks.md:30` (C001-RISK-011)
  - **The plan records it.**
    - "**Crates added after C001-T-003** (recorded in `docs/dependencies.md`): `rcgen` 0.14.10 with
      the ring backend, a dev-dependency of `oxigent-it` for the TLS page server, added by
      C001-T-064." — `20-plan/10-strategy.md:241-242`
    - "| modify | `crates/oxigent-it/Cargo.toml` › `[dev-dependencies]` | `rcgen` 0.14.10 with the
      ring backend, for the TLS page server; recorded in `docs/dependencies.md` |" —
      `20-plan/50-tasks/T-064-webfetch-tool.md:54`
  - **The ADR names no generator.** The ADR that covers the test root certificate says only "a test
    root certificate. The certificate is parsed with the PEM support of `rustls-pki-types`." —
    `20-plan/20-decisions/ADR-009-webfetch-networking.md:119-120`.
- **Why it matters:**
  - The impact is small: the crate is test-only, and its ring backend is already the TLS provider.
  - Still, the plan now accepts a library chosen in code with no architect note and no stated
    boundary, while its own rules forbid such choices.
  - The next implementer cannot tell whether a dev-dependency of `oxigent-it` needs an ADR.
- **Suggested fix:** Choose one of the following.
  - Add a dated note under C001-ADR-009 (test root certificate) that names `rcgen` 0.14.10 with the
    ring backend and the alternative, certificates kept as fixtures.
  - Or state in the hand-off rule and in C001-RISK-011 that a dev-dependency of the unpublished
    `oxigent-it` needs only the §5 checks and a `docs/dependencies.md` record.
- **Owner:** architect (C001-ADR-009 note); planner (`handoff.md`, C001-RISK-011)
- **Status:** open

### Brief-specific checks

1. **Every decision of Rounds 17 to 23 and every implied code change lands in a task.**

   | Round | Decision | Task | Implied code change | Result |
   |---|---|---|---|---|
   | 17 | Q-revscope-01 | — | none (scope of the revision) | n/a |
   | 17 | Q-errscope-01 (D-003) | C001-T-018 (resumes), C001-T-132 | `Error::Protocol` and `From<ProtocolError>` (C001-T-018 step 7); `From<RuleParseError>` (C001-T-132) | pass; the runner of C001-TS-01087 is in CR-25 |
   | 17 | Q-budgetrow-01 (D-005) | C001-T-030 (resumes) | none | pass |
   | 17 | Q-callbackrows-01 (D-006, D-007) | C001-T-046 (resumes) | none | pass |
   | 17 | Q-keyhelpertext-01 (D-009) | C001-T-050 (resumes) | warning text (step 3) | pass; task record in CR-24 |
   | 18 | Q-envexit-01 (D-010) | C001-T-051 (resumes) | exit-code classification (step 4) | pass; precondition in CR-24 |
   | 18 | Q-modeltable-01 (D-002) | C001-T-126 to C001-T-128 | table data and types, request assembly, per-request pricing | CR-22: the schema copy has no task |
   | 18 | Q-suggestforms-01 (D-008) | C001-T-130 | `permission/suggest.rs` | pass |
   | 18 | Q-ratifycode-01 | C001-T-129, C001-T-131 | none (as built) | pass |
   | 19 | Q-serdeasbuilt-01 | C001-T-125 | none | pass |
   | 19 | Q-modechangemsg-01 | C001-T-007 (text) | none | pass |
   | 19 | Q-ruleparens-01 | C001-T-129 | none | pass |
   | 20 | Q-callbackrows-02 (D-006) | C001-T-046 | none | pass |
   | 20 | Q-diagserde-01 | recorded with C001-T-125 | none | pass |
   | 21 | Q-clistarrule-01 | C001-T-078, C001-T-087; C001-ADR-007 amendment | parse step of `oxigent-cli` (not built yet) | pass |
   | 22 | Q-websearcherr-01 | C001-T-131 | `oxigent-tools/src/web_search.rs` | pass |
   | 23 | Q-askrulesuggest-01 | C001-T-130 | `permission/engine.rs` › `Inner::suggestions` | pass |
   | 23 | Q-bashredirsuggest-01 (D-012) | none, by P-01's choice | none now | visible; its closure is in CR-23 |
   | — | D-011 (fixed in `f254486`), critic CR-48 | C001-T-046 | comment of `lock_with_retry` | pass |
   | — | Hand-off §5 (D-004, test locations, `rcgen`) | C001-T-028, C001-T-030, C001-T-064, C001-T-065, C001-T-066, C001-T-123 | none | pass; `rcgen` in CR-27 |

2. **Each new or moved scenario runs in a task whose closure has its parts.**
   - C001-T-125: C001-TS-01033, C001-TS-01110 and C001-TS-01111 need the protocol types and the
     schema harness, which it has through C001-T-006 and C001-T-008. Pass.
   - C001-T-126: C001-TS-02099 needs the table and the harness. Pass, but the harness reads the old
     schema copy (CR-22).
   - C001-T-127: C001-TS-02095 and C001-TS-02096 need `query()` over `mock-api`, which it has through
     C001-T-116 and C001-T-028. Pass.
   - C001-T-128: C001-TS-02097 and C001-TS-02098 run at session level (rule 1 of `60-test-plan.md`
     §8) with the usage tests of C001-T-118. Pass.
   - C001-T-129: C001-TS-0729, C001-TS-0734 and C001-TS-07503 need the options builder, the layers,
     the engine, the callback and the Bash analysis, all in the closure of C001-T-119. Pass.
   - C001-T-130: C001-TS-07504, C001-TS-07505 and C001-TS-07507 need the session updates of
     C001-T-046 and the protected paths of C001-T-041. Pass.
   - C001-T-131: C001-TS-0687 to C001-TS-0693 and C001-TS-0725 need C001-T-043, C001-T-064,
     C001-T-065, C001-T-123 and the facade, all through C001-T-066. Pass.
   - C001-T-132: C001-TS-01109 passes. For C001-TS-01087, `Client::interrupt` of C001-T-030 is
     outside the closure (CR-25).
     - Running C001-TS-01087 on Linux only, against "on Linux, macOS and Windows" of C001-DOD-001,
       is acceptable here. It is a static check of the public API, `crates/oxigent/src` has no
       platform `cfg`, and C001-TC-001 is treated the same way.
   - C001-T-030 runs C001-TS-01026 and builds the interrupt. Pass.
   - CLI moves: all pass.
     - C001-T-079 (C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261) has the single-turn run,
       the user settings, the built-in tools and, through C001-T-029 → C001-T-079, the max-turns
       limit.
     - C001-T-081 (C001-TS-1259) has the `json` denial list; the deny rule decides before the ask
       outcome.
     - C001-T-087 (C001-TS-1252, C001-TS-1253, C001-TS-1257, C001-TS-1258, C001-TS-1260,
       C001-TS-1263, C001-TS-1335) has the exit codes, the stderr sink, the no-terminal denial of
       C001-T-085 and the project context of C001-T-073.
     - C001-T-078 keeps only usage errors that end before any request.
3. **DAG, milestone order, estimates and critical path: consistent.**
   - TR-11 is acyclic, and no task depends on a later milestone.
   - The estimates and the per-milestone rows match the frontmatter (Checks run).
   - The critical path stays at 39.5 days. The eight new tasks are leaves before C001-T-101, and
     the edges C001-T-029 → C001-T-079, C001-T-073 → C001-T-087 and C001-T-085 → C001-T-087 are off
     the chain (`40-work-breakdown.md:711-729`). The one caveat is the C001-T-132 timing (CR-25).
   - Under serial milestones the calendar grows by the 6 person-days of C001-T-125 to C001-T-132,
     to 182.5 working days (`10-strategy.md:284-286`, C001-RISK-002).
4. **Resumed tasks and the hand-off order before C001-M-05: clear.**
   - `handoff.md:67-85` gives the order: resume C001-T-018, C001-T-030, C001-T-046, C001-T-050 and
     C001-T-051; then do C001-T-125 to C001-T-132 in list order; then close the C001-M-04 gate again,
     tag `v0.1.0-alpha.4.1` and start C001-M-05.
   - Each resumed file states what it resumes against and which code change it carries:
     `T-018-errors-and-diagnostics.md:32` with step 7, `T-030-interrupt-cancel-drop.md:31`,
     `T-046-permission-updates.md:31-32` with step 6, `T-050-key-helper.md:31` and
     `T-051-bash-run-timeouts-output.md:32`.
   - The `report.notes` of each still names its defect.
   - The task records of C001-T-050 and C001-T-051 are in CR-24.
   - `10-strategy.md:98`, `handoff.md:129` and the C001-M-04 row of `60-test-plan.md` §8 name the
     same extensions. The §8 entry of C001-M-05 requires "every new or adjusted scenario of §12".
5. **D-012 is visible to implementers:** in `handoff.md:77-79`, `10-strategy.md:199`,
   `T-130-suggestion-both-path-forms.md:38` and `:64`, and `60-test-plan.md:1341-1342`. Its closure
   is in CR-23.
6. **The rollout of the revision is stated.**
   - The `v0.1.0-alpha.4.1` procedure reuses steps 1 to 5 with the revised exit.
   - The semver ordering claim is correct: `alpha.4` precedes `alpha.4.1` (more identifiers) and
     `alpha.4.1` precedes `alpha.5` (numeric 4 < 5).
   - C001-RB-001 names `v0.1.0-alpha.4.2`.
   - The report text omits Round 23 (CR-26).
7. **The ADR amendments are consistent.**
   - The C001-ADR-001 note records the web search tool version with P-01's verbatim answer and leaves
     the effort placement open for C001-T-014.
   - The C001-ADR-007 amendment matches C001-IF-004 "Rule values" (`10-spec/50-interfaces/oxigent-cli.md:45-57`)
     and the C001-T-078 unit test of `*`, `Web*` and `Web*(x`.
8. **Earlier findings CR-19 to CR-21:** resolved (table above).

### Rubric

The rows apply to the revision set in the frontmatter.

| Rubric | Item | Result |
|---|---|---|
| plan | P1 Every requirement covered by a task | pass: TR-06 457 / 457. Every decision of Rounds 17 to 23 that changes a requirement or a scenario has a building or testing task (brief-specific check 1). D-012 has no task by P-01's choice (CR-23) |
| plan | P2 Each task has targets, verification and done-checks | CR-22 (missing target for the schema copy), CR-24 (wrong target and verification in C001-T-050, missing precondition in C001-T-051), CR-25 (missing dependency in C001-T-132) |
| plan | P3 Dependency graph acyclic, milestones coherent | CR-23 (the C001-M-07 exit cannot be met while D-012 has no slot), CR-25 (missing edge). TR-11 is acyclic, the new edges point forward, the hand-off order is valid, and the estimates and critical path check out |
| plan | P4 Every scenario maps to a planned test | pass: TR-08 968 / 968. Every new or moved scenario has a runner whose closure holds its parts, except the one item of C001-TS-01087 in CR-25 |
| plan | P5 Risks cover the hotspots touched | CR-23 (no risk for D-012). C001-RISK-002, 009, 024 and 025 carry the new tasks and scenarios |
| plan | P6 Rollout and rollback stated | pass with CR-26: the `v0.1.0-alpha.4.1` procedure and C001-RB-001 are stated; the report text omits Round 23 |
| plan | P7 ADRs for every remaining technical decision | CR-27 (`rcgen` without an ADR note). The C001-ADR-001 and C001-ADR-007 amendments pass |
| domain/architecture | D5 Decisions with alternatives recorded | pass: the C001-ADR-007 amendment cites Q-clistarrule-01, whose five candidates and rejected options are in the questions log; the C001-ADR-001 note cites Q-ratifycode-01 and the alternative `web_search_20260209` it checked |
| brief | Rounds 17 to 23 land in tasks, with every implied code change | CR-22 (schema copy), CR-23 (D-012 deferred without closure) |
| brief | New or moved scenarios runnable in their task | pass; CR-25 for one item of C001-TS-01087 |
| brief | DAG, milestone order, estimates, critical path | pass |
| brief | Resumed tasks and hand-off order before C001-M-05 | pass; CR-24 for two task records |
| brief | D-012 visible to implementers | pass for visibility; CR-23 for closure |
| brief | Earlier findings CR-19 to CR-21 | resolved |

The ideation, stories, requirements, NFR, acceptance, DoD and index rubrics judge the ideation and
spec phases; they do not apply to this plan re-review. The spec files of the revision are reviewed
by the 10-spec critic in parallel.

### G3 readiness

- **Blockers:** none.
- **Majors:** fix CR-22 and CR-23 before the re-approval.
  - CR-22 is a plan-only edit: one Targets row and one hand-off sentence.
  - CR-23 needs a risk row and a slot for D-012. The slot depends on P-01's timing (question
    Q-redirfix-01).
- **Minors:** fix CR-24 to CR-27 in the same pass. CR-24 comes first, because C001-T-050 and
  C001-T-051 are among the first tasks resumed.

## Earlier reviews

The earlier reviews of 20-plan are unchanged in git at commit cd6d6a7, the G3 approval of
2026-11-29: `git show cd6d6a7:.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/90-critic-report.md`.
They are:
- the fix verification of 2026-11-29 (CR-19 to CR-21);
- the revision re-review of 2026-11-29 (CR-12 to CR-18);
- the original review (CR-1 to CR-11).

Their statuses are in "Status of the earlier findings" above, and the numbering of this review
continues from them.
