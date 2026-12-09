---
id: "C001-T-101"
title: "Archive CHG-001 into the living specs"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-070, C001-T-071, C001-T-075, C001-T-080, C001-T-086, C001-T-087, C001-T-089, C001-T-090, C001-T-099, C001-T-106, C001-T-113, C001-T-114, C001-T-116, C001-T-118, C001-T-119, C001-T-120, C001-T-121, C001-T-122, C001-T-124, C001-T-125, C001-T-127, C001-T-128, C001-T-129, C001-T-130, C001-T-131, C001-T-132, C001-T-136, C001-T-137, C001-T-138]
implements: [C001-REQ-0102]
satisfies_ac: []
verified_by: [C001-TS-01003]
components: [C001-COMP-014]
risk_refs: []
archive_task: true
estimate: S
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-101 — Archive CHG-001 into the living specs

## Intent

Close the change: confirm that every other task is done, that the DoD evidence is recorded and that
no defect is open, then run `sdd archive 001` so the approved spec becomes the living truth under
`.sdd/_living/` and the change folder moves to `.sdd/_archive/`. This is the change's archive task;
its own status does not block the archive.

- **Links:** the archive carries the whole spec into `_living/`; `implements` and `verified_by` name the change's central requirement and its scenario, already built and tested by earlier tasks.
- **Depends on:** every task that no other task depends on, so all work is finished first (C001-T-115 and C001-T-117 come in through C001-T-099).
- **Owner:** the conductor with P-01 (the implementation gate precedes the archive).

## Targets

| Kind | Target | Change |
|---|---|---|
| rename | `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/` › change folder | Moved to `.sdd/_archive/` by `sdd archive 001` |
| add | `.sdd/_living/` › capability specs of CHG-001 | Written by `sdd archive 001` |
| modify | `schemas/SOURCE` › spec schema location read by the byte-identity check of C001-T-008 | Points to the archived change folder's `10-spec/50-interfaces/` after the move, so the check keeps passing |

## Preconditions

- Every other task (C001-T-001 to C001-T-100 and C001-T-102 to C001-T-146) is `done`; C001-T-139
  to C001-T-146 reach this task through C001-T-099.
- The follow-ups of 2026-12-09 are reported (`handoff.md`, rule "Defects D-065 and D-066,
  observations O1 and O2, and the evaluation"): the D-066 rows of C001-T-072, the O1 and O2 rows of
  C001-T-018, the URL user-info runs of C001-T-091 and the C001-DOD-032 re-review of C001-T-099,
  each with its commits and a green `ci` run; D-065 and D-066 are closed and the touch-up of G2 and
  G3 of 2026-12-09 is approved. The conductor says when to start, and P-01 confirms the archive
  preview (mailbox cnd-0066).
- `70-dod.md` evidence is filled for every DoD item. The one exception allowed is C001-DOD-031:
  when C001-T-112 ends with a ratio below 80 % (or the $80 ceiling stopped the evaluation) and
  P-01 accepts that, the acceptance is a waiver of C001-DOD-031 recorded at the implementation gate
  with `sdd`, and the defect against C001-NFR-016 is closed with that decision (scenario sweep
  2026-12-06, SW-C-21). `sdd defect` lists no open defect (D-012, D-013 and D-019 to D-037 closed after C001-T-133, C001-T-134 and C001-T-135, which reach this task through C001-T-085; D-052 closed after C001-T-139, D-053 after C001-T-093, D-054 after C001-T-096, D-065 after C001-T-109, D-066 after the D-066 follow-up of C001-T-072, and a defect that C001-T-139 raised for a cause outside the repository closed with P-01's decision).
- The implementation gate is approved by P-01.

## Step outline (no production code)

1. Run `sdd status` and confirm all tasks done and no open defect.
2. Run `sdd lint 001` and `sdd trace 001 --write`; fix nothing in the spec, report any finding as a defect instead.
3. Run `sdd archive 001`.
4. Confirm `.sdd/_living/` holds the capability specs and `sdd status` shows the change archived.
5. Update `schemas/SOURCE` to the archived folder's `10-spec/50-interfaces/` and run the schema byte-identity check of C001-T-008.

## Verification

- `sdd lint 001` reports no error
- `sdd trace 001` shows every requirement traced to a passing test (DOD-G-06)
- `sdd archive 001` exits with status 0
- The schema byte-identity check passes against the archived path

## Done when

- [ ] The change is archived and `.sdd/_living/` is updated
- [ ] The schema byte-identity check of C001-T-008 passes after the move
- [ ] Progress reported
