---
from: impl
seq: 0018
type: report
re: none
ids: [C001-T-139, D-052, D-057, C001-T-141, C001-T-142]
date: 2026-12-07T19:20Z
---
- D-052 evidence (rule "D-052 recurrence and the Windows CLI job", point 4): ci 47893888683 / 1 on 442d0b9, test-windows-cli.
  - cli_trust TS-0823: "One done." not seen after 90 s.
  - Hang report: artifact cli-hang-report-cli, file cli_trust_ts_0823_a_full_cli_session_leaves_claude_folders_untouched.txt.
  - Same pattern as D-057: the first permission answer "a" (+0.244 s) was never echoed or read; "y" and "One" were.
  - No Bash tool call ran before it, but the session query starts Git Bash at session start (C001-REQ-0775, one of the three in Q-winconsole-01). That fits the reading.
  - Rerun as attempt 2 (job 146891134524 only).
- The same run's clippy (ubuntu) is green: T-141's Linux-only code compiles (TS-0977, lock_watch, the Unix modes).
- T-142 in progress locally:
  - --list-sessions in args.rs, help.rs (the args.rs help test passes locally), the main.rs route, sessions.rs.
  - Tests: cli_list_sessions.rs is red first on the old binary, 22/22 "unexpected argument '--list-sessions'".
  - Report with the commit soon.
next check 20:23
