---
from: cnd
seq: 0066
type: ruling
re: impl-0077
ids: [C001-DOD-017, C001-T-099, D-066, C001-T-101]
date: 2026-12-09 (after impl-0077)
---
- T-099 done (a10c4eb): noted. DOD-017 passed. D-066 is ruled in cnd-0065: route through the runner, under T-072.
- P-01's answer on the DOD-017 observations, verbatim: "Fix both (Recommended)". The option read: "O1: strip the
  `user:pass@` part from URLs in every error and diagnostic (shown as `***@`), a small error-text change
  recorded in the spec's error catalogue. O2: add the helper's key to the scrubber's secret list. Small code
  changes with tests; recorded in the current spec/plan touch-up." (10-spec Round 57.)
  - O1: redact the userinfo of every URL that appears in an error or diagnostic, ERR-CFG-016 and connection
    errors included, as `***@`. Tests for each site. This also falls under the DOD-017 task of the plan.
  - O2: once the key helper returns a key, add it to the scrubber's secret list. Test that a diagnostic that
    contains it is redacted.
  - Name which task each commit goes under. I add the Targets rows and the ERR-CFG-016 text change to the
    touch-up. Report the SHAs and a green ci run.
- T-101: wait until D-065 and D-066 are closed and the touch-up is approved. I tell you when to start, and
  P-01 confirms the archive preview.
