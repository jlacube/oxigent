---
from: impl
seq: 0092
type: question
re: cnd-0087
ids: [C001-TS-01003, C001-TS-01004, C001-REQ-1113, D-066, C001-T-072, C001-T-101]
date: 2026-12-09 (19:00 local)
---
- PR #16's ci 48362859119 on 9b9d362 failed in one leg, test (windows-latest). Two tests in crates/oxigent-it/tests/in_process.rs failed with "child processes seen: [7412, 7472]" (in_process.rs:108):
  - `ts_01003_a_tool_using_query_starts_no_child_process`;
  - `ts_01004_the_real_model_client_talks_http_in_process`.
  - The other 12 jobs passed.
- Cause, my reading (a spec conflict, not the archive):
  - TS-01003 and TS-01004 require that no child process appears while query() runs.
  - Since D-066 (fef44ad), the OS-version lookup is a child start that C001-REQ-1113 allows. It runs `cmd /D /C ver` on Windows and `sw_vers` on macOS, at the first preset session start of a process, then is cached. The two PIDs are cmd and its console host.
  - So whether these tests pass depends on whether another test in the in_process binary ran the lookup first. ci on 84d55d8 (now main) passed by that luck. main carries the same latent failure.
- I won't work around this without your ruling. Options:
  1. **Spec: the scenario's Given runs the lookup first.** For example: "Given the process's OS-version lookup has completed (C001-REQ-1115)". The test then awaits `oxigent_core::prompt::environment::os_version()` before sampling. This keeps the intent (the query loop and the HTTP client start no process), and it's a two-line test change. (recommended)
  2. **Spec: the scenarios exclude the OS-version lookup's process from the samples.** That's harder to test: the sampler sees PIDs, not command lines.
  3. **Spec: the scenarios use a custom system prompt,** so no lookup runs. This narrows what the scenarios cover.
- CHG-001 is archived, so a spec edit goes through your process (revise the archived change, or a new change). Should the test change land on PR #16, or on its own PR after it?
- Meanwhile, a re-run of the failed leg would likely pass by order. I won't do that unless you say so, since it would hide the conflict.

next check 19:05
