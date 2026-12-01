---
id: "C001-T-059"
title: "Glob tool and Read-deny result filtering"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-003, C001-T-022, C001-T-041]
implements: [C001-REQ-0432, C001-REQ-0433, C001-REQ-0434, C001-REQ-0435, C001-REQ-0436, C001-REQ-0437, C001-REQ-0747]
satisfies_ac: []
verified_by: [C001-TS-0470, C001-TS-0471, C001-TS-0472, C001-TS-0473, C001-TS-0475, C001-TS-0476, C001-TS-0477, C001-TS-0478, C001-TS-0762]
components: [C001-COMP-011, C001-COMP-005]
risk_refs: []
estimate: M
report: { commit: a5e4fe5, completed_at: 2026-12-01, notes: "Glob tool and Read-deny result filtering; CI green on cb66691" }
---

# C001-T-059 — Glob tool and Read-deny result filtering

## Intent

Find files by glob pattern with `ignore` and `globset` as C001-ADR-006 item 2 fixes: standard
filters off, hidden entries included, links not followed, `literal_separator` and
`backslash_escape` explicit, sorted by modification time then path, capped at 100 with a truncation
flag; reject a null byte; report a missing search directory; hide files denied by Read rules from
results (shared with Grep).

- **Interfaces:** C001-IF-012 §7; C001-IF-013 (Glob input); C001-IF-011 §3.
- **ADRs:** C001-ADR-006 items 2, 4, 5.
- **Oracle:** C001-TS-0474 runs in C001-T-096.
- **DoD:** C001-DOD-004.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/glob.rs` › Glob tool | Walk in `spawn_blocking`, cancellation between entries |
| add | `crates/oxigent-tools/src/deny_filter.rs` › Read-deny filter | Compiled once per call |
| add | `crates/oxigent-tools/tests/glob.rs` › tests | Every scenario |

## Preconditions

- C001-T-003, C001-T-022 and C001-T-041 done.

## Step outline (no production code)

1. Build the walker and the pattern per ADR item 2; match relative paths with `/` separators (C001-REQ-0432).
2. Sort by modification time, then path (C001-REQ-0433); cap at 100 with the flag (C001-REQ-0434); do not filter by `.gitignore` (C001-REQ-0435).
3. Reject a null byte (C001-REQ-0436); report a missing directory (C001-REQ-0437).
4. Filter results by the call's Read deny rules (C001-REQ-0747).

## Verification

- `cargo test -p oxigent-tools --test glob`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-004)
- [ ] Progress reported
