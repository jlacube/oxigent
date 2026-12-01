---
id: "C001-T-061"
title: "Grep tool: output modes and paging"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-060]
implements: [C001-REQ-0439, C001-REQ-0440, C001-REQ-0441, C001-REQ-0442, C001-REQ-0447, C001-REQ-0448]
satisfies_ac: []
verified_by: [C001-TS-0482, C001-TS-0483, C001-TS-0484, C001-TS-0485, C001-TS-0486, C001-TS-0491, C001-TS-0492, C001-TS-0493]
components: [C001-COMP-011]
risk_refs: []
estimate: M
report: { commit: 209a0f4, completed_at: 2026-12-01, notes: "Grep output modes and paging; CI green on cb66691" }
---

# C001-T-061 — Grep tool: output modes and paging

## Intent

Write Grep results through an own `Sink` in the three output modes of C001-IF-012 §8: matching
files (default), matching lines with optional context, and counts; page the output with offset and
head limit; report an offset past the last entry; filter every entry by Read deny rules.

- **Interfaces:** C001-IF-012 §8.
- **ADRs:** C001-ADR-006 item 3 (own `Sink`, no `grep-printer`).
- **DoD:** C001-DOD-004.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/grep/sink.rs` › output sink | Three modes, context lines |
| add | `crates/oxigent-tools/src/grep/page.rs` › paging | Offset and limit |
| add | `crates/oxigent-tools/tests/grep_output.rs` › golden outputs | Every scenario |

## Preconditions

- C001-T-060 done.

## Step outline (no production code)

1. Implement the files mode (C001-REQ-0439), lines mode (C001-REQ-0440) with context (C001-REQ-0441) and counts mode (C001-REQ-0442).
2. Page entries (C001-REQ-0447); report an offset past the end (C001-REQ-0448).
3. Apply the deny filter of C001-T-059 to each entry before writing.

## Verification

- `cargo test -p oxigent-tools --test grep_output`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-004)
- [ ] Progress reported
