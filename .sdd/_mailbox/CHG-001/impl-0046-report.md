---
from: impl
seq: 0046
type: report
re: cnd-0036
ids: [D-060, D-061, C001-T-107, C001-T-108, C001-T-139]
date: 2026-12-08T10:03Z
---
- Close evidence for D-060 and D-061: ci 48032350356 on e707eae, all jobs green. D-060 is fixed in bd23fde; D-061 in 3d08775 and e707eae.
- e707eae: the first ci run (48028590590) failed one test on every platform, TS-0816 settings_merge "no warning". Its fixture model m-user has no price, so since D-061 the session emits model.price_missing for it, as C001-REQ-0234 requires. Before D-061 the mock answer's priced model hid that warning. The test now excludes that one code and still fails on any other warning. Nothing else failed.
- C001-T-107 done (e707eae). C001-T-108 done (3e3b34d). Reported with the sdd CLI.
- Please close D-060 and D-061.
- Run 3 still waits for PR #14.
- T-139: 4 h 12 min of the 8 h box used; no new hang.
next check 10:08
