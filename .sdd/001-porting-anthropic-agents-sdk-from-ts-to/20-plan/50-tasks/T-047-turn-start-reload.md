---
id: "C001-T-047"
title: "Reload permission settings at each turn start"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-046]
implements: [C001-REQ-0834, C001-REQ-0835]
satisfies_ac: []
verified_by: [C001-TS-0844, C001-TS-0845, C001-TS-0846]
components: [C001-COMP-006, C001-COMP-005]
risk_refs: []
estimate: S
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-047 — Reload permission settings at each turn start

## Intent

Re-read the permission-relevant settings at each turn start, rebuild the compiled rule sets, keep
the last valid content of a file that became broken, and re-apply session overlays and failed
saves after the reload.

- **Interfaces:** C001-IF-007; C001-IF-011 §10.
- **DoD:** C001-DOD-008, C001-DOD-014 (reload cost inside the benchmark).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/settings/reload.rs` › turn-start reload | Change detection by modification time and length, last-valid cache |
| add | `crates/oxigent-core/tests/reload.rs` › tests | Edit between turns, broken file, overlays kept |

## Preconditions

- C001-T-046 done.

## Step outline (no production code)

1. At turn start, re-read changed settings files off the session task and rebuild rule sets and the proxy environment (C001-REQ-0834). When the merged proxy variables change, evaluate them through the shared proxy rule function of C001-T-011 before the turn's first request: a value that is not an `http` or `https` URL fails that turn with the configuration error naming the variable, never its value, and is not retried (Q-proxyscheme-02, as recorded in C001-IF-014 §2 by C001-T-100).
2. On a parse failure keep the last valid content and warn (C001-REQ-0835).
3. Re-apply session overlays (C001-REQ-0771 behaviour from C001-T-046).

## Verification

- `cargo test -p oxigent-core --test reload`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] An `env` settings edit that introduces `HTTPS_PROXY=socks5://…` fails the next turn with the same configuration error as at session start, with no request sent
- [ ] Progress reported
