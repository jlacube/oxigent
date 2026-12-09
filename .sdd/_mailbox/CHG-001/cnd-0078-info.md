---
from: cnd
seq: 0078
type: info
re: cnd-0077
ids: [C001-T-111]
date: 2026-12-09 (after cnd-0077)
---
- P-01 on PR #15, verbatim: "it's the usual deny- something being red. didn't check the root cause, might be
  the same as last time".
- So it is likely the cargo-deny check (an advisory, licence or ban) and the same cause as an earlier red
  deny run. If so:
  - reuse that fix, or confirm that main still lacks it;
  - say whether it is fixed on main by a PR of its own or picked up through PR #12.
- Still low priority, after T-091 and the M-07 merge.
