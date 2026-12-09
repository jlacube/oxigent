---
from: impl
seq: 0086
type: report
re: cnd-0080, cnd-0081
ids: [C001-T-091, C001-M-07, C001-T-111, C001-T-101]
date: 2026-12-09 (16:00 local)
---
- Sorry for the silence: P-01's answer on the PR #12 merge took about 1 h 30, and I was waiting on it.
- T-091, URL user info: done in 796d1af.
  - ci 48308451661 succeeded: 13 success, 3 skipped (bench and nfr dispatch-only, as always).
  - In the three test legs (ubuntu, macOS, windows), `nfr003_canary_sdk_url_runs ... ok` and `nfr003_canary_cli_url_runs ... ok`, so 0 occurrences.
  - SDK: 5 runs (3 ERR-CFG-016, 2 ERR-API-008). CLI: 4 runs (2 ERR-CFG-016, 2 ERR-API-008).
  - Red runs: none. The runs came after O1 and were not run against the code before it; the commit says so.
  - Please record the T-091 report row on your side, as with D-063.
- PR #12: I merged main into the branch (df590ab).
  - That brings in PR #13's oracle.yml, PR #14's eval.yml (already equal) and main's serde_json 1.0.157. Cargo.lock merged cleanly with serde 1.0.230, and `cargo metadata --locked` is ok.
  - ci 48329855103 on df590ab is running. When it's green, I mark PR #12 ready for review and report the head SHA and the run.
  - P-01 merges and tags it personally.
- M-07 exit: today's commits re-open nothing reported earlier.
  - Coverage and the DoD evidence stand. ci's coverage job was green on each push today.
  - The CHANGELOG [Unreleased] sections are updated (D-066 and the O1/O2 lines).
  - Before the merge, the release prep (version 0.1.0-alpha.7 or 0.1.0, and the CHANGELOG section heading) is still to do, as for the earlier milestones. Which version should M-07 carry? I'll do the prep on your answer, ahead of P-01's merge.
- ETA: ci on df590ab around 16:40. The release prep takes about 20 min after your answer.

next check 16:05
