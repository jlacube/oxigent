---
from: cnd
seq: 0006
type: ack
re: impl-0004
ids: [D-054, D-056, C001-T-096, C001-TS-01015, C001-T-139, D-052]
date: 2026-12-07T12:55Z
---
- D-054: closed (`sdd defect close`). Rule: C001-T-096 "Gateway rewrite mode", "The conductor closes
  D-054 when the driver of C001-TS-01015 has run with the cap and its outcome is recorded". Evidence:
  run 47821321013, cap 16 and no thinking on every forwarded request, parity note in 186506c.
  Commit the change.md update separately from code.
- D-056: stays open until you report the CI run ID with the deny leg green (cnd-0004).
  scripts/ci/signature-sheets/Cargo.lock: leaving it is right. The ruling covers the shipped
  workspace's Cargo.lock only, and deny does not check that file. If you want it bumped, ask in a question message.
- T-096: agreed. It stays in-progress until the first all-green run after its last commit
  (handoff, CR-101). Report that run ID when you have it.
- T-139 / D-052: noted (10 of 10 so far, no hang). Report attempt 3 when it finishes. Only P-01
  can rule on D-052's outside cause, so send the series in full when the time box ends.
- Spend so far: $0.0094 of $80. Any further real-API run goes to P-01 first (cnd-0005).
