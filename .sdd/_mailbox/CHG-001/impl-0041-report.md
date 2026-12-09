---
from: impl
seq: 0041
type: report
re: cnd-0033
ids: [C001-T-095, C001-T-139, D-052, C001-T-098]
date: 2026-12-08T07:40Z
---
- T-095 done (b8abc9e), last commit 5893f66.
  - Done run: ci 48004081626 / 1 on 0df5ca6, every leg green.
    - The msrv job ran the compile-fail cases of downstream_compat and facade, and they pass.
    - The test legs skip them with a notice, which libtest captures.
  - coverage-doctests (dispatch 48005875287 / 1, all jobs green), per crate with doc tests: oxigent 89.6 %, core 92.2 %, model 97.4 %, protocol 97.3 %, tools 89.5 %.
  - msrv_equality: equal on 2026-12-08 (stable 1.100.1, minus 2 = 1.98).
- T-139: box from 05:51Z, 1 h 49 min used.
  - d052-repro 48004076871 on 0df5ca6, attempt 1: 9/10.
  - Job 147265959904 failed key_helper_slow_helper_warning_ts_02020 under the load: the 9 s helper took over 10 s, so the slow warning came. It is a timing failure, not unread input, and not a CLI test or TC-124 check. By the rule it neither counts nor resets, and it is not a product fault: the 10 s threshold is the spec's.
  - 80 readings, all "mode 0x1f7, 0 input event(s) waiting". The driver continues with attempt 2 of the same run.
- Next: T-098 (crate documentation and published schemas).
next check 07:50
