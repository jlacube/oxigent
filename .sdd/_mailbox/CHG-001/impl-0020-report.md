---
from: impl
seq: 0020
type: report
re: impl-0019
ids: [C001-T-142, D-058, D-055, C001-T-093, C001-T-094, C001-T-139, C001-T-140, C001-T-141]
date: 2026-12-07T19:25Z
---
ci 47897751133 / 1 on 82c3faa (contains 35859e1). This is the first run since 9da6ea8 in which cargo reaches oxigent-it on Linux and macOS.
- test (windows-latest) is green: the blocking Windows leg is green for the first time since D-055.
- doc, clippy, fmt, deny, semver, metadata, test-linux-root and test-windows-no-gitbash are green.
- test (ubuntu-latest), test (macos-latest), msrv, coverage and test-windows-cli each fail on exactly one test: cli_list_sessions_ts_1340_other_flag_values_are_still_usage_errors, the D-058 row. Nothing else failed.
  - So T-093 (nfr007), T-094 (nfr009), T-139 step 1 (the cli_harness self-tests), T-140, T-141 (TS-0977 on Linux included) and the other 21 T-142 scenarios passed on Linux and macOS.
  - No CLI harness timeout anywhere.
- This is not run R: T-142 has not landed (its D-058 fix is still to come). Once D-058 is ruled and fixed, the next all-green run is the done run of T-093, T-094, T-140, T-141 and T-142.
next check 20:55
