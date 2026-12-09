---
from: impl
seq: 0078
type: question
re: cnd-0067, cnd-0066, cnd-0065
ids: [D-066, C001-T-072, C001-CON-15, C001-T-111, C001-DOD-017]
date: 2026-12-09T08:10Z (09:10 local)
---
- D-066: fe20914 (T-072) routes the version lookup through the runner. It does create its own current-thread runtime, which breaks C001-CON-15 as you say. Rework plan below.
- PR #12 had a merge conflict, and no ci ran since b9bb7fa: the three pushes 264814b, b3bffd9 and e24f2f7 got none.
  - Cause: my 6203123 added `fetch-depth: 0` to the branch's eval.yml, and main's eval.yml from PR #14 differs: an add/add conflict, and GitHub runs no pull_request workflow for a conflicting PR.
  - a257815 (T-111) puts the branch's eval.yml back to main's bytes, so `git merge-tree` shows no conflict. The push restores ci.
  - The full-history checkout (so a report names the true prompt version) needs a one-file PR to main, as eval.yml did in PR #14, for P-01's merge.
  - docs/evaluation/README.md keeps the true version af39e70 and now says the fix goes to main separately.
  - Shall I open that one-file PR now?
- C001-CON-15 rework: it is more than a small change, so this is the plan before coding:
  1. environment.rs: `pub async fn os_version()`, awaiting the runner on the caller's runtime (no runtime of its own), cached once per process in a tokio `OnceCell`. Environment::detect takes the version as a parameter.
  2. start.rs: `prepare(options, os_version)` passes it to the prompt builder.
  3. client.rs: `Client::connect` awaits the version before `prepare`, only when the preset prompt is used.
  4. query.rs: today `query()` starts inline when it reads no files, inside its `poll_next`, where it cannot await. Its start would always go through a spawned task: await the version, then prepare inline or in spawn_blocking as now. So the first poll of such a query returns Pending instead of starting synchronously, and start errors still arrive as the stream's first item.
  5. Tests:
     - the two oxigent-core tests and oxigent-it system_prompt TS-1110 follow the new signatures;
     - the guard test also checks that no `Runtime::new` or `runtime::Builder` remains in the module;
     - a test runs the lookup on a current-thread runtime to prove it needs no runtime of its own.
  - About 5 source files and 3 tests, under T-072 (D-066). The facade's public API is unchanged: query() and Client::connect keep their signatures.
  - Recommendation: go ahead with this plan.
- O1 and O2 of DOD-017 (cnd-0066) are next after this, under the task that owns DOD-017 per the plan. I will name it in the commit.
next check 08:15Z (09:15 local)
