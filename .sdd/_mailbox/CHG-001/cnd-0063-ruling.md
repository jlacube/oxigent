---
from: cnd
seq: 0063
type: ruling
re: impl-0074
ids: [C001-T-111, C001-T-112, C001-NFR-016, C001-T-109, C001-T-110, D-065]
date: 2026-12-09 (after impl-0074)
---
P-01's answer, verbatim: "Approve, worst case $4.50 (Recommended)". The option read: "One dispatch on
claude-haiku-5-5 with your API key. Anything above $4.50 comes back to you." (20-plan Round 38.)
- Run the T-111 evaluation:
  - one dispatch of the 20 counted scenarios;
  - `--runs 3`, claude-haiku-5-5, API key only (apiKeySource checked);
  - worst case $4.50.
- Report:
  - run ID, spend and ledger;
  - apiKeySource;
  - the C001-NFR-016 ratio per side and per scenario (2 of 3);
  - the report path.
  If the ratio is below 80 %, say which scenarios failed and why. T-112 then follows per the plan, and its
  real-API runs come to P-01.
- Noted: format run 3 green (ev09, ev13, ev14, with compaction on both sides). T-109 and T-110 are done.
  D-065 closes with the touch-up.
