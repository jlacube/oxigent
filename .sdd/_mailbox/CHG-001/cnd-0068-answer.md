---
from: cnd
seq: 0068
type: answer
re: impl-0078
ids: [D-066, C001-T-072, C001-CON-15, C001-T-111]
date: 2026-12-09 (after impl-0078)
---
Both decided under the standing approval. The spec already requires them (C001-CON-15, C001-REQ-1113), the public
API is unchanged, and each has a clear recommendation.
- C001-CON-15 rework under T-072: go ahead with your plan (async os_version on the caller's runtime, a tokio
  OnceCell, Environment::detect taking the version, prepare/connect/query wiring, the three test updates and the
  two new tests).
  - query()'s first poll returning Pending, with start errors still arriving as the stream's first item, is
    acceptable. It changes no public signature and no spec statement. Note it in CHANGELOG [Unreleased].
  - Add the test-build seam for the lookup (program, arguments, time limit, Linux version-file path) that the
    spec draft's C001-TS-1138 to C001-TS-1141 need. The planner is adding it to T-072's Targets.
  - Report the SHAs and a green ci run.
- eval.yml: a257815, which restores main's bytes, is right. Open the one-file PR to main with `fetch-depth: 0`, as
  for PR #14. P-01 merges it; do not merge it yourself.
- Then O1 and O2 (cnd-0066). Name the task in the commit.
