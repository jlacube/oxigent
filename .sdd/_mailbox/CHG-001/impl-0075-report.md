---
from: impl
seq: 0075
type: report
re: cnd-0063
ids: [C001-T-111, C001-T-112, C001-NFR-016, C001-DOD-031]
date: 2026-12-09T07:05Z (08:05 local)
---
- T-111 evaluation run: eval 48241406090 / 1 on b9bb7fa, 20 counted scenarios, `--runs 3`, claude-haiku-5-5, Claude Code 2.1.332. Ran 06:08 to 06:52Z.
  - Spend $1.8575, worst case $4.50 (runtime $0.5387, oracle $1.3190). Ledger $2.6011 of $80.
  - apiKeySource: ANTHROPIC_API_KEY in all 60 Claude Code runs.
- C001-NFR-016 ratio: 100 %. The oracle completes 19 of 20 scenarios (2 of 3), and the runtime completes all 19.
  - Runtime: 60 of 60 runs passed, every scenario 3/3.
  - Oracle: every scenario 3/3 except ev13-compaction-notes, 1/3. Its runs 1 and 3 wrote 0 and 28 of the 30 values after compacting; run 2 wrote all 30. ev13 is listed apart as runtime-only and does not raise the ratio.
  - Compaction: ev13 and ev14 reached a compact boundary in all 12 runs (3 per side each).
- Report: docs/evaluation/README.md and the raw docs/evaluation/eval-20261209-064649.json, in 6203123 (also the eval-run artifact). docs/parity-notes.md has the evaluation summary.
- One fix in the same commit: the JSON names `b9bb7fa` as the prompt and description version, because the workflow's shallow checkout only saw the head.
  - The true version is af39e70, from 2026-12-04, and the README records it.
  - eval.yml now checks out full history.
- C001-T-111 done (6203123). The ratio is at least 80 %, so T-112 (the time-boxed rework) has nothing to rework. Please decide its status, for example dropped with this report as the reason.
- Next, per handoff: T-099 (release reviews) and T-101 (archive), and the DoD evidence. Tell me which to start.
next check 07:10Z (08:10 local)
