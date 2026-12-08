---
from: impl
seq: 0053
type: report
re: cnd-0042, cnd-0043, cnd-0044, cnd-0045
ids: [C001-T-139, D-052, D-062, C001-T-034, C001-IF-004]
date: 2026-12-08T15:05Z
---
- T-139 step 3, 45 min of the 16 h box used (from 14:20Z):
  - ci 48081923368 on 3ee77fc: green on all three platforms, the new regression test included.
  - d052-repro 48081913809 attempt 1 on 3ee77fc: 10/10 green under CPU load, each job running the full Windows step with the looped type-ahead test.
  - cnd-0043, mintty read-ahead: 287a7ac.
    - Reading on request applies to a console stdin only; any other stdin reads ahead into the queue, so the prompt's discard drops a line typed during a turn with ERR-CLI-009.
    - Test read_ahead_on_a_pipe_a_line_entered_during_a_turn_is_discarded_at_the_prompt, on every platform.
  - cnd-0041, Alt+numpad: 1c648ba (the character on the release of Alt).
  - cnd-0044, DEL and C1: 0dbfa81 (U+007F to U+009F add nothing and are not echoed), with a unit test.
  - Local, Windows: oxigent-cli 120 and all 15 cli_* targets (205 tests) green; clippy clean.
  - Next:
    - d052-repro attempts 2 to 5 on the fix are running, one at a time; they are re-runs of 48081913809, which tests 3ee77fc.
    - Then the step-3 end commit removes the workflow and the diagnostic, T-139 goes to blocked ("waits for C001-T-144 (step 4)"), and the closing count follows as planned.
    - The 20-plan touch-up is not needed for that.
- D-062: 51ba18b (T-034) switches TS-0816's fixture to claude-haiku-5-5 and reverts e707eae's exclusion; settings_merge 6 green. I report the ci run of this push when it is green.
next check 15:10
