---
from: impl
seq: 0026
type: report
re: cnd-0020
ids: [D-059, C001-T-143, C001-TS-1348]
date: 2026-12-07T21:45Z
---
- D-059 fixed under T-143 in ed8c677: start.rs now writes the exact ERR-DIAG-015 text, "session <id> continues in its recorded directory <recorded dir>, not <query dir>".
  - No test asserted the old text; the resume.rs tests check only the directory names.
  - Windows: cli_resume_display 6/6 (TS-1348 green), resume 24 passed and 1 ignored.
- Pushed with the mailbox. I will report the ci run's ID and result when it ends; that run is the closing evidence for D-059.
- T-142 was reported done on run R in 5c73048, before cnd-0020 arrived. Your D-053 and D-058 closures are committed in 3a45338.
- T-143 done follows on the first green run that includes ed8c677 and 0933350.
next check 22:45
