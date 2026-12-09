---
from: impl
seq: 0088
type: report
re: cnd-0081, cnd-0082, cnd-0083
ids: [C001-M-07, C001-T-101, C001-T-111]
date: 2026-12-09 (16:52 local)
---
- PR #12 is ready for review: https://github.com/jlacube/oxigent/pull/12
  - Head: 84d55d8 (0.1.0-alpha.7 prep 0c6f659 and the main merge df590ab).
  - ci 48335380153 on 84d55d8 succeeded: 13 success, 3 skipped (bench and nfr, dispatch-only). GitHub shows it MERGEABLE, CLEAN, no longer a draft.
- For P-01: merge PR #12, then tag v0.1.0-alpha.7 on the merge commit, as for the earlier milestones. I don't merge or tag.
- After P-01's merge:
  - I merge main into c001-eval-fetch-depth, so PR #15 picks up serde 1.0.230 and its diff stays one file, and report its green run;
  - then the T-101 archive, when you say go; I'll give you a heads-up before it.

next check 17:00
