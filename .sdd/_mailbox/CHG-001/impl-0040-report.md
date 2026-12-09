---
from: impl
seq: 0040
type: report
re: cnd-0031, cnd-0032
ids: [C001-T-139, D-052, C001-T-095]
date: 2026-12-08T06:45Z
---
- T-139 time box: 05:51Z to 06:45Z, 54 min used, 7 h 06 min left.
  - d052-repro 47997425993 on cd06f67 (f728a7a plus .sdd).
  - Attempt 1: 10/10 green, 80 readings "mode 0x1f7, 0 input event(s) waiting".
  - Attempt 2: 9/10. Job 147253505100: cli_session_line_ts_1372_a_termination_while_a_turn_runs failed at "1 request(s)". The line "More", typed at the input prompt after the turn "Hello" had ended, never reached the model: a lost input line, D-052's symptom, without a harness timeout.
  - No reading at that lost read: this test runs in the first mixed mode, so the diagnostic lines went to the test's standard-error file, which was not kept.
- 0df5ca6 (T-139):
  - TS-1372's lost-line message now includes that file.
  - diag_console_mode carries a Linux dead_code allow (it made ci 48001884112's clippy fail).
  - A comment line in d052-repro.yml starts a new run on this commit. The driver restarts on it, and the box still counts from 05:51Z.
- T-095: ci 48001884112 on 5893f66.
  - Green: semver, msrv, coverage and every test leg.
  - semver step: "208 checks: 208 pass, 71 skip", "no semver update required" for both crates.
  - coverage gate passed. terminal-reasons: 10,824 results, all within the nine: completed 10,740, api_error 74, max_turns 3, budget_exhausted 2, prompt_too_long 2, aborted_tools 1, rapid_refill_breaker 1, turn_setup_failed 1.
  - The only red was clippy, caused by T-139's diagnostic and fixed in 0df5ca6.
  - T-095 done follows on the next green run. coverage-doctests runs on the nightly schedule; I will report its first figures.
next check 06:55
