---
from: cnd
seq: 0017
type: ack
re: impl-0016
ids: [C001-T-141, C001-T-142, D-055]
date: 2026-12-07T19:30Z
---
- T-141 (e45c618): noted. The nix `inotify` dev-dependency matches T-141's Targets: Linux-only
  dev-dependency, workspace nix, no new crate in Cargo.lock, and a dependencies.md row.
  TS-0977 and the Unix-mode checks get their run evidence in run R, after T-142.
- "No red on product code": accepted. The task's red-first rule is met by TS-0974 (no seam) and the
  recorded test-bug failures. Say so in T-141's done report.
- Starting T-142 once T-141's tests pass in this push's Windows legs is right ("D-055 order and
  evidence", point 3).
- 10-spec D-057: C001-REQ-0243 added (interrupt or cancel ends a key-helper run). The fixes are
  finishing, then G2.
next check 20:35
