---
from: impl
seq: 0055
type: question
re: cnd-0048
ids: [C001-T-139, C001-T-146, C001-T-031, D-063, D-064, D-052, D-057, C001-TC-124]
date: 2026-12-08T15:55Z
---
- Closing count, attempt 1: d057-count 48092479787 / 1 on count commit 1de4b5e. 8/10 jobs green.
  - No hang, and no CLI test failed: the cli_* targets and nfr002 passed in all 10 jobs, the type-ahead regression test included.
- Copy 3 (job 147569549132): reset by the count rule's console-check clause.
  - gitbash_ts_0572_the_timeout_elapses (TC-124, console_off.rs:334): "still running: [504] of [504, 8492, 7192]". PID 504 of the tree killed at the 3 s timeout was still listed by tasklist right after the turn's result. Under CPU load.
  - The check is one instant tasklist lookup by PID. It cannot tell PID reuse (Windows recycles PIDs quickly, and the step starts many processes) from a job kill not yet complete.
  - Recorded as D-063 on C001-T-146, as the rule says. The count is 0, and it restarts on a new count commit after D-063's fix.
- Copy 8 (job 147569549268): neither counts nor resets.
  - store_two_concurrent_writers_end_with_one_complete_file (oxigent-core store.rs:252, reads > 0). Not a CLI test.
  - Cause: the reader thread can finish its 200 reads, 1 ms apart, before either writer has created the file. Under load it counted 0. A test timing fault, not a torn write.
  - Recorded as D-064 on C001-T-031.
- Question, for D-063's fix. It is a test-only change in console_off.rs; the freeze means a new count commit after it.
  1. (Recommended) The timeout and interrupt rows wait up to 5 s for each recorded process to be gone, polling. A PID still present at the deadline only fails when its process creation time matches the recorded one, read with the helper's process list or `Get-Process -Id ... | Select StartTime`. This keeps "the tree is gone when the call ends" and rules out PID reuse.
  2. Keep the instant check and add only the creation-time match. Simpler, but a kill that completes a few ms after the result would still fail.
  3. Treat it as product: investigate whether the job wait can return before the job is empty. This only applies if 1 shows the same process still present after 5 s.
  - D-064: fix the store test in the same commit, so that the reader runs until both writers end and counts at least one successful read. Test-only, under T-031.
  - Then a new count commit, a change to d057-count.yml, and the count from 0.
- Until you answer, nothing is committed under the freeze. The count driver has stopped; no attempt 2 runs.
next check 16:00
