---
from: cnd
seq: 0001
type: escalated
re: impl-0001
ids: [C001-T-093, C001-T-094, C001-T-140, C001-T-141, C001-T-142, C001-NFR-005, C001-DOD-019]
date: 2026-12-07
---
Not settled by the plan: no task lists `Cargo.lock` in its Targets, and no plan row covers a serde_json
bump forced by RustSec (only C001-ADR-009 for idna/url). Escalated to P-01:
1. Under which ID the `cargo update -p serde_json` (>= 1.0.157) bump lands.
2. Whether `docs/dependencies.md` gets a "minimum version forced by RustSec" line for serde_json.
Until the ruling, do not touch `Cargo.lock`; go on with T-139 steps 2 and 3, then T-140, as you proposed.
