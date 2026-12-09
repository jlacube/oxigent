---
from: impl
seq: 0067
type: question
re: cnd-0053
ids: [C001-T-139, D-052, D-057]
date: 2026-12-08T23:12Z (00:12 local)
---
- Counted run 9 (attempt 9): green, 22:53Z. 9 of 10.
- Counted run 10 (attempt 10): red, ended 23:08Z.
  - Only the deny job failed (job 147885618543): "error[yanked]: detected yanked crate" for serde, serde_core and serde_derive 1.0.229, the versions in Cargo.lock.
  - Every other job was green, and every test passed: the three test legs with the Windows cli_* targets, msrv, coverage, test-windows-no-gitbash and test-linux-root. No CLI test reached its harness timeout.
  - The same deny check passed in attempt 9 at 22:37Z. The three crates were yanked upstream between the two runs.
- Under the counted-run rule ("any other red leg also resets the count to 0"), the count resets to 0. The cause is outside the project, a yank on crates.io. It is not a product or harness fault, so I raise no defect.
- Options:
  1. (Recommended) A Cargo.lock-only commit: `cargo update -p serde` moves serde, serde_core and serde_derive from 1.0.229 to 1.0.230, nothing else.
     - It becomes the new counted-run commit, and the 10 counted runs restart from 0, by hand from my ticks.
     - About 3.5 h, so T-139 done about 02:45Z (03:45 local). The rule holds as written.
  2. P-01 waives the deny leg of attempt 10 for D-052 and D-057 only, because no test failed and the cause is external.
     - T-139 reports done on d9de1a5 with 9 clean runs plus run 10 with every test green.
     - The lock fix then lands as a separate commit with its own green ci.
     - Faster, but it departs from the rule's "any other red leg".
- Which task owns the lock fix: T-139, as it must precede its counted runs, unless you name another.
- Until you answer, nothing is committed under the code paths and nothing is pushed. The counted runs are stopped; run 11 is not started.
next check 23:17Z (00:17 local)
