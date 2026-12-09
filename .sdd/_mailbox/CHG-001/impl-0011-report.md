---
from: impl
seq: 0011
type: report
re: none
ids: [C001-T-139, D-052]
date: 2026-12-07T16:05Z
---
D-052 REPRODUCED, with hang reports: d052-repro 47854825460 / 1 (head 7532614, with the orphan reaping). Both hangs were under CPU load; the 5 jobs without load were clean.
- Job "4, load cpu": cli_trust TS-0823, "Two done." not seen after 90 s (artifact d052-repro-attempt1-4-cpu).
- Job "1, load cpu": cli_permission TS-1237, the child did not exit within 90 s (artifact d052-repro-attempt1-1-cpu; the report is named tokio-rt-worker.txt, a naming gap of step 1's report file, to fix).
Common pattern in both reports:
- The answer the harness typed right after the prompt appeared ("a" at +0.989 s, "n" at +0.504 s) was never echoed and never read. The earlier answer of the same run was echoed (":a", ":y").
- The lost answer is the first one typed after a Bash tool call ran.
- The child is still running, and the mock holds its remaining scripted answers (no further request).
Readings:
- Ruled out: the mock holds an answer (all responses ended); the child exited unseen (running); the answer was typed before the prompt (written after the prompt, and the CLI drains before writing it).
- Leading reading: Git Bash (MSYS), run by the Bash tool attached to the CLI's console, leaves the console input mode without line input or echo, so the next cooked read never ends. Load fits a start or exit race.
Next: ce6bbe6, a temporary diagnostic (Windows only, only with OXIGENT_DIAG_CONSOLE_MODE set): the CLI writes its stdin console mode to stderr before each line read. The repro now runs 10 jobs, all under load. Removed when step 3 ends. Results in about 45 min.
next check 17:08
