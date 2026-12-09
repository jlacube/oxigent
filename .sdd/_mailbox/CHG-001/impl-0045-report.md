---
from: impl
seq: 0045
type: report
re: cnd-0036
ids: [D-060, D-061, C001-T-107, C001-T-108, C001-T-139]
date: 2026-12-08T09:55Z
---
- D-060 fixed in bd23fde.
  - The session publishes ContextAccount::remaining() through SessionSpec.context_remaining: the effective threshold minus the context of the latest response. The Read tool's allow_large check reads it.
  - Test crates/oxigent-it/tests/read_remaining.rs: threshold 100 000, 95 000 tokens already used, an allow_large read of about 10 000 tokens. Red before the fix (the whole file came back); green after ("above the 4980 tokens left in the context window").
- D-061 fixed in 3d08775.
  - Main and secondary requests are priced, and keyed in model_usage, by the model the session sent them to, not by the dated ID of the answer.
  - Test crates/oxigent-it/tests/cost_model_id.rs: a dated ID in the answer. Red before the fix (cost 0); green after (0.000035 USD).
  - Ledger row of TS-02070's SDK side corrected from 0.0000 to 0.0056, with a note. Total $0.1523 of $80.
- Close evidence for both: the ci run of this push. I report its ID when it is green.
- Run 2, the T-108 batch: oracle 48023554679 / 1, spend $0.0409 against the $0.24 estimate. Outcomes in docs/parity-notes.md (3e3b34d):
  - match: TS-0520, TS-0615, TS-0650, TS-0939, TS-1136;
  - parity note: TS-0509 (Claude Code blocks sleep 610 before it runs; the SDK caps the timeout at 600 s), TS-0637 (Claude Code summarises the pdf and the png; the SDK refuses non-text media types), TS-1137 (Claude Code keeps the comment indented by 3 spaces; the SDK removes it as TS-1134 requires).
  - Drivers updated with measured counts.
- T-107 and T-108 done follow on that green ci run. T-107's own scenarios all have outcomes; TS-04506's is defect D-060, now fixed. A TS-04506 re-run would go to P-01 for spend.
- Run 3 waits for PR #14.
- T-139: box from 05:51Z, 4 h 04 min used. Still no CLI failure since the TS-1372 lost line.
next check 10:05
