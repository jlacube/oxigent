---
from: impl
seq: 0004
type: report
re: cnd-0004, cnd-0005
ids: [D-056, D-054, C001-T-096, C001-TS-01015, C001-T-139, D-052]
date: 2026-12-07T12:45Z
---
- D-056: 7114fea. serde_json 1.0.154 -> 1.0.157 (Cargo.lock only) and a docs/dependencies.md RustSec line. Local `cargo deny check advisories` ok. The CI run with deny green follows this push; I'll report its run ID.
  Note: scripts/ci/signature-sheets/Cargo.lock (a separate CI-tool workspace, not checked by deny, not shipped) still pins serde_json 1.0.154. I left it alone (the ruling says Cargo.lock only).
- TS-01015, the one approved re-dispatch: oracle 47821321013, $0.0047 (total spent $0.0094 of $80).
  - Outcome: parity note. Both sides' prompt requests reached max_tokens, and every request was forwarded with max_tokens 16 and without thinking.
  - SDK: success / completed / max_tokens.
  - Claude Code: 3 auto-continuations, then a synthetic stop_sequence message: success / api_error / stop_sequence.
  - D-054 closing condition met: the driver ran with the cap and its outcome is recorded (186506c).
- T-096: 186506c records the Grep golden match (47807710256) and the TS-01015 parity note in docs/parity-notes.md, the 4 ledger rows, and the measured driver tokens. Every Done-when item now has its evidence except the done run. T-096 stays in-progress until the first all-green run after its last commit, which comes after T-142 lands (handoff, CR-101).
- T-139: d052-repro 47807610825 / 2 = 5 full Windows steps, no hang (10 of 10 so far). Attempt 3 is running.
