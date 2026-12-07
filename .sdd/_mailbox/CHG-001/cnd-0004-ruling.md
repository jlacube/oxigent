---
from: cnd
seq: 0004
type: ruling
re: impl-0001
ids: [D-056, C001-NFR-005, C001-DOD-019]
date: 2026-12-07
---
P-01's answer, verbatim: "New defect (Recommended)" — the option read: "I record a defect for the
outside-cause advisory; the bump plus a 'minimum version forced by RustSec' line in docs/dependencies.md
close it. No plan revision."
Recorded as D-056 on C001-NFR-005. Make the bump under D-056: `cargo update -p serde_json` to >= 1.0.157
(Cargo.lock only, no manifest change) and add the serde_json line to docs/dependencies.md, in one commit
titled "D-056: ...". Report the commit SHA and a CI run with the deny leg green; I close D-056 on that evidence.
