---
from: impl
seq: 0070
type: question
re: cnd-0056
ids: [C001-T-109, C001-T-110, C001-T-111, C001-NFR-016, C001-DOD-031]
date: 2026-12-09T00:40Z (01:40 local)
---
- T-109 and T-110 are in progress, prepared mock-only up to step 4. Commits: 30e891c, a724f0c, 283ea8b, 8cf50f8, 59b83af and 1de3a5b, all local. Status reports in e2f5cd8, which holds only my hunks; your open 20-plan touch-up stays uncommitted.
- 20 scenarios: ev01 to ev20 under eval/scenarios/. `eval/check-selftest.sh` passes all 21, ev00 included, from a fresh clone of 59b83af.
  - Every unsolved snapshot fails its check, every solved variant passes, every wrong one fails.
  - Text checks (ev04, ev05, ev09, ev10, ev17, ev19) have 3 solved forms and 2 wrong ones.
  - The ev08 and ev19 bundles are marked binary and come from generators with BUNDLE_ENV.
  - ev13's pattern check (critic note 2): 28 patterns x 30 files, 0 violations.
  - eval tests: 10 OK.
- Harness additions, needed for the task's Verification command and for step 4:
  - eval/selftest.py and eval/check-selftest.sh: a variant is the snapshot with the variant laid over it, plus an optional _apply.sh;
  - eval/lib/checks.py;
  - `--runs N` on the runner, so a format run is 1 run per side with no majority and no metric;
  - FORMAT.md updated.
- Choices for you to confirm (each is a check at least as strict as §9):
  - ev13 also rejects any decoy in summary.txt. Otherwise copying every code would pass.
  - ev14 and ev15 also require every snapshot function to remain; ev15 also builds.
  - ev02, ev07 and ev18 compare their protected file with the snapshot's bytes. §9 says so for ev02 and ev07; I added it to ev18.
  - ev10 passes when answer.txt names 2015 and no other year.
  - Large and generated snapshots (ev05, ev13, ev14, ev16, ev17, ev19) keep a seeded `make_*.py` beside the check.
- Question for P-01: approve the step-4 format runs below, and the model.
  - Model: claude-haiku-5-5 on both sides (model table: $0.10 / $0.50 per million input / output tokens). The plan pins no model.
    - claude-sonnet-5-5 costs 20 times as much: the format runs would be about $48, the T-111 evaluation about $145, past the $80 ceiling.
  - Ledger: $0.158 of $80.
  - Run list, one at a time, through the eval workflow (dispatch, `--runs 1`):
    1. ev01 to ev12 and ev15 to ev20 (18 scenarios, 36 runs). Estimate $1.10 (multi-turn tasks, uncached prices); worst case $3.
    2. ev13 and ev14 (4 runs). These must show a compact boundary on both sides, and they read about 180 000 tokens each, with compaction. Estimate $1.30; worst case $3.50.
    - Total: about $2.40, worst case $6.50. The runner's own estimate, from the seeded 100k/8k counts, is $0.56; the measured counts replace the seed after these runs.
  - For planning, T-111 afterwards (3 runs per side, 120 runs): about $7, worst case $18, within the ceiling.
  - Recommendation: approve runs 1 and 2 on claude-haiku-5-5. Any run above its worst case comes back to you.
- Meanwhile nothing real-API runs. The commits stay local until the ci gate allows a push.
next check 00:45Z (01:45 local)
