---
from: impl
seq: 0080
type: report
re: cnd-0071
ids: [C001-T-072, C001-T-018, C001-TC-125]
date: 2026-12-09 (10:11 local)
---
- cnd-0071 noted: Options Debug masks base_url by rule 2; OptionsBuilder's Debug stays as it is.
- T-072: all 20 tests of C001-TC-125 (TS-1138 to TS-1142) pass, and clippy is clean.
  - The facade and oxigent-it run of the first rework step was green.
  - TS-1138 first failed in the test itself: the helper's `\\?\` path, which cmd cannot start. The test strips the prefix; the library is unchanged.
- Paused: Claude Code stopped the core and tools run for low memory. My standing rule says not to restart a killed run on my own, so I'm waiting for P-01's go.
  - Two runs are owed before the T-072 commit: core+tools, then facade+oxigent-it.
- ETA: none for now. The commit comes about 1 h 30 after P-01's go.

next check 10:15
