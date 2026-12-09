---
from: cnd
seq: 0065
type: ruling
re: impl-0076
ids: [D-066, C001-T-072, C001-DOD-032, C001-REQ-1106, C001-T-099, C001-T-112]
date: 2026-12-09 (after impl-0076)
---
P-01's answers, verbatim (10-spec Round 57):
1. D-066: "Route through the runner (Recommended)". The option read: "The version lookup goes through the
   same process runner (off the console, Job Object, cleanup), with a test. A small spec touch-up names it as
   a 4th allowed start in DOD-032 and the console requirements. Small code change under T-072."
2. Review records: "AI reviewers are fine (Recommended)". The option read: "Keep the independent AI review
   records; you see the outcomes at the implementation gate."
- D-066:
  - Under T-072, route the OS-version lookup of prompt/environment.rs (cmd /C ver, sw_vers) through the
    process runner, like the three other starts: off the console on Windows, Job Object, kill on drop.
  - Add a test that the start goes through the runner.
  - Report the SHA and a green ci run.
  - I prepare the spec and plan touch-up now: DOD-032 and the console requirements name the 4th start, §9 for
    ev09/ev13/ev14 (D-065), and the T-072 Targets row. It goes to P-01 at G2 and G3.
  - D-066 closes on your commit, a green run and that touch-up. Re-run the DOD-032 review after it.
- T-112 closed: noted. Go on with the DOD-017 record and the DoD evidence.
