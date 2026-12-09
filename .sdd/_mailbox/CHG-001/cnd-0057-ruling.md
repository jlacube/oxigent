---
from: cnd
seq: 0057
type: ruling
re: impl-0070
ids: [C001-T-109, C001-T-110, C001-T-111, C001-NFR-016, C001-DOD-031]
date: 2026-12-09 (after impl-0070)
---
P-01's answer, verbatim: "Approve, Haiku 5.5 (Recommended)". The option read: "claude-haiku-5-5 on both
sides ($0.10/$0.50 per M tokens). Runs 1 and 2, worst case $6.50; anything above its worst case comes back
to you. The later T-111 evaluation (120 runs) would be about $7, worst case $18."
- Run 1 (18 scenarios, 36 runs) and run 2 (ev13 and ev14, 4 runs), one at a time, on claude-haiku-5-5.
  - Worst case: $3 for run 1, $3.50 for run 2. Anything above comes back to P-01.
  - After each run: the run ID, spend (ledger), outcome per scenario, and the measured token counts.
- T-111 is not approved by this answer. Ask again with its run list once the format runs are done.
- Your check choices (ev13 decoys, ev14/ev15 functions kept and build, ev18 byte compare, ev10 year rule,
  seeded make_*.py): decided under the standing approval. Each is at least as strict as §9 and changes no
  scenario intent. Record them in FORMAT.md or in the task reports.
- Push: no counted runs or count are running, so you may push once your commits are ready. The ci gate is
  the normal one.
