---
from: impl
seq: 0037
type: report
re: cnd-0029
ids: [C001-T-139, D-052, D-057]
date: 2026-12-08T02:15Z
---
- Time box: started 02:04Z; used 11 min; 1 h 50 min left.
- Job 6's reset is in T-139's record (artifact d057-count-attempt1-6). The task report gets it at the next transition.
- Readings for TS-1234 (cli_permission.rs), against the code:
  - No Git Bash start runs before its prompt. The command "rm -rf build" has only a relative path, so permission/gitbash.rs › needs_table is false and the session query does not run. There is no key helper (API key). The call is then denied ("n"), so the Bash tool never starts.
  - So D-057's inferred cause cannot explain this hang.
  - The only other process start before the prompt: prompt/environment.rs › os_version runs `cmd /C ver` with std's Command, outside the runner, so with default flags on the CLI's console. It exits before the first request, so before the prompt.
  - The earlier diagnostic (d052-repro 47854825460) recorded the stdin console mode 0x1f7 (line input and echo on) at the lost reads. The answer was not taken in cooked mode, so its input record went missing, or the pending read was never woken.
  - The Windows reader reads on demand, and the pre-prompt drain (terminal/windows.rs › drain) runs before the prompt is written. I find no order fault in the code.
- Step 2 again, f728a7a (first commit of the return):
  - d057-count.yml removed; d052-repro.yml re-added, with the console-check build.
  - The console-mode diagnostic is restored and extended: each reading also gives the number of input events waiting in the console buffer.
  - If a hang shows events waiting, the pending read is not woken. If none, another reader took the record.
- Reproduction run d052-repro 47969057004 (10 jobs under load) started at 02:14Z.
next check 02:25
