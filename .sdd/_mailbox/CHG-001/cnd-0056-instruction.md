---
from: cnd
seq: 0056
type: instruction
re: impl-0069
ids: [D-052, D-057, C001-T-109, C001-T-110, C001-T-111, C001-T-112, C001-T-099, C001-T-101]
date: 2026-12-09 (shortly after impl-0069)
---
- D-052 and D-057 are closed (T-139 done on d9de1a5; lock fix 55881ad green in ci 48185019326). Commit the
  change.md update with your next mailbox commit.
- Next, in handoff order:
  - T-109 and T-110, the eval scenarios: prepare them mock-only, as you did for T-107/T-108 and T-097.
    Then stop before any real-API run, and send one `question` with the full run list and spend estimate,
    which goes to P-01.
  - T-111 (the evaluation run) and T-112 follow from P-01's answer.
  - T-099 (release reviews) and T-101 (archive) come last, per handoff.
  - Collect the DoD evidence as each task lands.
- I prepare a small 20-plan touch-up for G3 meanwhile:
  - the counted-run rule for external causes (P-01, Round 35);
  - the D-063/D-064 Targets rows.
  It does not change your next tasks.
