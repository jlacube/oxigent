---
id: "C001-T-093"
title: "NFR-007 file-mode test and NFR-008 kill-injection test"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-035, C001-T-046, C001-T-054, C001-T-069, C001-T-102]
implements: [C001-NFR-007, C001-NFR-008, C001-REQ-0828, C001-REQ-0907, C001-REQ-0917]
satisfies_ac: []
verified_by: [C001-TS-0837, C001-TS-0911, C001-TS-0922]
components: [C001-COMP-006, C001-COMP-007]
risk_refs: [C001-RISK-021]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-093 — NFR-007 file-mode test and NFR-008 kill-injection test

## Intent

Check owner-only modes (files 0600, directories 0700) of every file a scripted session creates
under `~/.oxigent/` with umask 0022 on Linux and macOS; and kill a child process running a scripted
multi-turn session at a random point (SIGKILL, `TerminateProcess`), resume it, and compare the
restored history with the records the child reported complete, 200 runs per platform.

- **NFRs:** C001-NFR-007, C001-NFR-008.
- **DoD:** C001-DOD-022, C001-DOD-023.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr007_modes.rs` › mode walk | Transcripts, spill files, saved permissions, trust record |
| add | `crates/oxigent-it/tests/nfr008_kill.rs` › kill-injection loop | Child helper binary reporting completed records |
| add | `crates/oxigent-it/src/bin/session_child.rs` › child helper | Mocked model client and tool calls |

## Preconditions

- C001-T-035, C001-T-046, C001-T-054, C001-T-069 and C001-T-102 (`nfr` job) done.

## Step outline (no production code)

1. Run a session touching every own file kind under umask 0022; walk the storage directory and assert modes.
2. Spawn the child helper; kill at a random delay; resume in the parent; compare histories; repeat 200 times. The `nfr` job of C001-T-102 runs the `nfr008_kill` target in release builds on all three platforms once the file exists.
3. Archive both reports.

## Verification

- `cargo test -p oxigent-it --test nfr007_modes`
- `cargo test -p oxigent-it --test nfr008_kill --release`

## Done when

- [ ] All modes are owner-only on Linux and macOS (C001-DOD-022)
- [ ] 200 of 200 runs resume with every completed record on each platform (C001-DOD-023)
- [ ] The `nfr` job runs `nfr008_kill` on all three platforms instead of its skip notice
- [ ] Progress reported
