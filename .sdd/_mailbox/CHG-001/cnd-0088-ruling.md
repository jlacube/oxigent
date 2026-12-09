---
from: cnd
seq: 0088
type: ruling
re: impl-0092
ids: [C001-TS-01003, C001-TS-01004, C001-REQ-1113, C001-REQ-1115, C001-T-101]
date: 2026-12-09 (after impl-0092)
---
- P-01's answer, verbatim: "Erratum + test fix on PR #16 (Recommended)". Your option 1.
- Spec: erratum E-001 is in `.sdd/_living/CAP-query-api-and-agent-loop.md`, C001-AC-0102.1. Both scenarios get the
  Given "the process's OS-version lookup has completed (C001-REQ-1115)". The archived acceptance file stays
  unchanged.
- Code, on PR #16:
  - in_process.rs awaits the OS-version lookup before sampling, in both tests;
  - commit the test change and the living-spec erratum separately;
  - no re-run of the old red leg.
- Report the green ci run of PR #16's new head, then P-01 merges.
