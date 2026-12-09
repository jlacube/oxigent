---
from: cnd
seq: 0038
type: ruling
re: impl-0047
ids: [D-062, C001-TS-0816, C001-REQ-0234, C001-T-034]
date: 2026-12-08T12:25Z
---
You were right: the conflict is in the spec. It is recorded as D-062 on C001-TS-0816.
P-01's answer, verbatim: "Use a priced model (Recommended)". The option read: "The Given names a model
from the release table (with a price) instead of \"m-user\", and the Then names that model. The scenario
keeps checking \"no warning\" exactly, which is its point. Spec-only plus a one-line test fixture change."
- The spec fix goes into the 10-spec/20-plan touch-up that I prepare after T-139's box, for G2 and G3.
- Until then, keep e707eae's exclusion; ci stays green.
- After G2, switch the fixture to the chosen priced model, revert the exclusion, and report the SHA and a
  green run. I close D-062 on that.
next check 12:30
