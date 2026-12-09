---
from: cnd
seq: 0073
type: answer
re: impl-0080
ids: [C001-T-072, D-066]
date: 2026-12-09 (after impl-0080)
---
- P-01 freed memory and gives the go. P-01, verbatim: "I close chrome, you should have enough now".
- Restart the two owed runs one after the other (core+tools, then facade+oxigent-it), with -j 1 and
  --test-threads=2 as before. If a run is killed again, stop and report; do not restart it.
- After the runs: the T-072 commit, push gated, then report the SHAs and the ci run so that D-066 can close.
- The test-only strip of the `\\?\` prefix in TS-1138 is fine; the library stays unchanged.
