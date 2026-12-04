---
id: "C001-T-075"
title: "Rebuild after compaction: system prompt, project context and recent files"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: in-progress
depends_on: [C001-T-057, C001-T-073, C001-T-074]
implements: [C001-REQ-1006, C001-REQ-1007, C001-REQ-1008, C001-REQ-1009]
satisfies_ac: []
verified_by: [C001-TS-1017, C001-TS-1018, C001-TS-1019, C001-TS-1020, C001-TS-1021, C001-TS-1022, C001-TS-1023, C001-TS-1024, C001-TS-1025, C001-TS-1026, C001-TS-1027, C001-TS-1028, C001-TS-1029, C001-TS-1030, C001-TS-1031, C001-TS-1032]
components: [C001-COMP-008, C001-COMP-009]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-075 — Rebuild after compaction

## Intent

After a compaction, rebuild the system prompt, re-inject the project context, re-inject recently
used files within the documented limits, and reload subdirectory context on demand again.

- **Interfaces:** C001-IF-001 §6; C001-IF-010 §8; C001-IF-012 §3.
- **DoD:** C001-DOD-010.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/context/rebuild.rs` › post-compaction rebuild | Prompt, context, recent files |
| add | `crates/oxigent-core/src/context/recent_files.rs` › recent-file list | From Read and Write calls, size limits |
| add | `crates/oxigent-core/tests/compaction_rebuild.rs` › tests | Every scenario |

## Preconditions

- C001-T-057, C001-T-073 and C001-T-074 done.

## Step outline (no production code)

1. Rebuild the system prompt (C001-REQ-1006).
2. Re-inject the project context (C001-REQ-1007).
3. Re-inject recent files by recency within the count and size limits of C001-REQ-1008.
4. Reset the loaded-subdirectory set so on-demand loading happens again (C001-REQ-1009).

## Verification

- `cargo test -p oxigent-core --test compaction_rebuild`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-010)
- [ ] Progress reported
