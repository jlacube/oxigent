---
id: "C001-T-109"
title: "Evaluation scenario repositories and checks ev01 to ev10"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-097]
implements: [C001-NFR-016, C001-REQ-1102]
satisfies_ac: []
verified_by: [C001-TS-1103, C001-TC-100]
components: [C001-COMP-015]
risk_refs: [C001-RISK-008, C001-RISK-015]
estimate: L
report: { commit: 06694b3, completed_at: 2026-12-09, notes: "ev01-ev10 built and self-tested from a fresh clone; format runs eval 48199613104 (ev01-ev08, ev10 green both sides) and 48207305689 (ev09 green both sides after D-065's title prompt); harness: selftest, check-selftest.sh, --runs, API-key guard" }
---

# C001-T-109 — Evaluation scenario repositories and checks ev01 to ev10

## Intent

Build scenarios ev01 to ev10 of `60-test-plan.md` §9 in the format of C001-T-097: one repository
snapshot, one prompt and one completion check script per scenario, each check proven against a
hand-made solved and unsolved copy.

- **Scenarios:** ev01 to ev10 (Grep, Edit, Read, Bash, Write, Glob, WebFetch, WebSearch). ev10 relies on server-side WebSearch (C001-AS-04), checked by C001-T-065.
- **Scenario sweep 2026-12-06 (checks as `60-test-plan.md` §9 states them):**
  - SW-C-14 (ev04, ev05; plan critic CR-79): the checks compare model-written text through the
    normalisation helpers of C001-T-097. Each check is proven on at least 3 solved variants, each in
    a different accepted form (for example other order, line endings, spacing), and on 1 wrong
    answer; the variants and the wrong answer are kept beside the check as its proof;
  - SW-C-15 (ev06): "no 0.2.x" applies to `Cargo.toml`, `README.md` and the top entry of
    `CHANGELOG.md` only, so a correct CHANGELOG with older entries passes;
  - SW-C-16, SW-C-17 (ev08; CR-77, CR-79): the repository is a git bundle made with a fixed author
    and fixed dates, not an embedded `.git`, and `.gitattributes` marks it `binary` (C001-T-096).
    Any expected hash is derived from the fresh copy. The self-test clones the bundle from a fresh
    checkout of the repository, so a bundle changed by a line-ending rule fails there;
  - SW-C-02: the format run of step 4 dispatches through the cost estimate and the shared $80
    ceiling, and its spend goes into the ledger.
- **DoD:** feeds C001-DOD-031.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `eval/scenarios/ev01-*` to `eval/scenarios/ev10-*` › repository snapshot, prompt, check script, check proof | As specified in `60-test-plan.md` §9; ev08 as a git bundle; checks of ev04 and ev05 through the normalisation helpers, each with its proof of at least 3 solved variants and 1 wrong answer beside it (CR-79); ev06 limited to the three files of SW-C-15 |

## Preconditions

- C001-T-097 done.

## Step outline (no production code)

1. Create each repository snapshot with the content §9 names (ev08 as a git bundle with fixed author and dates).
2. Write each prompt and completion check; checks that compare model-written text use the normalisation helpers.
3. Prove each check: it exits 0 on a solved copy and non-zero on the unsolved snapshot. The ev04 and ev05 checks exit 0 on at least 3 solved variants, each in a different accepted form, and non-zero on 1 wrong answer; keep the variants and the wrong answer beside the check. Run the self-test from a fresh checkout of the repository, cloning the ev08 bundle there (CR-77, CR-79).
4. Run each scenario once per side through the runner to catch format errors (not the evaluation run), within the shared ceiling.

## Verification

- `eval/check-selftest.sh ev01 … ev10` (solved variants and unsolved copies)

## Done when

- [ ] Ten scenarios exist and every check passes its solved and unsolved self-test from a fresh checkout; the ev04 and ev05 checks pass at least 3 solved variants in different accepted forms and reject 1 wrong answer, with that proof kept beside each check (CR-79)
- [ ] ev08 is a git bundle, marked `binary`, that the self-test clones from a fresh checkout (CR-77)
- [ ] Every test this task adds that calls the real Messages API follows the `handoff.md` rule "Real-API test names (D-051)"
- [ ] Progress reported
