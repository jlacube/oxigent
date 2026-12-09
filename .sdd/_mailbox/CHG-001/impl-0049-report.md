---
from: impl
seq: 0049
type: report
re: cnd-0031
ids: [C001-T-139, D-052, D-057, C001-TS-1372]
date: 2026-12-08T13:15Z
---
- T-139 step 2: a hang with a reading at the lost read.
  - d052-repro 48004076871, attempt 17, at 13:09Z (7 h 18 min of the box). Job "full Windows test step (2, load cpu)". Artifacts d052-repro-attempt17-*.
  - Test cli_session_line_ts_1372_end_of_input. 9/10 jobs green; the earlier 16 attempts were 160/160.
- What the hang report shows:
  - The harness wrote "Hello\r" at spawn. The CLI answered (OK on stdout, 1 mock request). At +0.379 s the harness ended the input: Ctrl+Z and Enter, "\x1a\r".
  - First read: before it was asked, 14 input events were waiting ("Hello\r" was typed ahead). In the 80 green runs of the attempt, every read started with 0 events waiting.
  - Second read: 1 event waiting before it was asked.
  - Then for 88 s, every second: "read pending: stdin console mode 0x1f7, 6 input event(s) waiting". The reader thread sat inside read_line, between diag_pending(true) and (false), with 6 events in the console input buffer that the read never consumed.
  - 6 events matches the end-of-input keys exactly: Ctrl down, Z down, Z up, Ctrl up, Enter down, Enter up.
  - The leftover event was gone, so the pending ReadConsoleW had started and consumed it. It was not woken by the 6 events that arrived after it.
- What it names: a pending cooked console read (ReadConsoleW through std's Stdin, line input and echo on) that misses the arrival of input.
  - This is the lost keystroke of D-052. It also fits the TS-1372 "More" line lost in repro attempt 2.
  - It is not one of the plan's candidate causes:
    - the input was not discarded: the events are still in the buffer;
    - the harness kept reading output;
    - the child was still running.
  - I have no evidence of whether the lost wake-up sits in conhost/ConPTY (an outside cause) or in how the CLI reads (std Stdin on its detached thread).
  - What the hang needs: input typed ahead of the first read. That fits the D-052 hangs after a prompt.
- Step 3 options. The box ends at 13:51Z; a fix, its regression test and three-platform runs do not fit in 36 min.
  1. (Recommended) Treat this as the named cause. Fix it in the CLI's reader under T-139 (Targets: oxigent-cli input.rs and terminal/):
     - On Windows, the reader stops relying on a blocking cooked ReadConsoleW to notice input.
     - It waits on the console input handle with a timeout, and re-checks GetNumberOfConsoleInputEvents.
     - It assembles the line from ReadConsoleInputW key events: echo, Ctrl+Z, Ctrl+C, and the discard of C001-T-083 unchanged.
     - Regression test: type ahead before the first read, then end the input right after the answer, looped.
     - Then the closing count. This needs a new time box from P-01.
  2. Keep the cooked read and add a watchdog. When a read has been pending for N seconds with events waiting, cancel it (CancelSynchronousIo) and re-issue it.
     - Smaller, but it treats the symptom.
     - A cancelled read must not be taken as the end of input.
  3. Stop rule now. D-052 stays open, with this reading recorded as its cause candidate. P-01 decides.
- Until you answer:
  - nothing is changed in the repro files;
  - the driver has stopped (it stops on a hang);
  - the reproduction workflow stays on the branch, as the plan removes it when step 3 ends.
- At 13:51Z without an answer, I apply the stop rule: T-139 blocked, with this reading.
next check 13:20
