---
id: "C001-T-071"
title: "Persistence off and per-query temporary spill directories"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-054, C001-T-067]
implements: [C001-REQ-0925, C001-REQ-0926, C001-REQ-0927]
satisfies_ac: []
verified_by: [C001-TS-0932, C001-TS-0933, C001-TS-0934, C001-TS-0935, C001-TS-03020, C001-TS-03038]
components: [C001-COMP-007]
risk_refs: []
estimate: M
report: { commit: 19fe7e2, completed_at: 2026-12-04, notes: "SpillDir::temporary: oxigent-spill-<16 hex> under the system temp dir, owner-only, created on first spill, removed by a guard at session end (before the stream closes; also on cancel, close and drop) and on drop; persistence off already wrote no transcript (verified by TS-0932 snapshot); TS-03020/03038 and module checks in oxigent-core/tests/persistence_off.rs, TS-0932..0935 in oxigent-it/tests/persistence_off.rs (facade options and Bash/Read needed); TS-0933 reads the spill back in a second turn since the path is random; workspace 1273 passed, clippy clean" }
---

# C001-T-071 — Persistence off and per-query temporary spill directories

## Intent

With session persistence off, write no transcript, put spilled outputs into a per-query temporary
directory, and delete that directory at the end of the query, also on error, cancel and drop.

- **Interfaces:** C001-IF-001 §10; C001-IF-010 §7.
- **Scenarios moved here (`60-test-plan.md` §8, critic CR-12):** C001-TS-03020 and C001-TS-03038 (from C001-T-054) spill results with persistence off, which this task builds (C001-TC-072). With six scenarios the estimate is M (was S, critic CR-14).
- **DoD:** C001-DOD-003, C001-DOD-009.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/store/spill.rs` › temporary mode | Owner-only temp directory, removed on drop |
| modify | `crates/oxigent-core/src/session/mod.rs` › persistence switch | No transcript writer |
| add | `crates/oxigent-core/tests/persistence_off.rs` › tests | Every scenario; C001-TS-03020 and C001-TS-03038 |

## Preconditions

- C001-T-054 and C001-T-067 done.

## Step outline (no production code)

1. Skip transcript creation and appends when persistence is off (C001-REQ-0925).
2. Create the spill directory under the system temporary directory per query (C001-REQ-0926).
3. Delete it at query end through a drop guard that also runs on cancel and drop (C001-REQ-0927).

## Verification

- `cargo test -p oxigent-core --test persistence_off`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003, C001-DOD-009)
- [ ] Progress reported
