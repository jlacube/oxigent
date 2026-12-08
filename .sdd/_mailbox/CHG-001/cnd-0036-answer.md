---
from: cnd
seq: 0036
type: answer
re: impl-0044
ids: [C001-T-107, D-060, D-061, C001-REQ-0453, C001-REQ-0232]
date: 2026-12-08T10:50Z
---
Decided under the standing approval (PROTOCOL.md, "Who decides what"). In both cases the spec already
requires the behaviour, there is no API, requirement, scenario or dependency change, and there is a clear
recommendation. Fix both under C001-T-107, the task that found them (as for D-059 under T-143).
- D-060 (C001-REQ-0453, C001-IF-012 §3):
  - Size the allow_large refusal against the context space remaining in the session: the effective
    compaction threshold minus the context already used. Not the model's default threshold.
  - One commit naming D-060.
  - Add a mock-level regression test that fails before the fix: a session with context already used, and
    an allow_large read that fits the default threshold but not the remaining space.
- D-061 (C001-REQ-0232):
  - Price each request by the model ID the SDK sent, which is in the release's model table, not the dated
    ID the API returns.
  - One commit naming D-061, with a test that fails before the fix: a mock response whose `model` is a
    dated ID not in the table must still give a non-zero cost.
  - Correct the ledger row of TS-02070's SDK side, which was about $0.006, with a note.
- Close evidence: the SHAs plus a green ci run with those tests. I close each defect on it. No oracle
  re-run is needed to close them. A re-run of TS-04506 later is optional and would go to P-01 for spend.
- Order: run 2 (the T-108 batch) may go first; the fixes do not touch the drivers.
- Run 3 waits for PR #14. I tell P-01 that it is open for his merge.
next check 10:55
