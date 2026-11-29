---
id: "C001-T-034"
title: "Settings merge, honoured keys and the session environment"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-033]
implements: [C001-REQ-0811, C001-REQ-0812, C001-REQ-0813, C001-REQ-0814, C001-REQ-0815, C001-REQ-0816, C001-REQ-0822]
satisfies_ac: []
verified_by: [C001-TS-0812, C001-TS-0813, C001-TS-0814, C001-TS-0815, C001-TS-0816, C001-TS-0817, C001-TS-0818, C001-TS-0819, C001-TS-0820, C001-TS-0828, C001-TS-0847]
components: [C001-COMP-006]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-034 — Settings merge, honoured keys and the session environment

## Intent

Merge the layers into the effective settings: scalar keys by the precedence programmatic,
saved-permission, local, project, user; dedicated options win; list keys merge; only the honoured
keys of C001-REQ-0814 take effect; deny and ask rules apply at once (before trust). The `env` key
builds the session environment that tool subprocesses and environment-derived configuration read,
without touching the host process environment.

- **Interfaces:** C001-IF-007; C001-IF-001 §9, §11.
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/settings/merge.rs` › `EffectiveSettings` | Precedence, list merge, honoured keys |
| add | `crates/oxigent-core/src/settings/env.rs` › session environment | Host environment overlaid by `env`; read-only view of the host |
| add | `crates/oxigent-core/tests/settings_merge.rs` › tests | Every precedence and list case; host environment unchanged |

## Preconditions

- C001-T-033 done.

## Step outline (no production code)

1. Merge scalars by layer precedence (C001-REQ-0811); let dedicated options override (C001-REQ-0812); merge lists (C001-REQ-0813).
2. Apply only honoured keys; record the source layer of each value for later trust filtering (C001-REQ-0814).
3. Build the session environment: host values overlaid by `env` (C001-REQ-0815); never call `std::env::set_var` (C001-REQ-0816); feed it to the proxy rule (C001-T-011), the base URL and the credential resolver.
4. Make deny and ask rules of every loaded layer available immediately, independent of trust (C001-REQ-0822).

## Verification

- `cargo test -p oxigent-core --test settings_merge`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] A test proves the host environment is unchanged after a session with an `env` key
- [ ] Progress reported
