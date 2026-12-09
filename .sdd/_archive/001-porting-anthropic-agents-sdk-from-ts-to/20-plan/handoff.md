---
id: "C001-PLAN-HANDOFF"
artifact: plan/handoff
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Hand-off to the implementer

## Reading order

Paths are relative to `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/` unless they start with `.sdd/`.

1. `.sdd/_constitution/constitution.md`: principles (safe Rust, explicit errors, minimal
   dependencies), quality bar, global DoD, forbidden technologies.
2. `10-spec/00-index.md`, then `10-spec/10-context/` (scope, constraints C001-CON-01 to C001-CON-11)
   and `10-spec/60-architecture/constraints.md` (C001-CON-12 to C001-CON-19).
3. The capability folders `10-spec/20-capabilities/CAP-01-…` to `CAP-12-…`: `requirements.md` and
   `acceptance.md` of the capability your task implements.
4. `10-spec/30-nfr/nfr.md`, `10-spec/50-interfaces/` (the C001-IF documents your task names),
   `10-spec/60-architecture/architecture.md` and `10-spec/70-dod.md`.
5. `20-plan/20-decisions/ADR-001-…` to `ADR-010-…`, C001-ADR-011 (pseudo-terminal backend and
   Windows console control events, from C001-T-103) and C001-ADR-012 (own HTML converter;
   supersedes C001-ADR-005), both written by the architect under C001-T-100: the binding library
   and mechanism choices. For D-057: C001-ADR-013 (`CREATE_NO_WINDOW` through `process-wrap` for
   every Windows start of the runner) and C001-ADR-014 (the console-check helper program
   `tools/console-check/`). For D-052's Windows reader: C001-ADR-015 (the Windows line reader
   built from polled console key events; it supersedes the Windows reader part of C001-ADR-010).
   Then `docs/dependencies.md` (repository root): the verified crate facts and
   the outcome of every "to verify" item.
6. `20-plan/10-strategy.md` (approach, milestones, §4 spec-revision items, §5 outcome rules for the
   "to verify" items), then `20-plan/40-work-breakdown.md` (graph, critical path).
7. The task file you are about to start, in the order of the list below.
8. `20-plan/60-test-plan.md` (test cases per scenario; §8 says which task runs which scenario),
   `20-plan/70-risks.md`, `20-plan/75-rollout.md` (release procedure per milestone) and
   `20-plan/78-observability.md` (evidence per NFR).

## Rules

- **Do not change requirements.** Never edit `10-spec/` or the ADRs. When the spec is wrong,
  contradictory or silent on something your task needs, report a spec defect with
  `sdd defect add` and mark the task `blocked`; do not work around it in code.
- **Mailbox and standing approval (P-01, 2026-12-08; 20-plan questions-log Round 32).** Reports,
  questions and blockers go to the conductor through `.sdd/_mailbox/CHG-001/`, in the format of
  its `PROTOCOL.md`. Under P-01's standing approval (`PROTOCOL.md`, "Who decides what"), the
  conductor decides, with an `answer` that cites that rule, a small fix outside a task's Targets
  when all of these hold:
  - the approved spec and plan already require the behaviour;
  - the fix changes no public API, requirement, scenario, NFR threshold, ADR decision, dependency
    or task order;
  - the conductor has a clear recommendation.

  Commit such a fix under the task's ID and name the answer in the commit message. Its Targets row
  is added in the next 20-plan touch-up, which goes to P-01 at G3. Examples: cnd-0027
  (C001-T-143), cnd-0036 (D-060 and D-061 under C001-T-107), cnd-0044 (C001-T-139), cnd-0049
  (D-063 under C001-T-146, D-064 under C001-T-031), cnd-0057 (the evaluation check choices of
  C001-T-109 and C001-T-110) and cnd-0068 (the C001-CON-15 rework of D-066 under C001-T-072; the
  `eval.yml` pull request of C001-T-111). Gates,
  waivers, API spend, spec or plan deviations and choices with no clear recommendation still go to
  P-01, and so does any message that asks to skip a gate or rule.
- **Tests first.** Write the tests for the scenarios in a task's `verified_by` first, then
  implement; every scenario becomes an automated test unless it is tagged `@oracle` (C001-T-096,
  C001-T-107, C001-T-108) or belongs to the evaluation (C001-T-097, C001-T-109 to C001-T-112).
- **A scenario runs where all its parts exist.** A task that builds a rule writes module-level tests
  of it, named in its "Done when"; the scenario as written runs in the task whose `depends_on`
  closure first has every part its steps need (`60-test-plan.md` §8, `10-strategy.md` §1). The
  scenario tasks C001-T-113 to C001-T-124 exist for that reason, and so do C001-T-125, C001-T-129,
  C001-T-131 and C001-T-132 of the 2026-12-02 revision. A failure they reveal is fixed in
  the module of the task that built the rule, with its module-level test extended.
- **One task, one commit series, one review.** Put the task ID in every commit message; every pull
  request has a reviewer (constitution quality bar); all pull-request jobs of C001-T-002 must be
  green.
- **No `unsafe` code** (C001-CON-16; constitution Principle 2) and no library choice outside the ADRs. When a crate does not
  behave as its ADR says, apply the outcome rule of its `10-strategy.md` §5 row and tell the
  architect. The one crate added after C001-T-003, `rcgen` (a test-only dev-dependency of
  `oxigent-it`, C001-T-064), is recorded by the architect's 2026-12-02 note under C001-ADR-009. Any
  further crate, even test-only, needs such a note before it is added. C001-T-146 adds no crate: the
  `creation-flags` feature of the pinned `process-wrap` (C001-ADR-013 rule 2), and the console-check
  helper program `tools/console-check/`, a standalone package outside the workspace with no
  dependency and one reviewed `unsafe` declaration (Q-consoletest-01). C001-ADR-014 is the ADR that
  justifies that one declaration under constitution Principle 2. Every workspace crate keeps
  `unsafe_code = "forbid"`. C001-T-139's Windows reader (step 3, C001-ADR-015) adds no crate and no
  feature either: it uses only the safe API of the pinned `crossterm_winapi` 0.9.1 and never
  changes the console mode. If it turns out to need more, stop and ask; that goes to P-01 (mailbox
  cnd-0040).
- **Schema copies.** `schemas/v1/` holds byte-identical copies of the `*.schema.json` files of
  `10-spec/50-interfaces/`, and the `metadata` job checks them (C001-T-008). When a spec revision
  changes a schema file, the plan names the task that copies it. For the revision of 2026-12-02 that
  is C001-T-126, which runs first (next rule). For the D-014 revision (`message.schema.json`,
  Q-pingevent-01) it is C001-T-125: its first commit is the copy, and it resumes before C001-T-127.
  For the D-016 to D-018 revision (`transcript-record.schema.json`, whose description changed) it is
  C001-T-067: its first commit after it resumes is the copy.
  The revisions for D-012, D-013 and D-019 to D-037 and for D-038 to D-041 change no schema
  file, so C001-T-133 to C001-T-135 copy none. The revision for the CLI session additions (10-spec
  questions-log Rounds 48 to 51) adds `cli-session-list.schema.json` (C001-IF-016); C001-T-142
  copies it in its step 1. The revised spec is committed (9da6ea8), so the `metadata` job failed
  until the copy landed. Step 1 was committed alone, with C001-T-142's ID, in a85f0ac, after G3
  (eb99d12) and before every other task commit (C001-T-093's a0fad27 and C001-T-096's 45c76b2
  came after it). It is the one exception to the list order for C001-T-142 (critic CR-90):
  C001-T-140 and C001-T-141 were not done then, so C001-T-142 stays `todo` after step 1 and is
  reported `in-progress` only when its step 2 starts, in list order (right after C001-T-141, rule
  "D-055 order and evidence (20-plan questions-log Round 24)"); its `done` report names a85f0ac
  (rule "CLI session additions").
- **Confirmed assumptions.** P-01 confirmed all 26 former `[ASSUMPTION: …]` markers as written
  (Q-assumptions-01, 10-spec questions-log Round 12). Implement each exactly as the spec states. If a
  test, an `@oracle` run or the code shows that one cannot hold, raise a defect against the
  requirement; never decide it differently in code (C001-RISK-017).
- **The spec revision (C001-T-100).** P-01 revised the spec in 10-spec questions-log Rounds 11 to 16:
  `10-strategy.md` §4.1 lists every recorded item and §4.2 every decided sub-case (O-1 to O-3 and the
  questions the revision and its critic fix pass raised), each with its spec references and the task
  that builds it; the task files cite them. A task that depends on C001-T-100, directly or through
  another task (C001-T-011, C001-T-020, C001-T-034, C001-T-039, C001-T-047, C001-T-048, C001-T-052,
  C001-T-060, C001-T-063, C001-T-064, C001-T-083, C001-T-084, C001-T-087, C001-T-115, C001-T-116,
  C001-T-122, C001-T-123), does not start before C001-T-100 is done (G2 and G3 approved again,
  C001-ADR-011 accepted); build it from the revised spec text, never from older wording in an ADR.
  Under serial milestones no C001-M-02 task starts before then either.
- **The spec revision of 2026-12-02 (before C001-M-05).** P-01 revised the spec once more after
  the C001-M-04 tag (10-spec questions-log Rounds 17 to 26 and the critic findings CR-43 to CR-60;
  `10-strategy.md` §4.4 maps each decision to its task). Before any C001-M-05 task starts:
  1. do C001-T-126 first. Its first commit copies the revised `model-table.schema.json` into
     `schemas/v1/` (rule "Schema copies"), so its pull request is the first after the revised spec
     is committed;
  2. resume C001-T-018, C001-T-030, C001-T-046, C001-T-050 and C001-T-051 (each `blocked` on a
     defect the revision answered) against the revised text, finish the code change their files
     now name (C001-T-046 also rewords a comment of `store/atomic.rs` and runs C001-TS-0790 as
     revised by Q-ts0790-01), and report each `done`;
  3. then do C001-T-125 and C001-T-127 to C001-T-132 in the order of the list below. Each takes the
     new or changed scenarios of a done task (moved out of that task's `verified_by`), and
     C001-T-127, C001-T-128, C001-T-130 (both path forms, and no suggestion under an ask rule per
     Q-askrulesuggest-01), C001-T-131 (the WebSearch error-block rule of Q-websearcherr-01) and
     C001-T-132 also carry the code changes the decisions imply. Bash calls with a redirection or
     `tee` target, or with a leading assignment no allow rule can match, stay as built in
     C001-M-04: defects D-012 and D-013 are fixed by C001-T-133 at the end of C001-M-05 (rule
     "Bash analysis defects D-012, D-013 and D-019 to D-041");
  4. close the C001-M-04 gate again (`10-strategy.md` §3) and tag `v0.1.0-alpha.4.1` as
     `75-rollout.md` "C001-M-04 revision pre-release" states, then start C001-M-05 on a new branch
     from `main`.
  Code that the revision ratified or recorded as built is not changed; a scenario of C001-T-125,
  C001-T-129 or C001-T-131 that fails is a defect in the module of the task that built it, except
  the rows of C001-TS-0690 that the WebSearch change of C001-T-131 itself makes pass.
- **Defects D-016, D-017 and D-018 (inside C001-M-05).** C001-T-067 raised them. P-01 answered
  them in 10-spec questions-log Rounds 27 and 28, the critic re-review added CR-61 to CR-75, and
  G2 was approved again on 2026-12-03. `10-strategy.md` §4.4 maps each decision to its task.
  1. Resume C001-T-067 first. Its first commit copies the revised `transcript-record.schema.json`
     (rule "Schema copies"). Then it makes the code changes its file lists in steps 1 to 6:
     - the prompt record before the history;
     - the storage directory resolved first, with a home-resolver seam;
     - a new session's files and lock at the first turn's setup, retried step by step;
     - a file that is no transcript replaced;
     - a cut final line removed before each append;
     - persistence off by default in the CAP-01 test harness (critic CR-68).

     It runs C001-TS-0908 without its compaction part and the new C001-TS-0947 and C001-TS-0948.
     Report it `done`.
  2. Then follow the list below. C001-T-068 builds the lookup and lock rules of the revision.
     C001-T-069 runs C001-TS-0906 (a smoke run in `test`, the 200-run loop in `nfr`), C001-TS-0909 and C001-TS-0946. C001-T-070 writes a fork's copy
     at the setup. C001-T-074 runs the compaction-summary part of C001-TS-0908.
  3. C001-T-070 leaves one point open: a fork that ends before a partial copy is completed. If a
     test or review needs a behaviour for it, raise a defect against C001-IF-010 §1
     (C001-RISK-030).

  D-016 to D-018 close after G2 and G3 are approved again; their closure is part of the C001-M-05
  exit.
- **Bash analysis defects D-012, D-013 and D-019 to D-041 (before C001-M-06).** P-01 chose to fix
  D-012 and D-013 before the CLI milestone (Q-redirfix-01, 20-plan questions-log Round 7;
  Q-bashassignsuggest-01, 10-spec Round 24). Their spec revision (10-spec Rounds 29 to 35) found
  D-019 to D-036 in the Bash analysis and the critic's re-review found D-037 (Q-dupredirect-01,
  Round 37); P-01 scheduled all of them before C001-M-06 too. C001-T-134 raised D-038 to D-041
  against the sections it changes; P-01 answered them in Round 39 (Q-mountparse-01,
  Q-casenesting-01, Q-ts07518rows-01; D-039 is a wording change), and they stay with C001-T-134.
  C001-IF-011 §11 gives each defect its sections and its task; `10-strategy.md` §4.5 maps the
  decisions.
  1. Three tasks, at the end of C001-M-05 after C001-T-076, in this order: C001-T-133 (D-012,
     D-013, D-020, the parenthesis drop), C001-T-134 (D-019, D-021 to D-025, D-027, D-028, D-030,
     D-031, D-032, D-036 to D-041), C001-T-135 (D-026, D-029, D-033, D-034, D-035). None starts
     before the revision is approved (G2 and G3), and each builds only what the revised text
     states. **State on 2026-12-05:**
     - C001-T-133 is done (44b19d0), C001-T-134 is done (1e3b0b2) and C001-T-135 is done
       (377c966), each within its estimate; the overrun rule of C001-RISK-031 was not used.
     - D-012, D-013 and D-019 to D-041 are closed (D-012, D-013 and D-020 with C001-T-133; the
       last of them on 2026-12-05 in 2a54fed). `c001-m-05-sessions` is merged into `main`
       (bb4325e) and `v0.1.0-alpha.5` is tagged, so C001-M-05 is closed and C001-M-06 has
       started. Points 2 to 7 below record the rules these tasks were built under.
  2. Each writes its tests first and records which rows fail on the code as built. C001-T-134 first
     ran the three confirmation runs and the D-037 check of the `>&WORD` forms (its step 1, done;
     D-038 and D-039 came from them), and records their outcomes in its report:
     - D-023 in the real shells: the first `bash` on `PATH` of each leg and `zsh` where present,
       each named by its `--version` line. A form that does not run its substitution is recorded,
       a defect is raised against C001-IF-011 §5 before the fix of D-023, and that shell's test
       records instead of asserting. The two `unset` forms follow D-039, one rule (C001-TC-111):
       on `win-gb` the test asserts that `a=(1); unset 'a[$(…)]'` runs its substitution in Git
       Bash (bash 5.2.26); `unset 'a[$(…)]'` is recorded with the shell's `--version` line on
       every leg, never asserted;
     - D-031 on a 2 MiB stack: one test per nesting kind and form, each in its own process, in
       debug and release builds; the report holds kind and form × build × outcome;
     - on `win-gb`, the session-query output against C001-IF-011 §8 "Git Bash paths without a
       drive" item 3, and whether Git Bash opens `/cygdrive/c/…` as `C:\…`. The output differed
       (D-038) and Git Bash does not open `/cygdrive/c/…` as `C:\…`, so `from_git_bash` keeps the
       drive form only, and the parser follows item 3 as revised in Round 39, not the observed
       output.

     C001-T-135 records that the marker of C001-TS-07533 appears on the code as built.
  3. C001-T-133 builds the words-only text of a subcommand that keeps its leading assignments
     (D-013); C001-T-134 builds every other text (D-019) and keeps C001-T-133's. Some rows of
     C001-TS-07511 and C001-TS-07512 therefore run in C001-T-134's test cases, not in C001-T-133's
     (`60-test-plan.md` §11 item 72).
  4. C001-T-134 and C001-T-135 change the same functions (C001-IF-011 §11 "Shared code"): start
     C001-T-135 from the commit of C001-T-134, never in parallel.
  5. In `bypassPermissions` the built behaviour for unparseable commands and unresolvable targets
     stays (Q-bypassunresolved-01, Round 38): do not change `engine.rs` › `Inner::bash_call`.
  6. A further gap found while building is a new defect (`sdd defect add`), not a silent fix. A
     task that has used its 2 days with test cases still failing follows the overrun rule of
     C001-RISK-031 (P-01 kept C001-T-134 as one task, Q-t134size-01): stop at a commit boundary
     and report the task `blocked` with the remaining test cases named; the planner splits them
     into a follow-up task, a plan revision approved at G3 before the follow-up starts. Until
     then their failing tests stay in the suite marked `#[ignore = "<follow-up task ID>"]`. The
     original task is reported `done` with its `verified_by` reduced to the passing test cases,
     and each defect closes with the task that holds its last failing row.
  7. C001-M-06 starts only when the three tasks are done and the conductor has closed D-012, D-013
     and D-019 to D-041 (`10-strategy.md` §3, exit of C001-M-05; C001-RISK-029). C001-T-085, which
     saves suggestions on "allow always", depends on all three.
