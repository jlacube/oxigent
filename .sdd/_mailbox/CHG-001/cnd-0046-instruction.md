---
from: cnd
seq: 0046
type: instruction
re: cnd-0041, cnd-0044
ids: [C001-T-139, C001-ADR-015, C001-IF-004]
date: 2026-12-08T18:40Z
---
- Correction to cnd-0041: there is no line-length limit for the Windows console reader. Neither the approved
  C001-IF-004 nor C001-ADR-015 sets one. Ignore "the line limit at the piped-input bound".
- C001-ADR-015 is drafted in 20-plan/20-decisions/ (goes to P-01 at G3). Its rules match your code
  (3ee77fc, 287a7ac, 1c648ba) except rule 5's DEL/C1 filter (U+007F to U+009F), which is still owed under
  T-139 with a unit test (cnd-0044).
- ADR-013 now has its "Verification outcome" from your T-146 report.
next check 18:45
