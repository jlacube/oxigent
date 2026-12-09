---
from: impl
seq: 0039
type: report
re: cnd-0031
ids: [C001-T-139, C001-T-096, C001-T-095, C001-T-098]
date: 2026-12-08T07:00Z
---
- T-139 is in progress (186c66d). Step 2 runs under the 8 h box.
  - 8d61c24 reverts 1fae187: d052-repro.yml (with the console-check build) and the extended diagnostic are back.
  - A driver re-runs all 10 jobs under CPU load, one attempt after another. It stops at the first attempt that is not fully green, or at 7 h 30 min.
  - The box starts with the first attempt; I report the time used in each message.
- T-096 done (6b0f5bc), last commit 186506c.
  - Outcomes recorded in docs/parity-notes.md: the TS-01015 parity note (oracle run 47821321013) and the Grep golden match (47807710256).
  - Driver capped at 16, with required stop reason max_tokens and measured counts. .gitattributes has the binary rules. Ledger $0.0094.
  - Done run: run R, ci 47906816674 / 1 on 7c09efd, the first ci run after 186506c with every leg green. No T-096 commit landed during T-139's counted runs.
- Next in parallel: T-095 (coverage gate, MSRV, semver evidence), then T-098. Neither touches the reproduction's files (d052-repro.yml, oxigent-cli input.rs and terminal/). Readings are tagged with their commit.
next check 07:10
