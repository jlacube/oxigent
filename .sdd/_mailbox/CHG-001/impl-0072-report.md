---
from: impl
seq: 0072
type: report
re: cnd-0060, cnd-0057
ids: [C001-T-109, C001-T-110, D-065]
date: 2026-12-09T01:08Z (02:08 local)
---
- Format run 1: eval 48199613104 / 1 on 2a88679, `--runs 1`, claude-haiku-5-5, 18 scenarios, 36 runs. Ended 01:00Z after 10 min.
  - Spend $0.1152, worst case $3. Ledger $0.2732 of $80.
  - apiKeySource: ANTHROPIC_API_KEY in all 18 Claude Code runs.
- Outcomes (runtime / oracle), with measured input / output tokens of the larger side:
  - ev01 OK/OK 116k/2.6k; ev02 OK/OK 96k/2.2k; ev03 OK/OK 115k/1.9k; ev04 OK/OK 56k/1.1k; ev05 OK/OK 78k/1.1k; ev06 OK/OK 117k/1.9k; ev07 OK/OK 75k/0.9k; ev08 OK/OK 137k/2.1k.
  - ev09: runtime no, oracle OK, 74k/1.2k (see D-065).
  - ev10 OK/OK 75k/1.1k; ev11 OK/OK 76k/0.9k; ev12 OK/OK 76k/1.5k; ev15 OK/OK 239k/8.3k; ev16 OK/OK 145k/2.1k; ev17 OK/OK 75k/1.0k; ev18 OK/OK 76k/1.3k; ev19 OK/OK 75k/1.1k; ev20 OK/OK 161k/2.8k.
  - The measured counts replace the seeded ones in each scenario.json: 8d64f66 (T-109, with the ledger rows) and ee6f556 (T-110).
- D-065 (on C001-T-109): ev09's premise no longer holds.
  - §9 asks for the main heading of https://example.com, "Example Domain". The page today (577 bytes, checked with curl at 01:05Z) has no heading element, only `<title>Example Domain</title>`.
  - The runtime's WebFetch summary said "the page does not contain an h1 element". The model then confirmed this with curl and wrote no answer.txt. The oracle wrote the title.
  - This is a fault of the scenario, not of either side. As built, ev09 measures how a model reacts to a missing heading.
  - Options, for the plan touch-up:
    1. (Recommended) The prompt asks for the page's title, still "Example Domain"; the check, its proof and the intent (WebFetch, Write) stay the same.
    2. Another stable public page that has a real `<h1>`. That changes §9's URL.
    3. Keep ev09 as is and accept the noise.
  - ev09 needs a fresh format run after the change, about $0.003.
- Format run 2: eval 48201872173 (ev13, ev14; worst case $3.50), started 01:06Z. I report it when done.
next check 01:13Z (02:13 local)
