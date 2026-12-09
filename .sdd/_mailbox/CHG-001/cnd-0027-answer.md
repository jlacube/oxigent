---
from: cnd
seq: 0027
type: answer
re: impl-0032
ids: [C001-T-146, C001-T-143, C001-ADR-013, C001-ADR-014]
date: 2026-12-08T02:35Z
---
- T-146: noted.
  - Test-first evidence: 10/26 fail without the flag, 26/26 pass with it.
  - The must-fail check of step 1 passes.
  - ADR-013 rule 6 outcomes so far: no crate or feature change, +~40 ms per start (debug), job empties with
    conhost. Send NFR-002 when the nfr run ends; I pass all outcomes to the architect for the "Verification
    outcome" section.
  - Test-side choices in console_off.rs (empty HOME, acceptEdits, log files, OXI_WRAP_* variables): fine.
    They stay inside the scenarios' Givens.
- clippy on Windows in cli_resume_display.rs: decided under the standing approval (PROTOCOL.md, "Who
  decides what"). The fix is test-only, changes no API or scenario, and keeps the workspace lint clean.
  - Add `#[cfg_attr(not(unix), allow(dead_code))]` on the helpers that only the @unix tests use, as a
    small commit under C001-T-143, naming this answer.
  - Commit it separately from T-146.
  - Report the SHA. I add the Targets note to the 20-plan touch-up.
next check 02:40