- **The CLI rule flags (Q-clistarrule-01, Round 21).** C001-T-078 builds the star check of
  C001-IF-004 "Rule values" (C001-ADR-007 rule 2 as amended); the unattended runs C001-TS-1253,
  C001-TS-1257 and C001-TS-1335 run in C001-T-087, which depends on C001-T-085.
- **CLI flag scenarios that need a real run.** C001-T-078 runs only the usage errors and unit-tests
  the parse step of every flag. The flag scenarios that need a run are written into
  `crates/oxigent-it/tests/cli_args.rs` by the task that first has every part: C001-T-079
  (C001-TS-1250, C001-TS-1251, C001-TS-1256, C001-TS-1261), C001-T-081 (C001-TS-1259) and
  C001-T-087 (C001-TS-1252, C001-TS-1258, C001-TS-1260, C001-TS-1263). C001-TC-079 counts at the
  C001-M-06 gate only with those three tasks done.
- **C001-T-079 scenarios built by later tasks (D-042; Q-t079placement-01, 20-plan questions-log
  Round 8).** Six scenarios left C001-T-079 for the task that first has every part, and each runs
  in `crates/oxigent-it/tests/cli_single_turn.rs`: C001-TS-1203 in C001-T-081, C001-TS-1205 and
  C001-TS-1208 in C001-T-084, C001-TS-1292, C001-TS-1211 and the start-up warning step of
  C001-TS-1306 in C001-T-087. C001-TS-1209 and C001-TS-1210 also run in C001-T-081
  (Q-clidenials-01, Round 10; critic CR-49): their denial-list step needs the `json` result, so
  C001-T-081 adds `json` runs reading `permission_denials` to the tests that C001-T-079 wrote.
  C001-TS-1306 keeps its tool-result step in C001-T-079. Nothing of the stderr sink of
  C001-T-087 is built in C001-T-079. C001-TS-1322 and C001-TS-1323 assert the connector fact
  through the proxy request count (Q-connectorrecords-01). C001-TC-080 counts at the C001-M-06
  gate only with C001-T-081, C001-T-084 and C001-T-087 done, and C001-TC-081 only with
  C001-T-087 done. **State on 2026-12-05:** C001-T-079 is done (c02ac3d), C001-T-080 is done
  (53096e2), and D-042 is closed. C001-T-082 is done (6a9379a).
- **C001-T-081 scenarios built by later tasks (D-043; Q-t081placement-01, 20-plan questions-log
  Round 11).** The rule of D-042 applies to C001-T-081 (C001-TC-083,
  `crates/oxigent-it/tests/cli_json.rs`), as extensions of C001-TC-083 in that file:
  - C001-TS-1216 runs in C001-T-084, which depends on C001-T-081 since this revision;
  - C001-TS-1224 runs in C001-T-085, whose closure reaches the renderer through C001-T-084;
  - the standard-error steps of C001-TS-1215 and C001-TS-1223, and the exit-status step `<F>` of
    C001-TS-1215 (Q-ts1215exit-01, 20-plan questions-log Round 12), run in C001-T-087. Only their
    standard-output steps stay in C001-T-081 and pass.

  The line-based run of the C001-NFR-011 method is C001-TS-1216 (C001-T-084). The interrupted-turn
  run is added by C001-T-088. C001-TC-083 and C001-DOD-026 count at the C001-M-06 gate only with
  C001-T-081, C001-T-084, C001-T-085, C001-T-087 and C001-T-088 done. **State on 2026-12-05:**
  C001-T-081 is done as built (e48a65e, CI 47515371811 green), and D-043 is closed. Commit e48a65e also changed the compaction order in the module of
  C001-T-074 (Q-compactorder-01, 10-spec questions-log Round 40). That change is kept and is named
  in the alpha.6 CHANGELOG (`75-rollout.md`, "C001-M-06 pre-release").
- **Restore sequence on Windows (D-044; Q-ts1331windows-01 and Q-restorewindows-01, 10-spec
  questions-log Rounds 40 and 41; G2 approved again in 6a38655).** ConPTY interprets the restore
  sequence written to a terminal standard error instead of passing its bytes on. So C001-TS-1326
  to C001-TS-1331 and C001-TS-1333 are `@unix` and their tests are gated with `#[cfg(unix)]`.
  On Windows, checks (4) and (5) of the note under C001-TS-1332 cover C001-REQ-1248
  (C001-DOD-037). They are `#[cfg(windows)]` unit tests beside the code of each write point, with
  names that start with `win_restore_`, and they run in `win-gb`:
  - checks (1) to (4) and the exit-0 part of check (5): C001-T-083;
  - return to the input prompt: C001-T-084;
  - approval prompt: C001-T-106;
  - trust prompt: C001-T-086;
  - exit with `<F>` and with 3: C001-T-087 (status 3 added to check (5) by the D-045 spec
    revision; C001-T-087 builds the exit-code mapping that has it);
  - exit with 130 and with 143: C001-T-088.

  C001-DOD-037 has its evidence only when all six tasks are done. The runs that read standard
  output with a terminal use the `pty` capture mode of C001-T-083 (standard input and standard
  error on the pseudo-terminal, standard output captured apart, on the three platforms; critic
  CR-53): C001-TS-1205, C001-TS-1208 and C001-TS-1216 (C001-T-084), C001-TS-1224 (C001-T-085),
  C001-TS-1258 and C001-TS-1321 (C001-T-087; C001-TS-1321 on Linux and macOS only, `@unix`,
  critic CR-56), the interrupted JSON-lines run (C001-T-088), and for the CLI session additions
  (critic CR-92) C001-TS-1337, C001-TS-1363 and C001-TS-1365 (C001-T-142), C001-TS-1345, rows 1
  and 2 of C001-TS-1354 and C001-TS-1355 (C001-T-143) and every terminal run of C001-T-144 that
  reads standard output. The two mixed modes that C001-T-143 adds (standard error captured to a
  file; standard input a pipe) also capture standard output apart: rows 3 and 4 of C001-TS-1354
  (C001-T-143), C001-TS-1373 and C001-TS-1381 (C001-T-144). **State on
  2026-12-05:** C001-T-083 is done (a2a3d48, CI 47557241085 green) with its ConPTY probe recorded,
  and D-044 is closed. Probe part (a) passed, so the runs above follow their wording; part (b)
  raised D-045 (next rule). The architect may record the ConPTY fact under C001-ADR-011
  "Consequences"; no task waits for that note.
- **Escaping on Windows (D-045; Q-ctrlwindows-01 and Q-continuet084-01, 10-spec questions-log
  Round 42; G2 approved again in cabdf92).** ConPTY adds raw U+001B and U+0007 of its own to every
  Windows terminal transcript (probe part (b) of C001-T-083). So C001-TS-1301, C001-TS-1302,
  C001-TS-1320 and C001-TS-1321 are `@unix` as whole scenarios, and their tests are gated with
  `#[cfg(unix)]` by the tasks that write them in `crates/oxigent-it/tests/cli_escape.rs`:
  C001-TS-1301 and C001-TS-1302 in C001-T-106, C001-TS-1320 and C001-TS-1321 in C001-T-087
  (C001-TS-1303 in C001-T-086 was `@unix` already). C001-TS-1302 runs as a handler unit test
  instead since D-050 (rule "Handler tests of D-050"). The usage-error test that C001-T-082 wrote
  there stays on the three platforms. On Windows, the escaping check of the note under
  C001-TS-1321 covers C001-REQ-1242 (C001-DOD-037): `#[cfg(windows)]` unit tests beside each
  writer, with names that start with `win_escape_`, run in `win-gb`; a fresh run per input,
  standard error a writer capture, the terminal check of standard error injected as a terminal:
  - the nine C001-TS-1301 rows, the C001-TS-1302 tool name and the C001-TS-1318 update line,
    through the permission handler: C001-T-106;
  - the C001-TS-1303 folder path, through the trust handler: C001-T-086;
  - the C001-TS-1320 key name and the C001-TS-1321 error message, through the diagnostics sink:
    C001-T-087.

  On the Unix pty, the C001-TS-1301 test removes each U+000D that directly precedes a line feed
  before it counts raw characters (critic CR-108; C001-T-106 step 1). **Order:** C001-T-084 and
  C001-T-085 proceed now (Q-continuet084-01); neither holds the four scenarios. C001-T-106,
  C001-T-086 and C001-T-087 start only after this plan revision is approved (G3). The conductor
  closes D-045 when C001-T-086, C001-T-087 and C001-T-106 are done with these checks (critic
  CR-57).
