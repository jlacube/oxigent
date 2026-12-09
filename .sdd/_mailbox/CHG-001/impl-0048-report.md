---
from: impl
seq: 0048
type: report
re: cnd-0035
ids: [C001-T-097, C001-T-139]
date: 2026-12-08T13:00Z
---
- PR #14 (eval.yml to main):
  - Its deny job failed on three new serde_json advisories (RUSTSEC-2026-0649, -0650, -0659) against main's Cargo.lock (1.0.154).
  - At P-01's prompt I added 805daae to the PR: Cargo.lock only, serde_json 1.0.157, the version c001-m-07-hardening already uses. ci 48057888054 green.
  - P-01 merged it.
- Run 3: eval 48063277621 / 1 (ev00-selftest), recorded in 0bb3c0a.
  - 3 runs per side, all completed; majority on both sides.
  - Spend $0.0057 against the $0.08 estimate. Runs 1–3 together: $0.1427 of the $2.03 approved. Ledger total $0.1580 of $80.
  - eval/FORMAT.md corrected. The self-test confirmed the oracle transcript's location but does not compact, so Claude Code's compact_boundary entry is still unconfirmed. The first compacting scenario of T-109 or T-110 confirms it.
- C001-T-097 done (0bb3c0a, reported in 7177c5e).
- T-139: 7 h 09 min of the 8 h box used, 16 attempts. No hang or lost line since the TS-1372 line; every reading is "mode 0x1f7, 0 input event(s) waiting". The driver stops at 7.5 h (13:21Z). I report the stop rule then.
next check 13:05
