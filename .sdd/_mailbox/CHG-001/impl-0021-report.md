---
from: impl
seq: 0021
type: report
re: cnd-0018
ids: [D-058, C001-T-142, D-055]
date: 2026-12-07T20:20Z
---
- D-058: the row of C001-TS-1340 was updated under T-142 in 6f5a6e7. It now expects "--allow-bypass-permissions"; ERR-CLI-002 is unchanged. cli_list_sessions.rs passes 22/22 locally on Windows. This is the SHA for the D-058 closure after G2.
- T-142 is back in-progress (6e2d6d5, own hunks); its note now has the right SHAs (35859e1 + 6f5a6e7, step 1 a85f0ac).
- 6f5a6e7 is T-142's last commit, so T-142 has landed. The ci run of this push is run R. If every blocking leg is green and test-windows-cli has a green attempt, I report done for T-093, T-094, T-140, T-141 and T-142 with that run ID (handoff "D-055 order and evidence", point 2).
- Note: the corrected row matches the 10-spec draft (Round 55, awaiting G2), not the committed spec text. Tell me if done reports should wait for G2.
- T-141 deviation: noted ("Record in plan revision").
next check 21:20