- **Placement sweep (D-046; Q-d046sweep-01 and Q-errreport084-01, Round 13; Q-connectorrecords-02
  and Q-t086edge-01, Round 15; D-047 and D-048, 10-spec questions-log Round 43).** The rule of D-042
  was checked against every open task (critic CR-59 to CR-67); `60-test-plan.md` records the
  requirements that each test row's steps use (Q-needscolumn-01, Round 14). The changes:
  - C001-TS-1310 and C001-TS-1324 move from C001-T-084 to C001-T-106, the approval rows of
    C001-TS-1314 to C001-T-085 and its trust row to C001-T-086, all in `cli_conversation.rs` as
    extensions of C001-TC-086; C001-T-106 re-runs the "no approval prompt" step of C001-TS-1294;
  - C001-T-085 step 1 builds the prompt preamble with the ERR-CLI-009 notice; C001-T-086 reuses it;
  - C001-T-086 depends on C001-T-087 for the warning sink, so C001-T-087 comes first in the list
    below;
  - C001-TS-1289 expects 130 and stays in C001-T-088 (D-047); with C001-TS-1280 and C001-TS-1291
    it runs with the permission-mode flag "bypassPermissions" and the bypass opt-in flag (spec
    CR-116); C001-TS-0823 saves local updates only and stays in C001-T-086 (D-048);
  - C001-T-106 re-runs C001-TS-1294 once with its allow rule (no approval prompt) and once as a
    control without it (the prompt appears; critic CR-72);
  - "no connection" of the CLI binary (C001-TS-1236 in C001-T-085, C001-TS-1249 in C001-T-086, the
    CLI variant of C001-T-092) is the accepted-connection count of a local recording server that
    the test-connector table routes the host to, 0 expected;
  - C001-T-084 builds the ERR-CLI-006 report of a failed turn; C001-T-087 reuses it.

  **State on 2026-12-06:** b87b7a5 (report fcefbc1) built steps 1, 2 and 4 to 7 of C001-T-084
  with its 14 entries passing. Its step 3 (the queue hook and the prompt-answer bypass,
  C001-REQ-1245) is not built (critic CR-68), so C001-T-084 stays open until step 3 is built in
  `input.rs` and `conversation.rs` and its `queue_hook_` and `answer_bypass_` module tests pass
  on Linux, macOS and Windows (Q-t084step3-01, Round 16). C001-T-085, C001-T-086, C001-T-088 and
  C001-T-106 wait for it. The conductor closes D-046 when C001-T-084 is done. The conductor
  closes D-047 when C001-TS-1289 passes in C001-T-088, and D-048 when C001-TS-0823 passes in
  C001-T-086.
