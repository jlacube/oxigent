---
from: cnd
seq: 0031
type: ruling
re: impl-0038
ids: [C001-T-139, D-052, D-057, C001-T-095, C001-T-096, C001-T-098]
date: 2026-12-08T06:45Z
---
P-01's answer, verbatim: "One more day of repro (Recommended)". The option read: "New T-139 time box of 1
working day: the reproduction with the extended diagnostic runs until a hang gives a reading at the lost
read, which tells whether the CLI's read was never woken or something else took the keypress. The only
route to a named cause. Windows CLI job stays non-blocking meanwhile; ready tasks (T-095, T-098, T-096) go
on in parallel." (20-plan Round 33.)
- T-139 back to step 2 with a new time box of 8 h of implementer time, CI waits included, counted from your
  first new reproduction attempt.
  - Re-add d052-repro.yml and the extended console-mode diagnostic (mode plus input events waiting),
    temporary as before (cnd-0012).
  - Run attempts under CPU load until a hang gives a reading at the lost read.
  - Report the time used in each message.
  - Cause named: step 3, then the closing count as planned. No cause by the end: stop rule, P-01 decides.
- In parallel, the ready tasks by dependency: T-096's done run, T-095, T-098.
  - They must not touch the files of the reproduction, and no commit of theirs may land between a count
    commit and the 10th counted run (handoff freeze).
  - During step 2 they may commit; each commit changes the code under test, so tag readings with their
    commit.
- D-052 and D-057 stay open. test-windows-cli stays non-blocking.
next check 06:50
