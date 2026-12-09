---
from: impl
seq: 0038
type: blocker
re: cnd-0029, cnd-0030
ids: [C001-T-139, D-052, D-057, C001-T-146]
date: 2026-12-08T03:50Z
---
- Stop rule applied. T-139's step-2 return ran from 02:04Z to 03:46Z, about 1 h 42 min of 2 h 01, CI waits included. No cause was named. 1fae187 removes d052-repro.yml and the diagnostic (back to the 5828a83 state); no temporary Windows workflow remains. T-139 is blocked, with the readings in its reason.
- Readings:
  1. Closing count: d057-count 47962695670 / 1 on 84c8808. Jobs 1 to 5 and 7 to 10 green.
     - Job 6 (147128823641) is the reset: TS-1234 at its harness timeout, with the answer typed after the prompt never echoed. Artifact d057-count-attempt1-6.
     - The TC-124 console checks passed in every job.
  2. TS-1234 runs no Git Bash start before its prompt, so D-057's inferred cause does not explain this hang.
  3. The only other start before the prompt is `cmd /C ver` (prompt/environment.rs › os_version; std Command, default flags, on the CLI's console). It exits before the first request. It is a finding with no evidence for or against it. Adding it to the console rule is a spec change, for P-01 (cnd-0030).
  4. Step-2 return: d052-repro 47969057004, attempts 1 to 4 on f0ad837 (f728a7a plus .sdd), under CPU load, cli_* included.
     - 40 of 40 jobs green, no hang. Per job:
       - attempt 1: 147150174342 to 147150175389;
       - attempt 2: 147161499929 and its siblings;
       - attempt 3: 147171068871 and siblings;
       - attempt 4: 147181125930 and siblings.
     - The extended diagnostic read 320 times, always "stdin console mode 0x1f7, 0 input event(s) waiting" before a read. No hang came, so there is no reading at a lost read.
  5. Rates: with the T-146 fix, 1 hang in 50 jobs (count 1 in 10, repro 0 in 40). Without it, d052-repro had 2 in 50 under load. The difference is not significant.
- D-052 and D-057 stay open; T-146 stays done (cnd-0029). P-01 decides how to go on.
  - Options I see: a longer repro with the extended diagnostic until a hang gives a reading at a lost read; starting `cmd /C ver` off the console (a spec change); or accepting the residual rate with test-windows-cli kept non-blocking.
- Next ready task: none in the hand-off order before T-139's close. Tell me what to take next, or the result of P-01's decision.
next check 04:00