- **Scenario sweep 2026-12-06.** The plan-owned findings of
  `.sdd/_notes/chg001-scenario-sweep-2026-12-06.md` and the 20-plan items of the spec G2 of
  065fd8e are in the task files they name: C001-T-086, C001-T-089 to C001-T-098, C001-T-101,
  C001-T-106 to C001-T-112, C001-T-136 and C001-T-137 (C001-T-099 has none). Read the "Scenario
  sweep" notes or the sweep rows (`SW-…`) of your task. Four points cut across tasks:
  - every C001-M-07 real-API run estimates its cost before each dispatch and stops at one shared
    $80 ceiling, with a partial report (C001-T-096; 20-plan questions-log Round 17);
  - C001-T-136 fixes the turn-start proxy merge on Windows, a code fault found during the sweep. Do
    it after C001-T-088, before the C001-M-06 gate;
  - C001-T-137 builds the two harness rules of the revised CAP-12 test setup (canonical `<home>`,
    end_turn "OK" after a run's script) in `crates/oxigent-it/src/cli/` and brings the done tests of
    the 14 revised CAP-12 scenarios to their revised wording (Q-sweepcli-01, 20-plan questions-log
    Round 18; plan critic CR-74). Do it after C001-T-136; only C001-T-138 follows it in C001-M-06
    (rules "Real-API test names (D-051)" and "NFR loop test names (Q-slownfr-01)"); done tasks keep their reports;
  - C001-T-096 is now L.
- **Handler tests of D-050 (Q-d050-01, 20-plan questions-log Round 18, "Accept as built").**
  `oxigent-cli` has no library target, so `oxigent-it` cannot call its prompt handlers.
  C001-TS-1302 (C001-T-106) and C001-TS-1328 (C001-T-086) therefore run as `#[cfg(unix)]` unit
  tests of each handler, `handler_ts_1302_…` in `crates/oxigent-cli/src/prompts/permission.rs` and
  `handler_ts_1328_…` in `crates/oxigent-cli/src/prompts/trust.rs`. A writer capture stands in for
  the pseudo-terminal, whose output processing only adds U+000D before each line feed. They are
  built (e3479ed, 2902cf3); no code changes. **Closing rule:** the conductor closes D-050 when
  C001-T-086 and C001-T-106 are both done.
- **Real-API test names (D-051; Q-d051-01, 20-plan questions-log Round 19).** Every test that
  calls the real Messages API, directly or through a gateway or a Claude Code run that forwards to
  it, has a name that starts with `real_api_`, wherever it lives in the workspace, and no other
  test has `real_api_` anywhere in its name (module path included): mock and canned-response tests
  do not use it. The `slow-tests` job runs
  `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop`
  (C001-T-138), and `--skip` matches any part of a test's name, so the job never runs a real-API
  test, never needs the key, and drops no other test. The tests of
  `crates/oxigent-it/tests/real_api_smoke.rs` (C001-T-105, C001-T-065) are already named so. The
  rule binds every real-API test that C001-M-07 adds: C001-T-096, C001-T-097 and C001-T-107 to
  C001-T-112 name it in their "Done when". A test that runs with a dummy key against the mock
  server or the gateway's canned-response mode calls no real API: it does not take the prefix, and
  its name holds no `real_api_`. **Order:** C001-T-138 comes after C001-T-137 and after rollout
  steps 2 and 3 of C001-M-06 (0fcc8bc), and before the step 1 check, the merge of the C001-M-06
  pull request (#11) and the tag `v0.1.0-alpha.6` (`75-rollout.md`, "C001-M-06 pre-release").
  **Closing rule:** the conductor closes D-051 when C001-T-138 is done.
- **NFR loop test names (Q-slownfr-01, 20-plan questions-log Round 20).** Every
  `#[ignore = "nfr"]` timing-loop test has a name that contains `nfr_loop`, wherever it lives in the
  workspace, and no other test has `nfr_loop` anywhere in its name (smoke runs and `@slow` tests
  included). The loops are timed for release builds; their evidence run is the `nfr` job of
  `ci.yml`, never the debug build of `slow-tests`, which runs
  `cargo test --workspace --no-fail-fast -- --ignored --skip real_api_ --skip nfr_loop`
  (C001-T-138). C001-T-138 renames the one loop built so far, the 200-run loop of C001-TS-0906 in
  `crates/oxigent-it/tests/resume.rs`, and changes the `--exact` filter of its `nfr` step to the new
  name. The `nfr002_latency` and `nfr008_kill` steps of `ci.yml` select by test file: today they
  print a skip notice while their file is missing and otherwise run
  `cargo test --release -p oxigent-it --test <file>` without `--ignored`; from C001-T-090 and
  C001-T-093 on they run with `-- --ignored`. Either way a loop name does not change what they
  run. The rule binds the loops that C001-M-07 adds: C001-T-090
  and C001-T-093 name it in their Targets and "Done when". Any later task that adds an
  `#[ignore = "nfr"]` test follows it, and an `nfr` step that selects a loop by name uses the loop's
  full name.
- **CLI session additions (10-spec questions-log Rounds 48 to 51; 20-plan questions-log Round
  21).** After a manual try of the alpha.6 CLI, P-01 added three things to CHG-001
  (Q-cliplacement-01, "Revise CHG-001 now"): the resume display, the `--list-sessions` flag and
  the `session <id>` line at the end of a conversation, on two new public SDK functions,
  `list_sessions` and `recent_exchanges` (Q-sessionhelpers-01). Five C001-M-07 tasks build them,
  before C001-T-139 step 4 (rule "D-055 order and evidence (20-plan questions-log Round 24)") and
  before the oracle drivers, the evaluation, C001-T-098 and C001-T-099, which cover them:
  1. C001-T-140 (the two functions: content, order, the listing's warning, the lookup failures of
     `recent_exchanges`; C001-TC-117, C001-TC-118) and C001-T-141 (reads-only guarantees and the
     two start checks; C001-TC-119). CAP-09 defines 28 scenarios for the two functions, above the
     split threshold of 24 (`10-strategy.md` §6), hence two tasks. C001-T-140 also builds the
     transcript-writing helper of `oxigent-it` (`session-files`) that the other tasks reuse;
  2. C001-T-142 (listing), C001-T-143 (resume display), C001-T-144 (session line), in this order;
     C001-T-144 depends on C001-T-142 for the listing row of C001-TS-1377, on C001-T-143 for the
     `pty` mixed modes and the `mock-api` hold step that C001-T-143 builds, and on C001-T-140 for
     the read-back check of a new session (Q-cliexitid-03, 10-spec questions-log Round 52: the line
     is written for a new session only when `recent_exchanges(&options, &id, 0)` succeeds). The
     three no longer depend on C001-T-139 (Q-d055-01). Their scenarios run in the pseudo-terminal
     harness on Windows. They rely on C001-T-139 step 1 (built in a48f47a, its Linux and macOS
     evidence due in run R) for the hang reports and `--no-fail-fast`, and on its Windows CLI job,
     which runs their `cli_*` tests on Windows while D-052 is open. C001-T-139's Windows CLI job and
     its steps 2 and 3 come before C001-T-140, and its step 4 follows C001-T-144 (rules "D-055
     order and evidence (20-plan questions-log Round 24)" and "D-052 recurrence and the Windows CLI
     job (20-plan questions-log Rounds 26 to 29)"). The `--list-sessions` route of
     C001-T-142 branches off before `main` reads standard input (task file, "Listing route");
  3. **Schema copy first (done):** C001-T-142 step 1 copied `cli-session-list.schema.json` into
     `schemas/v1/` in a85f0ac, committed alone with the task ID as the first task commit after G3
     (rule "Schema copies"). C001-T-142 stays `todo` after that commit; the rest of it, from step 2
     on, follows in list order and is reported `in-progress` then;
  4. **Test seams the scenarios leave to the plan:** the resume-display capture (C001-TS-1339,
     C001-TS-1351 to C001-TS-1353), C001-TS-1371 and C001-TS-1383 run as `#[cfg(test)]` unit tests
     of the CLI's `resume.rs`, `sessions.rs` and `conversation.rs` (`conversation_end_` tests on a
     session double), as the handler tests of D-050 do; their task files state the seam.
     C001-TS-0974 runs as a unit test of the facade's reading code through a home-resolver seam,
     as C001-TS-0948 does;
  5. **Windows and Linux:** C001-TS-1338, C001-TS-1343, C001-TS-1344, C001-TS-1349, C001-TS-1350,
     C001-TS-1374 and C001-TS-1380 are `@unix`. The Windows check of C001-TS-1374 (C001-DOD-038)
     is a set of `#[cfg(windows)]` unit tests named `win_restore_…` in `win-gb`, as in rule D-044,
     built by C001-T-144; C001-TS-1339 is the Windows check of C001-TS-1338, and rows 2 to 9 of the
     C001-TS-1351 capture are that of the four exact-line scenarios (critic CR-128). C001-TS-0977
     (C001-T-141) and C001-TS-1382 (C001-T-142) are `@linux`: an inotify watch through the
     `inotify` feature of the pinned `nix`, a Linux-only dev-dependency of `oxigent-it`; no crate is
     added (rule "No `unsafe` code").

  The test cases of the new scenarios are in `60-test-plan.md` (test designer); where it gives a
  test file other than the one a task file names, the test plan wins.
- **Defects D-052, D-053 and D-054 (20-plan questions-log Round 21; 10-spec questions-log Round
  49), with D-057 to D-059 (10-spec questions-log Rounds 53 to 55; 20-plan questions-log Round
  30), and D-060 to D-064 (2026-12-08).** **State on 2026-12-09:** D-053 (C001-T-093 done,
  60e7d62), D-058 (C001-T-142 done, 6f5a6e7; Q-d058-01) and D-059 (ed8c677) were closed on
  2026-12-07. D-060 to D-064 were closed on 2026-12-08. D-052 and D-057 were closed on
  2026-12-09, when C001-T-139 was done (bullet D-052). Of these, no defect is open; D-065 and
  D-066, raised later on 2026-12-09, are open (rule "Defects D-065 and D-066, observations O1 and
  O2, and the evaluation").
  - **D-063 and D-064** (closed 2026-12-08): two test faults found by the closing count of
    C001-T-139 (mailbox impl-0055), decided under the standing approval (mailbox cnd-0049; rule
    "Mailbox and standing approval"). D-063: the tree check of C001-TS-0572 in `console_off.rs`
    matches process ID and creation time, so a recycled process ID is no failure (a65c371, a
    Targets row of C001-T-146). D-064: `store_two_concurrent_writers_end_with_one_complete_file`
    reads until both writers end and needs at least one successful read (c32a32a, a Targets row
    of C001-T-031). Both tasks stay done.
  - **D-060 and D-061** (closed 2026-12-08): two differences from C001-REQ-0453 and C001-REQ-0232
    found by oracle run 48021133127. The conductor had them fixed under C001-T-107 by the standing
    approval (mailbox cnd-0036; rule "Mailbox and standing approval") in bd23fde, 3d08775 and
    e707eae, each with a regression test; `ci` 48032350356 on e707eae was all green. The three
    commits are `modify` rows of the Targets of C001-T-107, which stays done.
  - **D-062** (closed 2026-12-08; P-01's ruling "Use a priced model (Recommended)", mailbox cnd-0038; spec G2
    approved 2026-12-08, a0dcb76): C001-TS-0816 now names "claude-haiku-5-5". C001-T-034 takes one
    test-only commit under its own ID that names D-062: the TS-0816 test of
    `crates/oxigent/tests/settings_merge.rs` uses that model and drops the `model.price_missing`
    filter of e707eae (C001-T-034, Intent "D-062 follow-up" and Targets). **Closing rule:** the
    conductor closes D-062 on that commit with a `ci` run whose blocking legs are green (mailbox
    cnd-0045). The commit changes `crates/`, so it must not land between a count commit of
    C001-T-139 and its restoring commit, or during its counted runs (rule "D-052 recurrence and
    the Windows CLI job", point 2, "Freeze").
  - **D-057** (P-01's ruling "Fix in repo: revise spec", mailbox cnd-0014; Q-winconsole-01,
    Q-winconsole-02, Q-helperinterrupt-01, Q-consoletest-01): the cause of D-052 that C001-T-139's
    steps 2 and 3 named, fixed in the repository, not an outside-cause outcome. C001-T-145 makes an
    interrupt or cancel end a key-helper run with its process tree; C001-T-146 starts every Git
    Bash of the runtime off the runtime's console (C001-ADR-013) and builds the console checks
    with the helper program of C001-ADR-014. Both come after C001-T-144 and before C001-T-139 in
    the list. C001-T-139 then runs its closing count and step 4 (rule "D-052 recurrence and the
    Windows CLI job", points 2, 5 and 6). **Closing rule:** the conductor closes D-057 together
    with D-052 when C001-T-139 is done (same rule, "Closing rule").
  - **D-059** (Q-d059-01, 20-plan questions-log Round 30, "Fix under T-143"): the `session.cwd_restored`
    text of `crates/oxigent/src/start.rs` (built by C001-T-069) becomes the ERR-DIAG-015 text of
    errors.md, under C001-T-143's ID with D-059 named (its Targets). **Closing rule:** the conductor
    closes D-059 on that commit with a `ci` run whose blocking legs are green.
  - **D-058** (Q-d058-01, 10-spec questions-log Round 55): closed 2026-12-07; no plan change beyond
    C001-T-142's test row (6f5a6e7).
  - **D-053** (Q-d053-01, "Extend C001-T-093"; closed 2026-12-07): C001-T-093 resumes with
    `crates/oxigent-tools/src/bash/output.rs` › `bounded` in its Targets: the Bash spill file is
    written through `private_file_options`, as `SpillDir::write` does. Its failing
    `nfr007_modes` check (22a7c32, CI 47700308703) is the test-first evidence; the fix is a0fad27.
    Its `done` evidence follows rule "D-055 order and evidence (20-plan questions-log Round 24)".
    **Closing rule:** the conductor closes D-053 when C001-T-093 is done.
  - **D-052** (Q-d052-01, "Investigation task"; Q-cievidence-01, Round 22, "10 runs"; closed
    with D-057 on 2026-12-09: C001-T-139 done on d9de1a5, counted runs `ci` 48149211267 / 1 to
    10 with run 10's `deny` leg waived by P-01, Q-countedyank-01, and the lock fix 55881ad green
    in `ci` 48185019326; C001-T-139, Intent, "Outcome"): C001-T-139 makes a hanging CLI test leave a report on every timeout path (transcript, process
    state, harness actions, mock requests), adds `--no-fail-fast` to both Windows test steps of
    `ci.yml` (step 1, built in a48f47a), finds and fixes the cause, and needs 10 counted runs in a
    row on its counted-run commit that count under the counted-run rule (rule "D-052 recurrence
    and the Windows CLI job", point 4). The cause is D-057 (bullet above), so the 10 counted runs
    follow the closing count of 100 Windows jobs of the full test step under CPU load
    (Q-winconsole-02, Q-d057count-01). Since 2026-12-08 a further cause candidate is named: the
    CLI's own Windows console read (Q-d052fix-01). C001-T-139 fixes it in its step 3 (C001-ADR-015; same rule, point 2,
    bullet "The Windows reader"), before the closing count. Since the hang recurred on main's
    code (Round 26), its order, the Windows CLI job, the evidence while that job exists, the ways
    the task ends and the closing rule are in rule "D-052 recurrence and the Windows CLI job
    (20-plan questions-log Rounds 26 to 29)" below.
  - **C001-T-096 and C001-T-139 (critic CR-90):** C001-T-096 is started. Commit edd6dfe built the
    runner, the spend ceiling and ledger, the gateway's forwarding and canned-response modes, the
    approval probe, the Grep golden comparison and the `oracle` workflow, and 5edbe6c the D-054
    rewrite mode, the runner checks and the capped driver of C001-TS-01015; its task file has a
    state note. What remains is the operator runs, by the CI route of Q-oracleroute-01 (20-plan
    questions-log Round 24): P-01 adds the repository secret `ANTHROPIC_API_KEY`, `oracle.yml`
    reaches `main` through a pull request that carries only that file, and the implementer
    dispatches the workflow on the milestone branch (task file, "Oracle route"). They use the real
    API, not the Windows test step, so C001-T-096 does not wait for C001-T-139 or the session
    tasks: its operator runs and the commits that record them may come before or after C001-T-140
    to C001-T-144 and C001-T-139, but none of its commits lands on the branch while the closing
    count or the counted runs of C001-T-139 are under way, that is from its count commit to its
    10th counted run (C001-T-139, "Closing count", "Commits during the count"; critic CR-114). Its
    `done` report names, by run ID, the first `ci` run after
    its last commit in which every leg is green (every blocking leg; rule "D-052 recurrence and the
    Windows CLI job", point 4); no such run comes before C001-T-142 lands (rule "D-055 order and
    evidence"), so it is reported `done` no earlier than that (critic CR-101). Its place in the list below, after C001-T-139 and C001-T-095, is not a wait; it stays
    before C001-T-107 and C001-T-108, which depend on it.
  - **D-054** (10-spec Q-d054-01, "Gateway caps it"): C001-T-096 adds a rewrite mode to the
    recording gateway that sets `max_tokens` to the driver's cap in every model request of both
    sides, and the driver of C001-TS-01015 sets 16. In that mode the gateway also removes the
    `thinking` parameter on both sides, and a side whose prompt request (the request whose last
    user message is the scenario's prompt) gets no `max_tokens` response is "precondition not
    reached" (10-spec Q-d054-02, Round 52, "Gateway drops thinking"; critic CR-130, CR-93). A
    model request forwarded without the cap or with `thinking` is a harness failure: the run stops,
    no outcome is recorded, and the fault is fixed before the driver runs again. **Closing rule:**
    the conductor closes D-054 when that driver has run with the cap and its outcome is recorded;
    a run that stopped on a harness failure does not count.
- **D-055 order and evidence (20-plan questions-log Round 24).** Spec G2 9da6ea8 changed the
  C001-IF-004 synopsis (`--list-sessions`) and the signature sheet. Since then the help test
  `crates/oxigent-cli/tests/args.rs` › `help_text_matches_the_synopsis_of_c001_if_004` is red on
  every test leg until C001-T-142 lands, and the `doc` job is red until C001-T-140 lands; on Linux
  and macOS cargo stops at `args.rs`, so `oxigent-it` never runs there. C001-T-139 step 4 needed
  green Windows legs before C001-T-142 could start: D-055. P-01 decided (Round 24; the early
  commits of C001-T-139 and the closing rule in Round 25):
  1. **Order (Q-d055-01, option A):** C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144,
     then C001-T-139 step 4 (the list below). Since Rounds 26 and 27, C001-T-139's Windows CLI job
     and its steps 2 and 3 come first, before C001-T-140 (rule "D-052 recurrence and the Windows
     CLI job", point 2). C001-T-142, C001-T-143 and C001-T-144 do not depend on C001-T-139. They
     rely on its step 1 (built in a48f47a, green on Windows) for the hang reports and
     `--no-fail-fast`, and on its Windows CLI job. **Run R** is the first `ci` run after C001-T-142
     lands ("lands" as in point 2): the first run in which cargo reaches `oxigent-it` on Linux and
     macOS, so step 1's self-tests and harness changes have no Linux or macOS evidence before it.
     C001-T-139 depends on C001-T-144: its 10 counted runs (N = 10, Q-cievidence-01) run on the
     counted-run commit, which is C001-T-139's restoring commit, made after C001-T-144 is reported
     done, or the head after a reset (C001-T-139, "Counted runs"). Any commit on the branch before
     the 10th counted run restarts the count on the new head. The edge C001-T-144 → C001-T-139 of
     `depends_on` binds step 4 and the `done` report only; the two cases below are named
     exceptions to the list order.
     - **Early commits of C001-T-139 (Q-t139early-01, Round 25, "Yes, at once"; critic CR-97,
       CR-98):** C001-T-139 commits under its own ID before C001-T-144 is done, at once, in two
       cases. (a) Its step-1 code fails on Linux or macOS in run R: a self-test of
       `crates/oxigent-it/tests/cli_harness.rs`, or a done CLI test that fails through the harness
       changes of step 1; C001-T-139 fixes that code. (b) A hang recurs on a done task's test;
       C001-T-139 runs its steps 2 and 3 for that hang at once. Case (b) applies since the hang
       recurred on main's code (Q-d052recur-01, Round 26). In both cases its counted runs (step 4)
       still follow C001-T-144 on the counted-run commit.
     - **A hang while C001-T-140 to C001-T-144 run:** follows rule "D-052 recurrence and the
       Windows CLI job", point 4, which also says when a timeout is the task in progress's own
       failure, fixed under that task's ID and not added to D-052 (Q-t139early-01: a test that the
       task "added"; critic CR-106).
     - **State of C001-T-139 (critic CR-102):** as its task file states under "Status":
       `in-progress` for the Windows CLI job and steps 2 and 3; then `blocked`, reason "waits for
       C001-T-144 (step 4)" when the cause is fixed, or with the reason of an outside-cause defect
       or of the stop rule. Since D-057 it is `blocked`, reason "waits for C001-T-146 (D-057 fix)
       and C001-T-144 (step 4)", reset by the implementer when this revision is approved; the first
       job of its closing count moves it to `in-progress`, and its restoring commit, after the
       count holds, is the first counted-run commit. Since 2026-12-08 (mailbox cnd-0039) it is
       `in-progress` for step 3, the Windows reader. C001-T-144 and C001-T-146 are done, so the
       closing count follows the step-3 end commit and the task stays `in-progress`.
  2. **Evidence (Q-d055evidence-01, "First all-green run"):** C001-T-093 (D-053), C001-T-094,
     C001-T-140 and C001-T-141 are each reported `done` in the first `ci` run after C001-T-142
     lands in which every leg is green and their tests passed on Linux and macOS, and on Windows
     where they run there, recorded by run ID in the report. "Every leg" means every blocking leg
     while D-052 is open: every job of `ci` except `test-windows-cli` (rule "D-052 recurrence and
     the Windows CLI job", point 4). While D-052 is open, a green rerun attempt of a run whose
     blocking leg hung counts as that run, recorded as "run ID / attempt" (same rule, point 4,
     "A hang in a blocking leg"). No dedicated run is needed. "Lands"
     means that the last commit of C001-T-142 is on the branch; a run on an earlier commit does not
     count. A test of one of these tasks that fails in that run, a timeout included, is fixed under
     that task's ID, and its `done` report waits for the next all-green run. C001-T-093 and
     C001-T-094 leave `blocked` for the list order below, before C001-T-140 (critic CR-112):
     - C001-T-094's code is committed (d12eb1d), and its Done-when items are unchanged.
     - C001-T-093's D-053 code is committed (22a7c32, a0fad27). One commit remains, its step 5:
       the condition `if: ${{ !cancelled() }}` on the `nfr008_kill` and `ts_0906` steps of the
       `nfr` job (rule "D-052 recurrence and the Windows CLI job", point 3). It is made at the
       task's place in the list, before C001-T-140 starts, and is the task's last commit.
     - C001-T-093's `done` run is the first all-green run after C001-T-142 lands and after its own
       last commit, as for C001-T-096 ("after its last commit", rule "Defects D-052, D-053 and
       D-054"). Its Done-when gained that condition and the rerun record of a hung `nfr` attempt
       (Q-d052blocking-01, Round 29); its other Done-when items (the `nfr` job's 200-run loop
       among them) are unchanged.
     - Their place before C001-T-140 is not a wait: C001-T-140 starts without their `done`
       reports, which wait for the run of this point (critic CR-99).
  3. **Start before `done` (a consequence of Q-d055-01, option A; critic CR-99):** C001-T-141 may
     start when C001-T-140, and C001-T-142 when C001-T-140 and C001-T-141, have all their commits
     on the branch and their tests pass locally on the implementer's platform and in every CI leg
     that reaches them (the Windows legs while `args.rs` is red), even though their `done` reports
     wait for the run of point 2: that run comes only after C001-T-142 lands, so neither task can
     wait for it. It holds for nothing else: C001-T-143 and C001-T-144 start when the tasks they
     depend on are done. The task files of C001-T-141 and C001-T-142 say so under "Preconditions".
  4. **No waiver:** point 3 lets work start; it is no waiver of a red leg. No task is reported
     `done` on a run with a red blocking leg, C001-T-142 to C001-T-144 included, and no test is
     marked ignored or worked around for D-055.

  **Closing rule:** the conductor closes D-055 when G3 approves this revision (Q-d055close-01,
  20-plan questions-log Round 25, "At this G3 approval"); the evidence then follows points 1 to 4.
- **D-052 recurrence and the Windows CLI job (20-plan questions-log Rounds 26 to 29).** The hang
  of D-052 recurred on main's code, and P-01 decided Q-d052recur-01 (Round 26, option 1, "No, find
  the cause"), Q-d052windows-01 (Round 27, "Targeted: CLI tests apart"), Q-d052order-01 (Round 28,
  "Go on with T-140") and Q-d052blocking-01 (Round 29, "Keep blocking, rerun counts"; critic
  CR-103). Steps 2 and 3 named the cause, D-057, and P-01 ruled an in-repo fix (rule "Defects
  D-052, D-053 and D-054", bullet D-057; Q-winconsole-02 for the closing count). C001-T-139 holds
  the details ("D-057, the cause found", "Windows CLI job", "Closing count", "Counted runs", "Time
  box and stop rule"):
  1. **Evidence and outcome (Q-d052recur-01):** D-052 evidence: PR #13, `ci` run 47769870441
     attempt 1, `test (windows-latest)`, `cli_trust` › C001-TS-0823 timed out after 90 s with no
     output (`crates/oxigent-it/tests/cli_trust.rs:690`), no hang report (main has none); rerun as
     attempt 2. The registry summary of D-052 cannot be amended through the CLI, so this rule and
     C001-T-139 record the run. The "not reproduced" outcome of Q-d052repro-01 (Round 23) is
     dropped and superseded. The 60 isolated loop iterations of the first round gave no hang and
     are not repeated.
  2. **Order:**
     - C001-T-139's first commit is the Windows CLI job (point 3). It cuts CI cost at once, so it
       comes now, before steps 2 and 3, which then run in the new job and in a temporary workflow
       that repeats the full Windows test step from PowerShell, with hang reports (C001-T-139,
       step 2). That workflow runs only on a push to the milestone branch that changes its own
       file, or on a re-run of such a run, because a workflow off the default branch cannot be
       dispatched (route of f4e23e7; critic CR-110).
     - All of this comes before C001-T-140. C001-T-140 starts when step 3 has ended in one of
       three ways: the fix committed; a defect raised for a cause outside the repository; or the
       time box used without a named cause (the stop rule).
     - C001-T-140 does not wait for P-01's decision on a stop or on an outside-cause defect
       (Q-d052order-01, Round 28, "Go on with T-140"). The Windows CLI job keeps a hang of the
       Windows `cli_*` targets out of the blocking legs, and a hang in a blocking leg is rerun by
       hand and its green rerun attempt counts (point 4), so the session tasks still reach their
       all-green runs.
     - Step 4 (the restoring commit and the counted runs) and the `done` report follow C001-T-144
       (edge C001-T-144 → C001-T-139), also when the cause is fixed earlier: Q-d055-01 option A and
       Q-t139early-01 put the counted runs after C001-T-144 (C001-T-139, "Order").
     - **D-057:** steps 2 and 3 ended on 2026-12-07 with D-057, raised under step 5 and ruled an
       in-repo fix by P-01 (cnd-0014). C001-T-140 went on meanwhile (Q-d052order-01). C001-T-145
       and C001-T-146 come after C001-T-144; C001-T-139 resumes after C001-T-146 (edge C001-T-146 →
       C001-T-139) with its closing count: 100 green jobs on `windows-latest`, each running the
       full Windows test step under the CPU load of d052-repro (`cargo test --workspace
       --all-targets --no-fail-fast` with the features of `test`, the default number of test
       threads and the `cli_*` targets of `oxigent-it` included, from `shell: pwsh`;
       Q-d057count-01, 20-plan questions-log Round 31, "Full step, like the repro"; critic
       CR-116), in the temporary count workflow on one count commit: the head on which a push that
       changes `d057-count.yml` starts it (critic CR-114). The 100 jobs come before the restoring
       commit, because Q-winconsole-02 makes them the condition for the `cli_*` targets to leave
       `test-windows-cli`.
       - **Count rule (critic CR-113):** a job counts when it is green, so no test reached its
         harness timeout. A CLI test that reaches its harness timeout resets the count to 0, and so
         does a red job with a failing CLI test unless its hang report or test report shows a cause
         other than unread input. Such a reset is D-052 evidence and sends C001-T-139 back to step
         2, within what remains of its time box, since 2026-12-08 the step-3 box (C001-T-139,
         "Time box and stop rule"). A
         failing console check of C001-TC-124 resets the count too, as a defect of C001-T-146's
         fix, not a return to step 2. Runner faults and cancelled jobs
         neither count nor reset, and neither does a red job in which only other tests fail; its
         cause is named and a product or harness fault gets its defect.
       - **Freeze:** from the count commit to the restoring commit, no commit of any task that
         changes `crates/`, `tools/`, `Cargo.toml`, `Cargo.lock` or `.github/workflows/` lands on
         the branch, C001-T-096 included (bullet "C001-T-096 and C001-T-139"). Such a commit
         resets the count, which restarts on a new count commit pushed after it. The fix of an
         external cause is the exception: the count goes on from where it was on the new count
         commit (point 4, "External cause").
       - A return to step 2 after a reset in the count removes the count workflow in its first
         commit, and the next closing count adds it again (C001-T-139, "Closing count").
     - **The Windows reader (2026-12-08; 20-plan questions-log Rounds 33 and 34, 10-spec
       questions-log Round 56; C001-ADR-015):** C001-T-139 holds the details (Intent, "The Windows
       reader"; "Time box and stop rule"; step 3).
       - The first attempt of the closing count (d057-count 47962695670 / 1) was reset by
         C001-TS-1234, a hang that D-057 does not explain. The return to step 2 and the 8 h box of
         Q-d052stop-02 (05:51Z to 13:51Z) ended with the stop rule. That box gave a reading at
         the lost read: the line-mode console read was not woken by key events waiting in the
         buffer (mailbox impl-0049).
       - Q-d052fix-01 and Q-adr010-01: step 3 rebuilds the CLI's Windows reader under C001-T-139's
         ID. It polls the console input event count about every 10 ms through the pinned
         `crossterm_winapi` and builds the line itself by the key rules of C001-IF-004, "Line
         reading on a Windows console". It keeps echo, Ctrl+Z then Enter, Ctrl+C and the
         discard of C001-T-083. The console's editing extras are dropped and recorded in
         `docs/parity-notes.md`.
       - Q-minttyahead-01: when standard input is no console (mintty), the reader reads ahead, so
         a prompt drops the lines typed during a turn. The line editor also filters DEL and the C1
         range (mailbox cnd-0044).
       - The step-3 box is 2 working days, 16 h, from the first step-3 commit, 2334c95 at 14:20Z
         on 2026-12-08. The reproduction workflow and its diagnostic stay until the step-3 end
         commit removes them. The type-ahead regression test runs on the three platforms and is
         looped under CPU load meanwhile.
       - Then, unchanged: the closing count on a count commit that holds the step-3 end commit,
         the restoring commit and the 10 counted runs. A return to step 2 draws on what remains of
         the step-3 box. When the box ends without the fix committed, the stop rule applies and
         P-01 decides.
  3. **Windows CLI job (Q-d052windows-01):**
     - While D-052 is open, the Windows step of the blocking `test` leg skips only the `cli_*` test
       targets of `oxigent-it`.
     - The non-blocking job `test-windows-cli` (`continue-on-error`) runs them from PowerShell,
       with `--no-fail-fast` and the artifact `cli-hang-report-cli`.
     - No test is marked ignored. Every other test target, the unit tests of `oxigent-cli`
       included, stays in the blocking leg.
     - `test-windows-no-gitbash` is not split: its only test in a `cli_*` binary runs without a
       pseudo-terminal (C001-T-139, "Windows CLI job").
     - **Windows CLI runs outside the `cli_*` targets (Q-d052blocking-01, Round 29):** the CLI
       variants of `crates/oxigent-it/tests/nfr002_latency.rs` (C001-T-090, C001-TC-092) drive the
       binary through ConPTY on Windows but are no `cli_*` target, so they stay blocking: its smoke
       run (`nfr002_smoke_one_run_per_variant`) in the Windows step of `test`, and its 50-run loop
       in the Windows step "nfr002_latency (C001-TC-092, Windows, PowerShell)" of the `nfr` job.
       The split therefore keeps a hang of the Windows `cli_*` targets out of the blocking legs,
       and only that: a hang in these runs, or in a Linux or macOS `cli_*` target in `test`, `msrv`
       or `coverage`, still turns its leg red and follows point 4, "A hang in a blocking leg".
     - In the `nfr` job, the steps `nfr008_kill` and `ts_0906` run even when `nfr002_latency`
       fails (`if: ${{ !cancelled() }}`), so a hang there does not skip the loops of C001-T-093
       and C001-TS-0906. C001-T-093 makes this change (task file, Targets, `nfr008_kill` row); it
       is no part of the split and stays after D-052 closes.
  4. **Evidence while `test-windows-cli` exists:**
     - "All-green run" and run R (rule "D-055 order and evidence", points 1 and 2) mean the
       blocking legs: every job of `ci` except `test-windows-cli`.
     - The Windows evidence of a CLI scenario or test that runs in a `cli_*` target is a green
       attempt of `test-windows-cli` on the same commit, recorded as "run ID / attempt". That
       covers the binary scenarios of C001-T-142 to C001-T-144, the done CLI tests that C001-T-143
       and C001-T-144 bring up to date or that any task re-runs, the self-tests of C001-T-139 step
       1 and the preflight of C001-T-143 in `cli_harness.rs`.
     - C001-TS-1339, the Windows check of C001-TS-1374 (C001-DOD-038), the `conversation_end_` tests
       and `listing_ts_1371` are unit tests of `oxigent-cli`, not `cli_*` targets. Their Windows
       evidence stays in the blocking Windows leg of `test` (`win-gb`).
     - A task's evidence needs a green attempt. A hung attempt is rerun, and the rerun is a new
       attempt on the same commit.
     - Every hung attempt of `test-windows-cli`, and every CLI test that reaches its harness
       timeout in any other job, is recorded as D-052 evidence in C001-T-139's report with its "run
       ID / attempt" and its hang-report artifact. The test is not marked ignored, and the report
       goes to C001-T-139 (task file, "A hang while C001-T-140 to C001-T-144 run").
     - **A hang in a blocking leg (Q-d052blocking-01, Round 29, "Keep blocking, rerun counts"):**
       a hung attempt of a blocking leg is one in which any test reaches its harness timeout: the
       Windows step of `test` (the smoke run of `nfr002_latency` included), the Windows leg of
       `nfr`, or a Linux or macOS `cli_*` target in `test`, `msrv` or `coverage`. It is recorded in
       D-052 as in the bullet above, with its "run ID / attempt" and its hang report (the artifact
       where the job uploads one, otherwise the hang report in the failure message of the job
       log). Then the failed jobs are rerun by hand. When the rerun attempt has every blocking leg
       green, it counts as the all-green run of rule "D-055 order and evidence", point 2, or as
       the `nfr` evidence of the task (C001-T-090, C001-T-093, C001-TS-0906), as for
       `test-windows-cli`. It is recorded as "run ID / attempt"; wherever this plan names such a
       run "by run ID", a counted rerun is named "run ID / attempt".
     - The rerun rule applies to the all-green runs and the `nfr` evidence of the other tasks. It
       does not apply to the counted runs of C001-T-139 (counted-run rule, next bullet), nor to a
       timeout that is the running task's own failure (the bullet after it), which is fixed, not
       rerun.
     - **Counted-run rule** (Q-cievidence-01, "10 clean runs"; critic CR-111): a counted attempt is
       a new `ci` run on the counted-run commit, or a re-run of all its jobs, started after the
       previous attempt ended; a re-run of failed jobs only is never a counted attempt. An attempt
       counts when every job that runs in it is green and no CLI test reaches its harness timeout.
       A CLI test that reaches its harness timeout in any job of a counted attempt, the Linux and
       macOS `cli_*` targets and the `nfr002_latency` smoke run included, resets the count to 0
       and is D-052 evidence. Such a hang shows that the fault reproduced, so it sends C001-T-139
       back to step 2, and its next commit restores the split (critic CR-105). Any other red leg
       also resets the count to 0, except a leg with an external cause (next bullet). The rerun
       rule of Q-d052blocking-01 (Round 29) does not apply to counted runs. The rule as it stood
       before Round 35 is the consistent reading of the existing rules, not a new decision; the
       external-cause exception comes from Q-countedyank-01 with the planner readings (a) to (c)
       of `10-strategy.md` §4.11.
     - **External cause (P-01, Q-countedyank-01, 20-plan questions-log Round 35; planner readings
       (a) to (c), `10-strategy.md` §4.11; C001-T-139, "Counted runs" and "Closing count",
       bullets "External cause"):** a red leg whose cause lies
       outside the repository does not reset the count when every test that ran in the attempt
       passed and no test reached its harness timeout. Examples: a crates.io yank or a new
       advisory in the `deny` job, a runner outage, a network outage of the runner.
       - The implementer classifies the cause as external, with evidence from the job log, and
         reports it to the conductor at once, before the next counted attempt. An unclear case
         (the cause not clearly outside the repository, or not every test clearly green) goes to
         P-01, and no counted attempt starts before the ruling.
       - The attempt is recorded as "run ID / attempt" with its cause and evidence. It does not
         count, does not reset and does not break "in a row": the count stays where it was
         (planner reading (a)).
       - A cause that needs a change in the repository is fixed in a separate commit that changes
         only what the cause needs (for example `Cargo.lock`), with its own green `ci` run. That
         commit becomes the counted-run commit and the count goes on from where it was instead of
         restarting from 0; the count spans both commits. A fix that needs more than
         `Cargo.lock` or a CI setup step goes to P-01 before it is committed (planner reading
         (b)).
       - A failing test, a test that reaches its harness timeout and a hang still reset the count
         to 0. In the closing count, a job red for an external cause with every test passed
         neither counts nor resets, and its fix commit carries the count on (point 2, "Freeze");
         the other closing-count outcomes stay as in C001-T-139, "Count rule" (planner reading
         (c)).
     - **Own failure (Q-t139early-01, Round 25; critic CR-106):** a timeout is the task in
       progress's own failure, fixed under its ID and not added to D-052, when it occurs in a test
       that the task added, or when its hang report points to the task's own changes (for example
       the `pty` mixed modes or the `mock-api` hold step of C001-T-143). A timeout in a test of a
       done task whose change by the running task is an assertion only stays D-052 evidence.
  5. **Restoring:** the `cli_*` targets rejoin the Windows step of `test`, and `test-windows-cli`
     and the count workflow are removed, in C001-T-139's last commit: the restoring commit, made
     after C001-T-144 is reported done, the cause fixed (C001-T-146 done) and the closing count
     held, and before the counted runs. So the 10 counted runs run on the
     restored configuration, with every job green, both Windows legs included (counted-run rule,
     point 4).
     - **Reading (critic CR-105):** Q-d052windows-01 says the CLI tests "rejoin the leg when
       D-052 closes". The plan reads this as "in the restoring commit whose counted runs close
       D-052": the counted runs must run with the `cli_*` targets in the blocking leg, so the
       targets rejoin before the count, and D-052 closes on that count.
     - **A hang during the count:** a CLI test that reaches its harness timeout in any job of a
       counted attempt resets the count and sends C001-T-139 back to step 2 (counted-run rule,
       point 4). Its
       next commit, under its own ID, restores the split (the Windows step of `test` without the
       `cli_*` targets and `test-windows-cli` back, as in its first commit), and the split stays
       until the task is back at step 4 and makes a new restoring commit. The counted runs then
       start again on that commit (C001-T-139, "Counted runs").
  6. **Ways C001-T-139 ends:**
     - done when the cause is named and fixed, with a regression test where the cause allows one,
       followed by the 10 counted runs on the counted-run commit. This is the way for D-057: the
       fix is C001-T-145 and C001-T-146 with the console checks of C001-TC-124. Since 2026-12-08
       the fix also includes the Windows reader of C001-T-139 step 3 with its type-ahead
       regression test (point 2, bullet "The Windows reader"). Then come the closing count, the
       restoring commit and the 10 counted runs;
     - done when a defect names a cause outside the repository and P-01 has ruled how CI treats it
       (whether `test-windows-cli` stays, whether a restore and counted runs follow, how
       C001-DOD-030 is evidenced).
     - **Stop rule** (no way to be done): when its time box ends without a named cause, the task
       stops `blocked` with the hang reports gathered, and P-01 decides the next step.

  **Closing rule** (applied: D-052 and D-057 closed on 2026-12-09; bullet D-052 of rule "Defects
  D-052, D-053 and D-054"): the conductor closes D-052 when C001-T-139 is done: as fixed, or as P-01's
  ruling on the outside-cause defect states. Since D-057, both close together when C001-T-139 is
  done: D-057 as fixed in the repository by C001-T-145 and C001-T-146 and confirmed by the closing
  count, D-052 as fixed by the same commits and the Windows reader of C001-T-139 step 3 with the
  10 counted runs, each resolution naming the commits of C001-T-146 (D-052's also the step-3
  commits of C001-T-139), the count commit and the counted-run commit. A stop, or a stop of
  C001-T-146 under C001-ADR-013 rule 7, leaves both open. A CLI test that reaches its harness
  timeout after D-052 is closed reopens it (`sdd defect reopen`) with its hang report (trigger of
  C001-RISK-021), and P-01 decides the next step, D-057 included.
- **Defects D-065 and D-066, observations O1 and O2, and the evaluation (2026-12-09; 20-plan
  questions-log Rounds 36 to 38; 10-spec questions-log Round 57; spec G2 approved in e4173e5;
  `10-strategy.md` §4.12).** **State on 2026-12-09:** C001-T-109, C001-T-110, C001-T-111,
  C001-T-112 and C001-T-099 are done; D-065 and D-066 are open until this touch-up is approved at
  G3 and their fixes are reported.
  1. **Rulings and where they came from (mailbox cnd-0057 to cnd-0071).**
     - P-01's answers: cnd-0057 (format runs on claude-haiku-5-5, Q-evalformat-01, Round 36),
       cnd-0058 (the API key, not the subscription) and cnd-0059 (the API key's funds), both
       logged under Round 36, cnd-0061 (D-065, Q-ev09-01, Round 37), cnd-0062 (deny rules,
       Q-evcompact-01, Round 37), cnd-0063 (the C001-T-111 run, Q-evalrun-01, Round 38),
       cnd-0065 (D-066, Q-d066-01; AI review records, Q-dodreview-01) and cnd-0066 (O1 and O2,
       Q-dod017obs-01), the last three in 10-spec Round 57.
     - Decided by the conductor under the standing approval (rule "Mailbox and standing
       approval"): cnd-0057 (the check choices of C001-T-109 and C001-T-110, each at least as
       strict as `60-test-plan.md` §9) and cnd-0068 (the C001-CON-15 rework of D-066 under
       C001-T-072, with the first poll of `query()` returning Pending, which P-01 confirms with
       the G3 approval of this touch-up, `10-strategy.md` §4.12; the one-file `eval.yml` pull
       request).
     - Instructions that apply the approved spec and plan: cnd-0060 (the key check), cnd-0064
       (C001-T-112 closed by its own step 1, `done` with the note "no rework needed", not
       dropped), cnd-0067, cnd-0069, cnd-0070 and cnd-0071 (build D-066, O1 and O2 to the
       revised spec).
  2. **Spend and key (cnd-0058 to cnd-0060, cnd-0064).** Every real-API run uses P-01's API key
     only, never P-01's Claude subscription: both workflows set only `ANTHROPIC_API_KEY` from the
     repository secret, Claude Code runs with a temporary home and an empty configuration
     directory, and the runners stop unless Claude Code reports its `apiKeySource` as the API key
     (e5a13b7; C001-T-109, Targets). The key's $105, valid until 2026-12-20, is a funding fact,
     not a new ceiling: the shared ceiling stays $80. The ledger stands at **$2.60 of $80**
     (format runs 1 to 3 $0.5856, the C001-T-111 run $1.8575, earlier runs $0.158). Any further
     real-API spend and any release action (tag, publish) go to P-01 first.
  3. **The evaluation.** C001-T-109 and C001-T-110 are done (06694b3, 3a87f40), each with its
     outcome in its task file. C001-T-111 is done (6203123): eval 48241406090, ratio 100 %, spend
     $1.8575. C001-T-112 is done with the note "no rework needed" (780a507). The `fetch-depth: 0`
     fix of `eval.yml` goes to `main` as a one-file pull request that P-01 merges; the milestone
     branch keeps `main`'s bytes (a257815; C001-T-111, Targets).
  4. **D-065** (on C001-T-109; Q-ev09-01): ev09 asks for the title of https://example.com
     (06694b3), green on both sides in eval 48207305689. `60-test-plan.md` §9 records the ev09
     prompt and the ev13 and ev14 deny rules of Q-evcompact-01 (62daf0b, C001-T-110). **Closing
     rule:** the conductor closes D-065 when this touch-up is approved at G3; the commit and the
     green run are in (cnd-0061, cnd-0063).
  5. **D-066** (on C001-T-072; Q-d066-01): the OS-version lookup goes through the process runner
     as the fourth allowed start of C001-DOD-032 (C001-REQ-1113 to C001-REQ-1115; C001-IF-012 §9
     "Console on Windows", item 7). C001-T-072 holds the rows marked D-066: `cmd /D /C ver`,
     `unknown` for blank output, the first completed lookup reused and a stopped one not kept, the
     async lookup on the caller's runtime with its C001-CON-15 done-check, the lookup seam as a
     non-default feature, C001-TS-1138 to C001-TS-1142 in C001-TC-125, and the CHANGELOG entry
     for the first poll of `query()`. fe20914 is the first commit; the rework follows. C001-T-072
     stays `done` until the implementer reports the fix, as for D-063. **Closing rule:** the
     conductor closes D-066 on the fix commits, a green `ci` run and the approval of this
     touch-up; C001-T-099 then re-runs the C001-DOD-032 review (its Targets row).
  6. **O1 and O2** (Q-dod017obs-01; observations of the C001-DOD-017 review, no defect): the rows
     marked O1 and O2 of C001-T-018 (errors.md "URLs in texts": rule 1 for ERR-CFG-016, the `://`
     rule for other texts, `Debug` of `Options` masked by rule 2, tool output unchanged; a
     secret list that takes the key-helper keys later), and the URL user-info runs of C001-T-091
     (C001-NFR-003). Both tasks stay `done` until the implementer reports these rows.
  7. **Order:** the D-066 rework of C001-T-072, then O1 and O2 under C001-T-018, then the
     C001-T-091 runs, then the C001-DOD-032 re-review of C001-T-099 (cnd-0068). Each commit names
     its task and the defect or observation. C001-T-101 starts only when D-065 and D-066 are
     closed, this touch-up is approved and the conductor says so; P-01 confirms the archive
     preview (cnd-0066).
- **Open spec minors.** The spec critic left minors CR-36 (scenario part) and CR-37 to CR-42 open
  (`10-spec/90-critic-report.md`). C001-T-052, C001-T-122, C001-T-064 and C001-T-123 state the
  reading of C001-IF-012 §9 and §10 they implement; none of them decides a point the spec leaves
  open. A spec fix that changes a reading is raised as a defect against the tests of that task.
- **"To verify" items.** The ADRs were decided without web access. C001-T-003 checked every "to
  verify" item and the pseudo-terminal candidates and recorded the outcomes in `docs/dependencies.md`;
  C001-T-004 adopted brush-parser, C001-T-005 replaced htmd by the own converter on the `html5ever`
  tokenizer, and C001-T-103 recommended `portable-pty` for C001-ADR-011 (`10-strategy.md` §5
  "Outcomes"; P-01 allowed `MIT-0` and accepts crates without `rust-version` that build on the
  MSRV). Later checks named in tasks (for example the mintty terminal check of C001-T-083) are
  recorded in the same file. A failed check applies the outcome rule of its `10-strategy.md` §5 row: the named
  fallback, "stop and raise to P-01" (mark the task `blocked`), or an accepted residual risk with a
  parity note. A failed check without a row: mark the task `blocked` and tell the architect.
- **Windows Ctrl+C in CI.** Every Windows CI step that delivers Ctrl+C starts `cargo test` from
  PowerShell with an explicit `shell: pwsh` (C001-ADR-011 rule 5): the `test` job (C001-T-077),
  the `nfr002_latency` step of the `nfr` job (C001-T-090), and, while D-052 is open, the job
  `test-windows-cli`, the temporary reproduction workflow and the count workflow of C001-T-139. Windows tests that send an interrupt or a
  termination run in ConPTY mode and run the harness preflight before their first Ctrl+C
  (C001-RISK-028).
- **No publishing.** Every manifest keeps `publish = false`; tag pre-releases only as
  `75-rollout.md` describes (C001-RISK-001).

## Milestone gates

One implementer builds CHG-001 (Q-staffing-01). Milestones are strictly serial: a milestone starts
only when the previous one meets its exit criterion in `10-strategy.md` §3 and its pre-release is
tagged (`75-rollout.md`). Inside a milestone, follow the order of the list below. Each gate names the
test cases of the "Test cases" column of `60-test-plan.md` §8; a test case counts only with its
extending tasks of that milestone done.

| Milestone | Gate before the next milestone |
|---|---|
| C001-M-01 Foundation | CI green on every platform job; C001-TC-001 to C001-TC-006 (module-level parts) and C001-TC-105 pass; `docs/dependencies.md` complete with every §5 outcome rule applied; spikes and gate decided; C001-T-100 done (G2 and G3 approved again, C001-ADR-011 accepted) |
| C001-M-02 Model client and agent loop | C001-TC-007 to C001-TC-028 with their extensions of this milestone (C001-T-023, C001-T-024, C001-T-029, C001-T-030 and C001-T-113 to C001-T-118), C001-TC-103 and C001-TC-107 pass on the three platforms; early benchmark report and one real-API smoke run recorded |
| C001-M-03 Permissions, settings and trust | C001-TC-029 to C001-TC-045 with their extensions of this milestone (C001-T-036 and C001-T-046 for C001-TC-029, C001-T-035 and C001-T-036 for C001-TC-030 and C001-TC-031, C001-T-036 for C001-TC-032 and C001-TC-033, C001-T-047 for C001-TC-034 and C001-TC-044, C001-T-119 to C001-T-121 for C001-TC-035 to C001-TC-042, C001-T-046 for C001-TC-043; C001-TC-034 without its key-helper parts, which count in C001-M-04) and the C001-T-120 extension of C001-TC-005 pass; C001-TS-0714 and the root row of C001-TS-0721 pass in `test-linux-root`; the interim permission gate is removed |
| C001-M-04 Built-in tools | C001-TC-046 to C001-TC-067 with their extensions of this milestone (C001-T-122 for C001-TC-052, C001-T-123 for C001-TC-065 and C001-TC-108, C001-T-130 for C001-TC-043, C001-T-131 for C001-TC-065 to C001-TC-067 and C001-TC-108), C001-TC-102, C001-TC-104 and C001-TC-108 pass, `@windows-no-gitbash` included; the C001-T-053 extension of C001-TC-045, the C001-T-064 extension of C001-TC-006 and the C001-T-050 extensions of C001-TC-015 and C001-TC-034 pass; real-API WebSearch check recorded; after the spec revision of 2026-12-02: C001-T-018, C001-T-030, C001-T-046, C001-T-050, C001-T-051 and C001-T-125 to C001-T-132 done, the C001-T-125 to C001-T-132 extensions of C001-TC-002, C001-TC-004, C001-TC-008, C001-TC-012, C001-TC-013, C001-TC-014, C001-TC-016, C001-TC-022 and C001-TC-035 passing on the three platforms (C001-TS-01087 on Linux in the `doc` job), the `metadata` job's schema check passing with the revised `model-table.schema.json` (C001-T-126) and `message.schema.json` (C001-T-125, D-014), D-014 and D-015 closed, and `v0.1.0-alpha.4.1` tagged |
| C001-M-05 Sessions, compaction and prompts | C001-TC-068 to C001-TC-077 with their extensions of this milestone (C001-T-124 for C001-TC-074) and the C001-T-124 extension of C001-TC-024 pass; the spec revisions for D-012, D-013 and D-019 to D-037 and for D-038 to D-041 (Round 39) are approved (G2 and G3); C001-T-133, C001-T-134 and C001-T-135 are done, with the C001-T-133 extension of C001-TC-043 (without the rows that C001-TC-112 runs) and of C001-TC-037 (rows 6 and 7 of C001-TS-0743), C001-TC-109 to C001-TC-113 of C001-T-134 (C001-TC-110 also in its release-build step) and C001-TC-114 to C001-TC-116 and the C001-T-135 extension of C001-TC-039 passing on their platforms, the D-023 and D-031 confirmation outcomes, the session-query format and `/cygdrive` outcome on `win-gb`, the D-037 test-first check and the D-040 analysis times (8 nested `case` commands and 7 steps of `( case x in a) …;; esac )`, debug and release) recorded in the report of C001-T-134 and the C001-TS-07533 test-first run in the report of C001-T-135; D-012, D-013 and D-019 to D-041 are closed; C001-T-067 is done against the revision of 10-spec Rounds 27 and 28, the moved scenarios pass in C001-T-069 and C001-T-074, C001-TS-0906 with its 200 runs per platform in the latest `nfr` run, and D-016, D-017 and D-018 are closed; `v0.1.0-alpha.5` is tagged |
| C001-M-06 CLI app | C001-TC-078 to C001-TC-090 pass through the PTY harness (C001-TC-079 with its C001-T-079, C001-T-081 and C001-T-087 extensions; C001-TC-080 with its C001-T-081, C001-T-084 and C001-T-087 extensions and C001-TC-081 with its C001-T-087 extension, rule D-042; C001-TC-083 with its C001-T-084, C001-T-085, C001-T-087 and C001-T-088 extensions, rule D-043; C001-TC-085 with the `@unix` scenarios on Linux and macOS and checks (4) and (5) in `win-gb`, exit statuses `<F>` and 3 in C001-T-087, rule D-044; C001-TC-084 with C001-TS-1301, C001-TS-1302, C001-TS-1320 and C001-TS-1321 on Linux and macOS and the Windows escaping check in `win-gb` from C001-T-086, C001-T-087 and C001-T-106, rule "Escaping on Windows"), the Windows leg of the `test` job started from PowerShell; the ConPTY probe of C001-T-083 recorded (a2a3d48) and D-045, which it raised, answered (Q-ctrlwindows-01); JSON records validate, the line-based and interrupted-turn runs included; C001-TC-086 with its C001-T-085, C001-T-086 and C001-T-106 extensions (rule "Placement sweep"); C001-TS-1302 and C001-TS-1328 as handler unit tests on Linux and macOS (rule "Handler tests of D-050"); D-043 to D-048, D-050 and D-051 closed; C001-T-136 done (turn-start proxy merge on Windows); C001-T-137 done (canonical `<home>` and the end_turn "OK" answer in the CLI harness, the 14 revised CAP-12 scenarios passing as revised at G2 065fd8e); C001-T-138 done (D-051 and Q-slownfr-01: the `slow-tests` job skips the `real_api_` tests and the `nfr_loop` tests, and a dispatched run on the milestone branch is green on the three platforms with C001-TS-0506, C001-TS-0508 and C001-TS-0631 passed and no `real_api_` or `nfr_loop` test run; the 200-run loop of C001-TS-0906 is renamed with `nfr_loop`, and a dispatched `nfr` run is green on the three platforms with it); the alpha.6 CHANGELOG names the compaction order change (Q-compactorder-01) and the proxy-merge fix |
| C001-M-07 Hardening and release readiness | C001-TC-091 to C001-TC-101 and the C001-T-095 extension of C001-TC-003 have recorded evidence; every DoD item has evidence, C001-DOD-009, C001-DOD-012 and C001-DOD-026 with the scenarios of the CLI session additions (C001-T-140 to C001-T-144) and C001-DOD-038 with the Windows check of C001-TS-1374; C001-T-093, C001-T-094, C001-T-140 and C001-T-141 reported done on the first all-green `ci` run after C001-T-142 landed, by run ID, all-green meaning every blocking leg (rules "D-055 order and evidence (20-plan questions-log Round 24)" and "D-052 recurrence and the Windows CLI job", point 4), a green rerun attempt of a run whose blocking leg hung counting by "run ID / attempt" (Q-d052blocking-01); the Windows evidence of every scenario in a `cli_*` target of C001-T-142 to C001-T-144 a green attempt of `test-windows-cli` on the task's commit, by "run ID / attempt", and that of the `oxigent-cli` unit tests (C001-TS-1339, the Windows check of C001-TS-1374 for C001-DOD-038) the blocking Windows leg of `test`; C001-T-145 done with C001-TC-123 passing on the three platforms; C001-T-146 done with C001-TC-124 passing on `win-gb` in the blocking Windows step of `test` after its helper build step, `tools/console-check/` covered by `deny`, `fmt` and `clippy`, and the job check and the Windows loop of C001-NFR-002 recorded (C001-ADR-013, C001-ADR-014); C001-T-139 done in one of its two ways: the cause fixed (for D-057 by C001-T-145 and C001-T-146, and for the lost console read by the Windows reader of its step 3, C001-ADR-015), the closing count of 100 green Windows jobs of the full test step under CPU load, under its count rule, before the restoring commit (Q-winconsole-02, Q-d057count-01), the `cli_*` targets back in the Windows leg of `test` and `test-windows-cli` removed by its restoring commit, and 10 counted runs on the counted-run commit that count under the counted-run rule, every job green, both Windows legs included (rule "D-052 recurrence and the Windows CLI job", point 4; C001-NFR-015, C001-DOD-030; run 10's red `deny` leg, an external cause, waived by P-01 under Q-countedyank-01), or an outside-cause defect ruled on by P-01, with CI and the C001-DOD-030 evidence as that ruling states (rule "D-052 recurrence and the Windows CLI job", points 5 and 6); D-052 and D-057 closed as fixed or as P-01's ruling states, D-053, D-054, D-058 and D-059 to D-064 closed (D-053, D-058 and D-059 on 2026-12-07, D-060 and D-061 on 2026-12-08, D-062 on C001-T-034's follow-up commit, D-063 and D-064 on 2026-12-08; rules "Defects D-052, D-053 and D-054" and "D-052 recurrence and the Windows CLI job") and D-055 closed at the G3 approval of the D-055 plan revision (same D-055 rule, "Closing rule"); C001-T-111 has recorded the C001-NFR-016 ratio (100 %, eval 48241406090) and C001-T-112 is done with "no rework needed"; D-065 and D-066 closed, with the D-066 rows of C001-T-072 (C001-TC-125 passing on its platforms), the O1 and O2 rows of C001-T-018, the URL user-info runs of C001-T-091 and the C001-DOD-032 re-review of C001-T-099 reported (rule "Defects D-065 and D-066, observations O1 and O2, and the evaluation"); coverage at least 80 % per library crate; C001-T-101 archives the change |

## Ordered task list

Every task once, in dependency order (no task before a task it depends on). Work that runs out of
this order: step 1 of C001-T-142, the schema copy (done, a85f0ac), while C001-T-142 stays `todo`
(rule "Schema copies"); step 1 of C001-T-139 (built in a48f47a and green on Windows, its Linux and
macOS evidence due in run R); and now, before C001-T-140, C001-T-139's first commit, the Windows
CLI job, then its steps 2 and 3 (Q-d052recur-01, Q-d052windows-01; rule "D-052 recurrence and the
Windows CLI job", point 2), which is the recurring-hang case (b) of Q-t139early-01, in force since
Round 26. C001-T-139 itself stays after C001-T-144: the edge C001-T-144 → C001-T-139 binds only its
step 4 (the restoring commit and the counted runs) and its `done` report, also when the cause is
fixed earlier (rule "D-055 order and evidence (20-plan questions-log Round 24)", point 1). The other
named exception of that point: C001-T-139 commits under its own ID before C001-T-144 when its
step-1 code fails on Linux or macOS in run R (case (a)). C001-T-093 and C001-T-094 are reported done
on the first all-green `ci` run after C001-T-142 lands, C001-T-093 on the first one after its own
last commit too (its step 5, the `!cancelled()` commit, made at its place in the list, before
C001-T-140), and their place before C001-T-140 is not a wait; C001-T-141 may start before C001-T-140 is reported done, and C001-T-142 before C001-T-140
and C001-T-141 are (same rule, points 2 and 3). C001-T-096's operator runs and their commits may
come before or after C001-T-140 to C001-T-144 and C001-T-139, none of them while C001-T-139's
closing count or counted runs are under way (from its count commit to its 10th counted run), and its `done` report names the first all-green `ci` run after its
last commit (rule "Defects D-052, D-053 and D-054"). C001-T-145 and C001-T-146 (D-057) follow
C001-T-144, and C001-T-139's closing count, restoring commit and counted runs follow them (same
rule, bullet D-057).

1. C001-T-001 — Create the Cargo workspace, crate layout and repository conventions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-001-workspace-skeleton.md`
2. C001-T-002 — Set up the pull-request CI pipeline and quality gates on Linux, macOS and Windows — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-002-ci-pipeline.md`
3. C001-T-102 — Set up the nfr, bench and scheduled CI jobs — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-102-ci-nfr-bench-scheduled-jobs.md`
4. C001-T-003 — Verify and pin the ADR dependencies — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-003-dependency-verification.md`
5. C001-T-004 — Spike: brush-parser on every C001-IF-011 §4.1 construct — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-004-bash-parser-spike.md`
6. C001-T-005 — Gate: htmd robustness on 100 000 nested elements and a 10 MiB page — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-005-htmd-robustness-gate.md`
7. C001-T-103 — Spike: pseudo-terminal backend and Windows console control events for the CLI test harness — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-103-pty-backend-spike.md`
8. C001-T-100 — Spec revision after Foundation: record the plan answers and ADR-derived constraints — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-100-spec-revision-after-foundation.md`
9. C001-T-006 — Protocol types: messages, content blocks and identifiers — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-006-protocol-messages.md`
10. C001-T-007 — Protocol types: result, system, permission and diagnostic values — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-007-protocol-values.md`
11. C001-T-008 — Schema validation and signature-sheet test harness — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-008-schema-harness.md`
12. C001-T-009 — Model-client seam and the mocked model client — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-009-model-client-seam-and-mock.md`
13. C001-T-010 — Compiled model table — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-010-model-table.md`
14. C001-T-011 — Connection seam, rustls configuration and proxy rules — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-011-connection-seam-tls-proxy.md`
15. C001-T-012 — Mock Messages API server on a paused clock — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-012-mock-messages-api-server.md`
16. C001-T-013 — HTTPS transport, authentication headers and the SSE parser — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-013-https-transport-and-sse.md`
17. C001-T-014 — Request assembly: thinking, effort and prompt caching — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-014-request-assembly.md`
18. C001-T-015 — Retry loop, failure classification and failed-request reporting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-015-retry-loop.md`
19. C001-T-016 — Usage and cost accounting per model — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-016-usage-and-cost.md`
20. C001-T-017 — Credential precedence, credential source and the Secret type — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-017-credential-precedence.md`
21. C001-T-018 — Error enum, no-panic policy and the diagnostics sink — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-018-errors-and-diagnostics.md`
22. C001-T-019 — Session task, ordered message stream, init and result messages — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-019-session-task-and-stream.md`
23. C001-T-020 — Tool trait, registry, tool names and input-schema validation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-020-tool-trait-and-validation.md`
24. C001-T-021 — Test tools and hooks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-021-test-tools-and-hooks.md`
25. C001-T-022 — Tool dispatch — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-022-tool-dispatch.md`
26. C001-T-023 — Turn loop: tool-use cycle, stop reasons and thinking blocks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-023-turn-loop.md`
27. C001-T-113 — Tool-call and dispatch scenarios through the turn loop — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-113-turn-loop-tool-call-scenarios.md`
28. C001-T-024 — Partial messages and raw stream events — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-024-partial-messages.md`
29. C001-T-025 — Fallback models — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-025-fallback-models.md`
30. C001-T-026 — Context account and the effective compaction threshold — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-026-context-account.md`
31. C001-T-027 — Facade: query(), Client, MessageStream and the options builder — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-027-facade.md`
32. C001-T-114 — Facade option, start-error and credential scenarios — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-114-facade-option-and-credential-scenarios.md`
33. C001-T-028 — Client sessions: pending inputs, result matching and image input — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-028-client-pending-inputs.md`
34. C001-T-115 — Start-check, model-selection, HTTP-client and API-error scenarios over query() — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-115-start-check-and-http-client-scenarios.md`
35. C001-T-116 — Request-shape, custom-tool and schema-rule scenarios over query() — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-116-request-shape-and-custom-tool-scenarios.md`
36. C001-T-029 — Max-turns and budget limits — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-029-turn-and-budget-limits.md`
37. C001-T-117 — Retry and diagnostics scenarios over HTTP — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-117-retry-and-diagnostics-scenarios.md`
38. C001-T-118 — Usage, cost and fallback scenarios over HTTP — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-118-usage-cost-and-fallback-scenarios.md`
39. C001-T-030 — Interrupt, cancel, close and drop — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-030-interrupt-cancel-drop.md`
40. C001-T-104 — Early NFR-001 benchmark: scenarios (a) and (b), information only — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-104-early-nfr001-benchmark.md`
41. C001-T-105 — Opt-in smoke test against the real Messages API — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-105-real-api-smoke-test.md`
42. C001-T-031 — Storage directory, project key, locks and atomic replace — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-031-storage-directory.md`
43. C001-T-037 — Permission rule grammar, rule sources and rule validation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-037-rule-grammar.md`
44. C001-T-038 — Path patterns, path normalisation and the case rule — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-038-path-patterns-and-case-rule.md`
45. C001-T-039 — Bash analysis adapter and subcommand matching — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-039-bash-analysis-adapter.md`
46. C001-T-040 — Read-only command set, network commands and redirection targets — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-040-readonly-commands-and-redirections.md`
47. C001-T-041 — Working directories, protected paths and outside-access blocks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-041-working-directories-protected-paths.md`
48. C001-T-042 — Permission modes and bypass conditions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-042-permission-modes.md`
49. C001-T-043 — Permission engine: decision order, deny semantics and denial reporting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-043-decision-order.md`
50. C001-T-045 — Permission callback, narrowest suggestions and changed input — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-045-permission-callback.md`
51. C001-T-044 — Web-tool permission rules and approval before any network request — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-044-web-tool-rules.md`
52. C001-T-032 — Settings sources and file loading — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-032-settings-sources.md`
53. C001-T-033 — Settings validation and the programmatic settings layer — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-033-settings-validation.md`
54. C001-T-034 — Settings merge, honoured keys and the session environment — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-034-settings-merge.md`
55. C001-T-035 — Workspace trust decision, trust handler and trust record — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-035-workspace-trust.md`
56. C001-T-036 — Withhold and report sensitive keys until the folder is trusted — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-036-sensitive-keys.md`
57. C001-T-046 — Permission updates on the layered rule set and atomic saving — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-046-permission-updates.md`
58. C001-T-119 — Permission scenarios, batch 1: rule sources, path patterns and decision order — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-119-permission-scenarios-rules-and-paths.md`
59. C001-T-120 — Permission scenarios, batch 2: Bash analysis, read-only commands and working directories — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-120-permission-scenarios-bash-and-directories.md`
60. C001-T-121 — Permission scenarios, batch 3: permission modes and bypass conditions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-121-permission-scenarios-modes.md`
61. C001-T-047 — Reload permission settings at each turn start — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-047-turn-start-reload.md`
62. C001-T-048 — Shell location — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-048-shell-location.md`
63. C001-T-049 — Process groups, Job Objects and process-tree termination — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-049-process-tree-termination.md`
64. C001-T-050 — Key helper — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-050-key-helper.md`
65. C001-T-051 — Bash tool: run, timeouts, exit-code classification and bounded output — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-051-bash-run-timeouts-output.md`
66. C001-T-053 — Bash tool: environment overlay and env-entry validation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-053-bash-environment.md`
67. C001-T-052 — Bash tool: start-up files, working-directory carry-over and path forms — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-052-bash-shell-state.md`
68. C001-T-122 — Bash tool: start-directory check and the working-directory-gone error — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-122-bash-start-directory-check.md`
69. C001-T-054 — Spill files and saved images — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-054-spill-files-and-images.md`
70. C001-T-055 — Read tool: paths, line numbers, paging, decoding and refusals — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-055-read-tool.md`
71. C001-T-056 — Read tool: token limits and context-window sizing — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-056-read-size-limits.md`
72. C001-T-057 — Write tool and the prior-read rule — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-057-write-tool.md`
73. C001-T-058 — Edit tool, encodings and single-file shell reads — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-058-edit-tool.md`
74. C001-T-059 — Glob tool and Read-deny result filtering — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-059-glob-tool.md`
75. C001-T-060 — Grep tool: search core, ignore sources and filters — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-060-grep-search-core.md`
76. C001-T-061 — Grep tool: output modes and paging — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-061-grep-output-modes.md`
77. C001-T-062 — WebFetch networking: URL parsing, host checks and pinned direct connections — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-062-webfetch-host-checks-and-pinning.md`
78. C001-T-063 — WebFetch networking: redirects, deadline and the proxy opt-in — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-063-webfetch-redirects-deadline-proxy.md`
79. C001-T-064 — WebFetch tool: conversion, secondary request, cache and errors — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-064-webfetch-tool.md`
80. C001-T-123 — WebFetch page body: size cap, character decoding and content coding — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-123-webfetch-body-cap-decoding-coding.md`
81. C001-T-065 — WebSearch tool and web-tool usage accounting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-065-websearch-tool.md`
82. C001-T-066 — Built-in tool set — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-066-builtin-tool-set.md`
83. C001-T-132 — Scope of the one error enum over the facade and the conversion of protocol errors — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-132-error-scope-and-protocol-conversions.md`
84. C001-T-125 — Protocol JSON scenarios recorded as built: unknown fields, null fields and unknown tool-result items — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-125-protocol-json-rows-as-built.md`
85. C001-T-126 — Model table: price tiers, disabled-thinking rule and review date — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-126-model-table-tiers-thinking-reviewed.md`
86. C001-T-127 — Leave out disabled thinking by the model table's rule — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-127-disabled-thinking-rule.md`
87. C001-T-128 — Price each request at its prompt-length tier — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-128-price-tiers-per-request.md`
88. C001-T-129 — Rule grammar scenarios after the revision: balanced parentheses and the allow-star check — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-129-rule-grammar-revised-rows.md`
89. C001-T-130 — Suggested Read and Edit rules for both forms of a path — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-130-suggestion-both-path-forms.md`
90. C001-T-131 — Web-tool failure kinds, secondary usage per turn and the init tool list, as ratified — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-131-ratified-web-and-tool-set-rows.md`
91. C001-T-067 — Session transcripts: creation, append and session metadata — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-067-transcript-writing.md`
92. C001-T-068 — Session lookup, continue and session locks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-068-session-lookup-and-locks.md`
93. C001-T-069 — Resume — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-069-resume.md`
94. C001-T-070 — Fork sessions — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-070-fork-sessions.md`
95. C001-T-071 — Persistence off and per-query temporary spill directories — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-071-persistence-off.md`
96. C001-T-072 — System prompt — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-072-system-prompt.md`
97. C001-T-073 — Project context — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-073-project-context.md`
98. C001-T-074 — Client-side compaction — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-074-compaction.md`
99. C001-T-124 — Context-threshold scenarios through compaction and project-context scenarios of earlier tasks — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-124-context-threshold-and-project-context-scenarios.md`
100. C001-T-075 — Rebuild after compaction — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-075-post-compaction-rebuild.md`
101. C001-T-076 — Compaction failure bounds — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-076-compaction-failure-bounds.md`
102. C001-T-133 — Approving suggestions for Bash calls with redirection or tee targets and leading assignments — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-133-bash-suggestions-redirects-assignments.md`
103. C001-T-134 — Bash path resolution and matching: redirections, evaluating parts, nesting bound, Git Bash mounts and HOME — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-134-bash-path-resolution-and-matching.md`
104. C001-T-135 — Read-only Bash paths: hidden inputs, directory changes, option spellings, repository check and Windows names — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-135-bash-read-paths-and-repository-check.md`
105. C001-T-077 — PTY-based CLI test harness — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-077-pty-cli-harness.md`
106. C001-T-078 — CLI argument parsing, option flags and usage errors — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-078-cli-argument-parsing.md`
107. C001-T-079 — CLI single-turn run, text output, settings layers and environment variables — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-079-cli-single-turn.md`
108. C001-T-080 — CLI piped input as the prompt — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-080-cli-piped-input.md`
109. C001-T-081 — CLI json and JSON-lines output formats — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-081-cli-json-output.md`
110. C001-T-082 — Escape untrusted text written to standard error — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-082-cli-stderr-escaping.md`
111. C001-T-083 — Terminal module: discard typed-ahead input and restore terminal state — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-083-cli-terminal-module.md`
112. C001-T-084 — CLI line-based conversation and the type-ahead queue — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-084-cli-line-conversation.md`
113. C001-T-085 — CLI permission prompts at the terminal — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-085-cli-permission-prompts.md`
114. C001-T-106 — Approval prompts end to end: escaping, typed-ahead discard and restore sequence — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-106-cli-approval-prompt-terminal-checks.md`
115. C001-T-087 — CLI session flags, exit codes and standard-error reporting — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-087-cli-sessions-exit-codes.md`
116. C001-T-086 — CLI trust prompts at the terminal — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-086-cli-trust-prompts.md`
117. C001-T-088 — CLI Ctrl+C, termination signals and return to input — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-088-cli-signals.md`
118. C001-T-136 — Turn-start proxy merge compares variable names without regard to case on Windows — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-136-reload-proxy-case-on-windows.md`
119. C001-T-137 — CLI test harness rules of the revised CAP-12 setup and the done CLI tests brought to the revised scenarios — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-137-cli-harness-rules-and-revised-scenarios.md`
120. C001-T-138 — The slow-tests job skips the real-API tests — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-138-slow-tests-skip-real-api.md`
121. C001-T-089 — NFR-001 benchmark: SDK overhead per agent step — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-089-nfr001-benchmark.md`
122. C001-T-090 — NFR-002 interrupt and cancel latency test for the SDK and the CLI — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-090-nfr002-latency.md`
123. C001-T-091 — NFR-003 canary secret test across every output — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-091-nfr003-canary.md`
124. C001-T-092 — NFR-006 network isolation test and the release-build feature check — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-092-nfr006-network-isolation.md`
125. C001-T-093 — NFR-007 file-mode test and NFR-008 kill-injection test — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-093-nfr007-nfr008-files.md`
126. C001-T-094 — NFR-009 property tests on every malformed-input kind — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-094-nfr009-property-tests.md`
127. C001-T-140 — SDK session reading: list_sessions, recent_exchanges and the exchanges of a transcript — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-140-sdk-list-sessions-and-recent-exchanges.md`
128. C001-T-141 — SDK session reading: the reads-only guarantees and the start checks of list_sessions and recent_exchanges — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-141-sdk-session-reading-errors-and-guarantees.md`
129. C001-T-142 — CLI --list-sessions: the session list of a folder in text and JSON, without side effects — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-142-cli-list-sessions.md`
130. C001-T-143 — CLI resume display: the resumed session's ID and its last three exchanges — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-143-cli-resume-display.md`
131. C001-T-144 — CLI session line: the ID of the session a conversation leaves, at every end — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-144-cli-session-line.md`
132. C001-T-145 — Key helper: an interrupt or cancel ends the run and its process tree (D-057, Q-helperinterrupt-01) — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-145-key-helper-interrupt-and-cancel.md`
133. C001-T-146 — Windows: start Bash commands, key-helper runs and the session query off the runtime's console (D-057) — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-146-windows-starts-off-the-runtime-console.md`
134. C001-T-139 — Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052) — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-139-windows-pty-hang-investigation.md`
135. C001-T-095 — Coverage gate, MSRV and semver-check evidence — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-095-coverage-msrv-semver.md`
136. C001-T-096 — Opt-in Claude Code oracle harness, workflow and the Grep golden run — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-096-oracle-harness.md`
137. C001-T-107 — Oracle drivers, batch 1: the @oracle scenarios of CAP-01 to CAP-04 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-107-oracle-drivers-cap01-cap04.md`
138. C001-T-108 — Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-108-oracle-drivers-cap05-cap11.md`
139. C001-T-097 — NFR-016 evaluation harness and scenario format — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-097-evaluation-harness.md`
140. C001-T-109 — Evaluation scenario repositories and checks ev01 to ev10 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-109-eval-scenarios-ev01-ev10.md`
141. C001-T-110 — Evaluation scenario repositories and checks ev11 to ev20 — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-110-eval-scenarios-ev11-ev20.md`
142. C001-T-111 — NFR-016 evaluation run and report — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-111-evaluation-run-and-report.md`
143. C001-T-112 — Time-boxed prompt and description rework after the evaluation — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-112-prompt-rework-time-box.md`
144. C001-T-098 — Crate documentation and published schemas — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-098-docs-and-schemas.md`
145. C001-T-099 — Release review records, CHANGELOG and parity notes — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-099-release-reviews.md`
146. C001-T-101 — Archive CHG-001 into the living specs (archive task) — `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/20-plan/50-tasks/T-101-archive-change.md`

## Reporting protocol

The first command is a one-time install of the sdd CLI (Node.js 20 or later); the others report progress.

```bash
npm install -g architect-sdd@0.1.1
sdd task set <task-id> --status in-progress
sdd task set <task-id> --status done --commit <sha> --note "<summary>"
sdd task set <task-id> --status blocked --reason "<why>"
sdd defect add --ref <ID> --summary "<what is wrong>"
```

**Frontmatter fallback** (when the CLI cannot be run): edit the task file's frontmatter `status`
and fill `report.commit`, `report.completed_at` and `report.notes`.

## Definition of change done

- Every task C001-T-001 to C001-T-100 and C001-T-102 to C001-T-146 is `done` (C001-T-101, the
  archive task, runs last), the follow-up rows of C001-T-018, C001-T-072, C001-T-091 and
  C001-T-099 included (rule "Defects D-065 and D-066, observations O1 and O2, and the
  evaluation").
- Every DoD item of `10-spec/70-dod.md` and the global DoD has its evidence recorded, collected as
  `78-observability.md` describes; `sdd trace 001` shows every requirement traced to a passing test
  (DOD-G-06).
- No defect is open (`sdd status`), and P-01 has approved the implementation gate.
- The pre-release `v0.1.0-alpha.7` is tagged and nothing is published to crates.io.
