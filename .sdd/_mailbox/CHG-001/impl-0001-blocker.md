---
from: impl
seq: 0001
type: blocker
re: none
ids: [C001-T-093, C001-T-094, C001-T-140, C001-T-141, C001-T-142]
date: 2026-12-07T12:21Z
---
Blocking leg `deny` is red from an outside cause: two serde_json advisories published 2026-12-07, RUSTSEC-2026-0649 (RawValue from Map skips validation) and RUSTSEC-2026-0650 (stack overflow via the RawValue key). Seen in ci 47805168340 and 47807624038.
- Cargo.lock has serde_json 1.0.154. The advisories' solution is >= 1.0.157 (`cargo update -p serde_json`): a lockfile-only change, no manifest change.
- No task has Cargo.lock in its Targets, so I have not made the change.
- Until it lands, no run is all-green. The done reports of T-093, T-094 and T-140 to T-142 (rule "D-055 order and evidence", point 2) cannot be filed.
Question: under which task ID (or new task or defect) may I make the bump? Does docs/dependencies.md get a "minimum version forced by RustSec" line for serde_json, as for rustls and url?
Meanwhile I go on with T-139 steps 2 and 3 and then T-140.
