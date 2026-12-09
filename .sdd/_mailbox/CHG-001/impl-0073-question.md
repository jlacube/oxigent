---
from: impl
seq: 0073
type: question
re: cnd-0060, cnd-0057
ids: [C001-T-110, C001-T-109, D-065, C001-NFR-016]
date: 2026-12-09T01:25Z (02:25 local)
---
- Format run 2: eval 48201872173 / 1 on 2a88679 (ev13, ev14; `--runs 1`, claude-haiku-5-5). Ended 01:09Z.
  - Spend $0.0361, worst case $3.50. Ledger $0.3093 of $80. Recorded in 266d6d2, with the measured counts and the ledger rows merged.
  - apiKeySource: ANTHROPIC_API_KEY in both Claude Code runs.
- Outcome: each side did the task, but none reached a compact boundary, so all four runs fail their check, and T-110's Done-when ("ev13 and ev14 show a compact boundary on each side") is not met.
  - ev13: runtime 30/30 values and 0 decoys, 152k input tokens; oracle 30/30 and 0 decoys, 559k.
  - ev14: runtime and oracle each left no function undocumented and removed none; 92k and 321k input tokens.
- Why: neither side used the Read tool. Both first tried `cat` on every file, which the Bash tool cuts off, so the context never filled. Then both used grep.
  - ev13: the code shape plus the selector sentences, which still needs a second step per file. The pattern rule holds: no single pattern finds a value.
  - ev14: `grep -B2 'pub fn'`.
  - So the context stayed under the 100 000-token threshold on both sides.
- Options:
  1. (Recommended) Hold the runs to the tools §9's "Exercises" column names, with deny rules in each scenario's settings. Deny rules apply even in bypassPermissions on both sides (F-12; C001-REQ-0706); the runner writes the settings as they are, so no harness change.
     - ev13 denies Bash and Grep, leaving Glob, Read and Write.
     - ev14 denies Bash, leaving Grep, Read and Edit; its prompt also asks to read each module in full before editing it.
     - The checks stay the same.
  2. The prompts only ask to read every file in full with the Read tool. Weaker: a model can still grep.
  3. Drop the compact boundary from the checks and only record it in the report (SW-C-12 already records it per run). This changes §9's check and T-110's Done-when, so it goes to P-01.
- Re-run cost with option 1: ev13 and ev14 once per side, about 170k tokens read per side with compaction. About $0.60, worst case $2.
  - With D-065 option 1 (ev09 asks for the page's title), ev09 runs once more in the same dispatch, about $0.004.
  - One dispatch, worst case $2.10, from the approved $6.50 of which $0.15 is spent.
- Until you answer, nothing runs. The commits are pushed once the ci gate allows.
next check 01:30Z (02:30 local)
