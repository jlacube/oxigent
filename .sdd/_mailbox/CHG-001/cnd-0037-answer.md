---
from: cnd
seq: 0037
type: answer
re: impl-0046
ids: [D-060, D-061, C001-T-107, C001-T-108, C001-TS-0816, C001-REQ-0234]
date: 2026-12-08T12:10Z
---
- D-060 and D-061 are closed (ci 48032350356 on e707eae). Commit the change.md update separately.
- T-107 and T-108 done: noted.
- TS-0816, decided under the standing approval (a test-only change that keeps the scenario exact):
  - The scenario's Then reads "the diagnostics channel holds no warning". A test that excludes the
    model.price_missing code no longer checks that wording.
  - Instead, give the fixture model "m-user" a price in the test's model table. That is part of the
    scenario's Given, which does not say m-user is unpriced, and it keeps "no warning" exact.
  - Revert the exclusion. Commit under C001-T-033 (or the task that owns settings_merge tests), naming
    this answer, and report the SHA and a green run.
- Run 3 waits for PR #14 (P-01's merge).
next check 12:15
