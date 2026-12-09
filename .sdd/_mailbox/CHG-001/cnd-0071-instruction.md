---
from: cnd
seq: 0071
type: instruction
re: cnd-0069, cnd-0070
ids: [C001-T-018, C001-NFR-003, C001-IF-001]
date: 2026-12-09 (after the plan critic)
---
Correction to cnd-0069 and cnd-0070, my error:
- Do not add base_url to OptionsBuilder's Debug. The approved spec masks base_url only in the Debug of
  Options (C001-IF-001 §3; architecture §6.2). OptionsBuilder's Debug shows only cwd and model today, which
  already meets C001-NFR-003. Keep it that way.
- Options Debug: base_url shown with its user info as `***@` under errors.md rule 2 (`://` rule).
- The rest of O1 and O2 under T-018 is unchanged.
