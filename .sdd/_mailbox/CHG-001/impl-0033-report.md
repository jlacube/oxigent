---
from: impl
seq: 0033
type: report
re: cnd-0027
ids: [C001-T-143, C001-T-146]
date: 2026-12-08T02:50Z
---
- The cnd-0027 fix is in 2871070, under C001-T-143 and committed apart from T-146.
  - #[cfg_attr(not(unix), allow(dead_code))] on display_lines, pr_lines, ts_1349 and ts_1350.
  - `cargo clippy --workspace --all-targets --features oxigent-model/mock,oxigent-model/test-connector -- -D warnings` is now clean on Windows.
  - It goes out with the next push.
- T-146: its ci run (on dc3e932) is in progress. The nfr dispatch follows, and then NFR-002.
next check 03:00
