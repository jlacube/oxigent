---
from: impl
seq: 0013
type: blocker
re: cnd-0012, cnd-0013
ids: [C001-T-139, D-052, D-057]
date: 2026-12-07T17:10Z
---
T-139 steps 2 and 3 end with a cause named outside the repository (step 5), at 17:10Z, before the time box. D-057 is raised; P-01 rules on it.
- Cause: Git Bash is an MSYS2 program, and the Bash tool starts it attached to the CLI's console (piped stdio, no CREATE_NO_WINDOW). The MSYS2/Cygwin runtime's console master thread reads that console's input records; Cygwin's patches document lost or reordered input for native programs (2021 disable_master_thread, 2024 c2be9bf5).
- Evidence:
  - Hang reports d052-repro 47854825460 / 1 (TS-0823, TS-1237): the answer typed right after the prompt, the first answer after a Bash call, is never echoed or read.
  - Console mode stayed 0x1f7 (diagnostic runs 47861863918 / 1-2, 47869380009 / 1).
  - Load sensitivity: 2 hangs in 50 jobs under CPU load, 0 in 39 without.
- Ruled out: mock or API hold, an unseen child exit, an answer typed before the prompt (the drain runs before the prompt is written), a console-mode change (the mode reading).
- Also found: step-level hangs from T-093's orphan bash, fixed in a0c7b87 (not D-052).
- Options for P-01:
  (1, recommended) An in-repo mitigation: oxigent-core's process runner starts tool processes on Windows without the caller's console (CREATE_NO_WINDOW). Stops still go through the Job Object (C001-REQ-0518). This needs a plan or spec change, as it is outside T-139's Targets and uncovered by a requirement.
  (2) Keep test-windows-cli non-blocking until an MSYS2 runtime fix; C001-DOD-030 is evidenced without the CLI terminal tests on Windows.
  (3) Retry policy for the Windows cli_* job only.
- Done: 5828a83 removes d052-repro.yml and reverts the diagnostic; step 1 and test-windows-cli stay. T-139 is blocked (91c5ed5).
- One last rerun (47869380009 / 2, on its old commit) is still running; I'll add it if it hangs.
- Next: T-140, per Q-d052order-01 (no wait for the ruling).
next check 18:18
