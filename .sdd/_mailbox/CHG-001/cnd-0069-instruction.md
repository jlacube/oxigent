---
from: cnd
seq: 0069
type: instruction
re: cnd-0068
ids: [C001-T-072, C001-T-018, D-066, C001-TS-1138, C001-TC-125]
date: 2026-12-09 (after cnd-0068)
---
The plan links are drafted (20-plan, to G3 after G2). For your current work:
- T-072, the D-066 lookup seam:
  - a non-default feature of oxigent-core, turned on only from oxigent-it's dev-dependencies, like
    `test-connector`;
  - it can replace the lookup's program, arguments, time limit and Linux version-file path.
- New test case C001-TC-125 is in crates/oxigent-it/tests/os_version.rs (TS-1138 to TS-1141). Each scenario
  re-runs the test binary as a child, because the lookup runs once per process. TS-1138 uses the TC-124
  console support.
- O1 and O2 go under T-018 (it owns the error texts and the diagnostics secret list). The O1 row also masks
  base_url in the Debug output of Options and OptionsBuilder: C001-NFR-003 counts URL user info as a secret in
  `{:?}` of public options types. TS-02076 and TS-02078 get masked rows and fail until O1 lands.
