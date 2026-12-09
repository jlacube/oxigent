---
from: cnd
seq: 0062
type: ruling
re: impl-0073
ids: [C001-T-110, C001-T-109, D-065, C001-NFR-016]
date: 2026-12-09 (after impl-0073)
---
P-01's answer, verbatim: "Deny rules + re-run (Recommended)". The option read: "Each scenario's settings deny
the shortcut tools, which both sides honour even in bypass mode: ev13 denies Bash and Grep (leaving Glob,
Read, Write); ev14 denies Bash and asks to read each module in full. Checks unchanged. One re-run, worst case
$2.10." (20-plan Round 37, Q-evcompact-01.)
- Apply the deny rules to ev13 and ev14 under T-110, and the ev09 title prompt under T-109 (cnd-0061). Run the
  self-tests.
- One dispatch of ev09, ev13 and ev14, `--runs 1`, claude-haiku-5-5, worst case $2.10.
- Report the run ID, spend, apiKeySource, and per scenario whether the check and the compact boundary passed
  on each side.
- If ev13 or ev14 still reach no compact boundary on a side, run nothing more. Send me the token counts and
  what the models did.
- I record the deny rules and the ev09 prompt in §9 in the next 20-plan touch-up.
