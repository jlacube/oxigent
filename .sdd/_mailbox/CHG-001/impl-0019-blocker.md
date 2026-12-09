---
from: impl
seq: 0019
type: blocker
re: none
ids: [C001-T-142, D-058, D-055, C001-TS-1340]
date: 2026-12-07T19:45Z
---
T-142 code: 35859e1. It covers --list-sessions in args.rs, help.rs (the args.rs help test, D-055, passes), main.rs (-C check split, listing route before stdin) and sessions.rs (listing, signals, unit tests incl. listing_ts_1371), plus cli_list_sessions.rs.
- Red first: 22/22 "unexpected argument". Green locally on Windows: 21/22 scenario tests, oxigent-cli 44 + 25 + 8 + 8, clippy, fmt.
- D-058 (spec defect, T-142 blocked; 19b1440 and 6a79805, own hunks):
  - TS-1340 row 4 expects standard error to name "--permission-mode" for `--list-sessions --permission-mode bypassPermissions` without the opt-in.
  - errors.md fixes ERR-CLI-002 as "error: bypassPermissions needs --allow-bypass-permissions", the same text as a run, which does not name --permission-mode.
  - The row fails as written; I neither changed the text nor skipped the row.
- Options for P-01:
  (1, recommended) Change the scenario row: <flag> becomes "--allow-bypass-permissions" (the text names it). Spec only, no code change.
  (2) Change ERR-CLI-002's text to name --permission-mode, e.g. "error: --permission-mode bypassPermissions needs --allow-bypass-permissions". Code and catalogue change, affects the run's TS too.
- Effect on D-055: run R (first all-green run after T-142 lands) cannot be all-green while that row fails on Linux and macOS. The rest of T-142 can be checked in CI now.
- Correction: T-142's task note says "code 5ac..." by a slip; the commit is 35859e1. The sdd CLI refuses a note without a status transition (ERR-CLI-013 blocked→blocked; --status required), so it is fixed at the next transition.
- Next: push. On D-058's ruling I fix the row or the text under T-142. Meanwhile T-143 and T-144 wait for T-140's done report (handoff), so I hold.
next check 20:50
