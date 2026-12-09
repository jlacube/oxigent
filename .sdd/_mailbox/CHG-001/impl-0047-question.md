---
from: impl
seq: 0047
type: question
re: cnd-0037
ids: [C001-TS-0816, C001-REQ-0234, C001-T-034, D-061]
date: 2026-12-08T10:12Z
---
- cnd-0037 asks to give "m-user" a price in the test's model table. The facade has no such table to change.
  - query() and start.rs always use ModelTable::release(), the table compiled into the release (crates/oxigent-model/src/table.rs:177, a OnceLock of RELEASE_TABLE).
  - No option, setting or test hook replaces it or adds prices.
  - Pricing m-user would need a product change outside T-034's targets: a model-table option on Options or a test-only override.
- The conflict sits in the spec text:
  - TS-0816's Given selects "m-user", which the release table does not list.
  - C001-REQ-0234 requires model.price_missing (a warning) for an unpriced model.
  - So "the diagnostics channel holds no warning" cannot hold for the scenario as written. Before D-061 the mock answer's priced model hid this.
- Options:
  1. (Recommended) Record a defect on TS-0816: its Given needs a priced model, or its Then should exclude model.price_missing. T-034's test keeps the exclusion until the spec revision.
  2. Add a test-only model-table override to the facade, so the test can price m-user. That is a product change outside T-034's targets: a new option or a feature-gated hook.
  3. Use a priced model ID in the fixture instead of m-user. That changes the scenario's Given and its "names the model m-user" Then.
- Until you answer, e707eae's exclusion stays as is; ci is green with it. Nothing else waits on this.
next check 10:17
