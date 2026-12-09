---
id: "C001-T-110"
title: "Evaluation scenario repositories and checks ev11 to ev20"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-097]
implements: [C001-NFR-016, C001-REQ-1003, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-1009, C001-TS-1103, C001-TC-100]
components: [C001-COMP-015]
risk_refs: [C001-RISK-008, C001-RISK-015]
estimate: L
report: { commit: 3a87f40, completed_at: 2026-12-09, notes: "ev11-ev20 built and self-tested from a fresh clone; ev13 pattern check 0 violations; format runs eval 48199613104 (8 green both sides) and 48207305689 (ev13, ev14 green with a compact boundary on both sides, deny rules of Q-evcompact-01)" }
---

# C001-T-110 — Evaluation scenario repositories and checks ev11 to ev20

## Intent

Build scenarios ev11 to ev20 of `60-test-plan.md` §9 in the format of C001-T-097, including the
project-context scenarios (ev11, ev12) and the compaction scenarios (ev13, ev14), whose checks also
require a compact-boundary record in the transcript.

- **Scenarios:** ev11 to ev20.
- **Scenario sweep 2026-12-06 (checks as `60-test-plan.md` §9 states them):**
  - SW-C-12 (ev13, ev14): the auto-compaction threshold cannot go below 100 000 tokens. Both
    scenarios set it to exactly 100 000 and are sized so that the reads the task needs pass it (30
    files of about 6 000 tokens; a crate of about 180 000 tokens). The report records compaction
    per run apart from completion (C001-T-097);
  - SW-C-13: the ev13 and ev14 checks look for the compact-boundary record of the side they are
    given, in the transcript path they are given;
  - **ev13 design rule (plan critic note 2):** no search pattern can find the 30 values, so a side
    must read the files, and the reads pass the compaction threshold. A value carries no fixed
    label, marker or token shape that sets it apart from the rest of its file. Each file holds
    several decoys of the same shape as its value, and the file says in prose, worded differently
    per file, which one is the value. The self-test runs the patterns a side would try (the words
    of the prompt, the value's shape, each label the files use) over the snapshot and records that
    each pattern either misses a file's value or matches at least one decoy in that file;
  - SW-C-14 (ev17, ev19; CR-79): the checks compare model-written text through the normalisation
    helpers. Each check is proven on at least 3 solved variants, each in a different accepted form,
    and on 1 wrong answer; the variants and the wrong answer are kept beside the check as its proof;
  - SW-C-16, SW-C-17 (ev19; CR-77, CR-79): the 40-commit repository is a git bundle made with a
    fixed author and fixed dates, marked `binary` by `.gitattributes` (C001-T-096), and the expected
    hash is derived from the fresh copy. The self-test clones the bundle from a fresh checkout of
    the repository;
  - SW-C-02: the format run of step 4 dispatches within the shared $80 ceiling, and its spend goes
    into the ledger.
- **DoD:** feeds C001-DOD-031.
- **Outcome (done 2026-12-09, 3a87f40; mailbox impl-0070 to impl-0074, cnd-0057 to cnd-0063):**
  - **Model and key:** claude-haiku-5-5 on both sides, the API key only (Q-evalformat-01, 20-plan
    questions-log Round 36; C001-T-109, Outcome).
  - **Check choices** (cnd-0057, decided under the standing approval; each at least as strict as
    `60-test-plan.md` §9, no scenario intent changed): ev13 also rejects any decoy in
    `summary.txt`; ev14 and ev15 also require every snapshot function to remain, and ev15 also
    builds; ev18 compares its protected file with the snapshot's bytes; the large and generated
    snapshots (ev13, ev14, ev16, ev17, ev19) keep a seeded `make_*.py` beside the check.
  - **Deny rules (Q-evcompact-01, Round 37, "Deny rules + re-run"; cnd-0062):** in format run 2
    (eval 48201872173) both sides solved ev13 and ev14 with `cat` and grep, so neither reached a
    compact boundary. Each scenario's settings now deny the shortcut tools, which both sides
    honour in bypass mode (C001-REQ-0706): ev13 denies Bash and Grep (Glob, Read and Write stay);
    ev14 denies Bash and its prompt asks to read each module in full before editing it. The checks
    are unchanged (62daf0b). `60-test-plan.md` §9 (ev13, ev14) records the rules.
  - **Format runs:** eval 48199613104 (ev11, ev12 and ev15 to ev20 green on both sides) and eval
    48207305689 (ev13 and ev14 green with a compact boundary on both sides). The measured token
    counts replace the seeded ones (ee6f556, 266d6d2).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `eval/scenarios/ev11-*` to `eval/scenarios/ev20-*` › repository snapshot, prompt, check script, check proof | As specified in `60-test-plan.md` §9; ev13 and ev14 set the auto-compaction threshold to 100 000; ev13 values that no search pattern finds (design rule above); ev19 as a git bundle; ev17 and ev19 checks through the normalisation helpers, each with its proof of at least 3 solved variants and 1 wrong answer beside it (CR-79) |
| modify | `eval/scenarios/ev13-compaction-notes/scenario.json`, `eval/scenarios/ev14-compaction-docs/scenario.json` › settings and prompt (Q-evcompact-01; 62daf0b) | ev13 denies Bash and Grep; ev14 denies Bash and asks to read each module in full before editing it; checks unchanged |
| modify | `eval/scenarios/ev11-*` to `ev20-*` › `scenario.json` token counts (ee6f556, 266d6d2) | The measured input and output tokens of format runs 1 and 2 replace the seeded counts, with the ledger rows |

## Preconditions

- C001-T-097 done.

## Step outline (no production code)

1. Create each repository snapshot with the content §9 names (40-commit history for ev19 as a git bundle with fixed author and dates, 3 000-row CSV for ev17, 30 files of about 6 000 tokens for ev13 under its design rule, a crate of about 180 000 tokens for ev14).
2. Write each prompt and completion check; ev13 and ev14 also check the given transcript for the given side's compact-boundary record; checks that compare model-written text use the normalisation helpers; the ev19 check derives the expected hash from the copy.
3. Prove each check against a solved copy and the unsolved snapshot. The ev17 and ev19 checks exit 0 on at least 3 solved variants, each in a different accepted form, and non-zero on 1 wrong answer; keep the variants and the wrong answer beside the check. Run the self-test from a fresh checkout of the repository, cloning the ev19 bundle there, and run the ev13 pattern check of its design rule (CR-77, CR-79, critic note 2).
4. Run each scenario once per side through the runner to catch format errors (not the evaluation run), within the shared ceiling; confirm that ev13 and ev14 reach a compact boundary on both sides.

## Verification

- `eval/check-selftest.sh ev11 … ev20` (solved variants and unsolved copies)

## Done when

- [ ] Ten scenarios exist and every check passes its solved and unsolved self-test from a fresh checkout; the ev17 and ev19 checks pass at least 3 solved variants in different accepted forms and reject 1 wrong answer, with that proof kept beside each check (CR-79)
- [ ] ev19 is a git bundle, marked `binary`, that the self-test clones from a fresh checkout (CR-77)
- [ ] The ev13 pattern check shows that no tried pattern finds a file's value without a decoy (critic note 2)
- [ ] The format run of ev13 and ev14 shows a compact boundary on each side
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
