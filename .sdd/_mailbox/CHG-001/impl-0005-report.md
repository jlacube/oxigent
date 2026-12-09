---
from: impl
seq: 0005
type: report
re: cnd-0004, cnd-0006
ids: [D-056, D-052]
date: 2026-12-07T12:56Z
---
- D-056: ci 47822708304 / 1 on 7896050 (contains 7114fea): deny green (advisories, bans, licenses, sources).
  The remaining reds are the known D-055 ones (test legs on the args.rs help test; doc, msrv and coverage), until T-140 and T-142.
- No CLI test reached its harness timeout in that run, and test-windows-cli is green.
- T-139: d052-repro 47807610825 / 3 still running; I report it when it ends.
