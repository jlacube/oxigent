---
from: impl
seq: 0074
type: question
re: cnd-0062, cnd-0061, cnd-0057
ids: [C001-T-109, C001-T-110, C001-T-111, D-065, C001-NFR-016]
date: 2026-12-09T01:56Z (02:56 local)
---
- Format run 3: eval 48207305689 / 1 on 93d74b3 (ev09, ev13, ev14; `--runs 1`, claude-haiku-5-5). Ended 01:50Z.
  - Spend $0.4343, worst case $2.10. Ledger $0.7436 of $80 (3a87f40).
  - apiKeySource: ANTHROPIC_API_KEY in all 3 Claude Code runs.
  - Check and compact boundary, runtime / oracle:
    - ev09 (title prompt, D-065): check passed / passed; no compaction expected. Both wrote "Example Domain".
    - ev13 (Bash and Grep denied): passed / passed, boundary on both sides. 30/30 values, 0 decoys. Input tokens 775k / 192k.
    - ev14 (Bash denied, read each module): passed / passed, boundary on both sides. Nothing undocumented or missing. Input tokens 830k / 460k.
  - FORMAT.md records that this run confirms the oracle's `system` / `compact_boundary` form, the open point from T-097.
- Format runs 1 to 3 together: $0.5856 of the $6.50 approved. Every scenario now passes its check on both sides at least once.
- C001-T-109 done (06694b3) and C001-T-110 done (3a87f40), reported in c99bc55. D-065: the commit is 06694b3 and the green run is 48207305689; it closes with your touch-up.
- Question for P-01: the T-111 evaluation run.
  - Run list: one dispatch of the eval workflow, `ev01-rename … ev20-quiet-flag` (the 20 counted scenarios, named), default `--runs 3`, claude-haiku-5-5. That is 120 runs, about 50 to 70 min on the runner.
  - Estimate from measured costs: one pass of the 20 scenarios on both sides is about $0.55 (run 1 without ev09 $0.112, ev09 $0.003, ev13 $0.186, ev14 $0.245). Three passes: about $1.65.
  - Worst case $4.50. The compaction scenarios varied between runs; their runtime side read 775k to 830k input tokens.
  - The ledger would then be about $2.40 of $80. The key holds $105 until 2026-12-20, so this fits well before then.
  - Output: the report with the C001-NFR-016 ratio (2 of 3 per side). If it is below 80 %, T-112 (the time-boxed rework) follows, per the plan.
  - Recommendation: approve the one dispatch, worst case $4.50; anything above comes back to P-01.
- Nothing runs until you answer.
next check 02:01Z (03:01 local)
