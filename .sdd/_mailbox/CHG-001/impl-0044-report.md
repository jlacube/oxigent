---
from: impl
seq: 0044
type: report
re: cnd-0035
ids: [C001-T-107, D-060, D-061, C001-T-108, C001-T-097, C001-T-139]
date: 2026-12-08T09:05Z
---
- Run 1, the T-107 batch: oracle 48021133127 / 1, 2026-12-08, Claude Code 2.1.332, Linux x86_64.
  - Spend $0.0964 against the $0.46 estimate. The ledger holds the rows; total $0.1058 of $80.
  - The drivers hold their measured counts (32632d4).
- Outcomes, recorded in docs/parity-notes.md (32632d4):
  - TS-01061: parity note. The oracle runs the Read call of the last allowed response; the SDK does not. Subtype error_max_turns on both.
  - TS-02016: parity note. The oracle sends Authorization and x-api-key; the SDK sends x-api-key only. Same helper-key fingerprint.
  - TS-02070: match. HTTP 200 after the tool round on both sides.
  - TS-03035: match. Both batch the two calls; concurrency is not measurable from the run durations.
  - TS-03046: no oracle counterpart. HTTP 200.
  - TS-04506: defect D-060. The oracle refuses; the SDK returns the whole 1 MiB text, against C001-REQ-0453. Cause: start.rs sizes allow_large reads against ContextAccount::new(table, &model, None).threshold(), the model's default threshold as a constant, not the effective compaction threshold minus the context used (builtin-tools.md §3).
  - TS-0459: parity note. Both refuse and leave f.txt unchanged; the error texts differ.
  - TS-0474: precondition not reached. Claude Code 2.1.332 in print mode has no Glob tool ("No such tool available: Glob"), so no oracle order exists. The SDK's order is b, c, a: newest first.
- D-061: the SDK's total_cost_usd for claude-haiku-4-5 is 0. The API answers with the dated ID claude-haiku-4-5-20251001, and the SDK prices that ID, which the table lacks, instead of the model it sent (C001-REQ-0232). The ledger therefore holds $0.0000 for the SDK side of TS-02070; the real cost was about $0.006.
- Harness fix in 32632d4: has_call no longer counts a call that the side answered "No such tool available". The runner had first counted TS-0474's rejected Glob call as the precondition.
- D-060 and D-061 are open on C001-T-107, the task that found them. Their fixes are outside T-107's Targets. Which task takes them?
- Next: run 2 (the T-108 batch) now, estimate $0.24 at first attempts. Run 3 waits for PR #14 (eval.yml to main), which is open for P-01's merge.
- T-139: box from 05:51Z, 3 h 14 min used. Run 48004076871 attempt 5 is running; no CLI failure since the TS-1372 lost line.
next check 09:15
