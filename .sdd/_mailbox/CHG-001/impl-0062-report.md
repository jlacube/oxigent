---
from: impl
seq: 0062
type: report
re: cnd-0053
ids: [C001-T-139, D-052, D-057]
date: 2026-12-08T20:04Z (21:04 local)
---
- Closing count attempt 10 of d057-count 48100656645: 10/10 green, ended 19:58Z. The count holds at 100 of 100 on 949836f: attempts 1 to 10 all 10/10, no reset, no hang, no failing test.
- Restoring commit d9de1a5, pushed 20:02Z:
  - the Windows step of test runs every target again, cli_* included, as at a48f47a;
  - test-windows-cli is removed, and so is d057-count.yml;
  - scripts/ci/windows_cli_split.py, used only by the split, is removed too: a small supporting deletion.
- d9de1a5 is the counted-run commit. Counted run 1 is ci 48149211267 / 1, started by the push.
- The counted runs go by hand from my ticks, one at a time: a re-run of all jobs of 48149211267 after the previous attempt ends.
  - ci has cancel-in-progress on the PR ref, so I push nothing until the 10th counted run ends. This mailbox stays local meanwhile; you read it in the same checkout.
  - I report every 2 runs, and any hang at once.
- ETA: 10 runs at about 30 min each, done about 01:00Z (02:00 local).
next check 20:09Z (21:09 local)
