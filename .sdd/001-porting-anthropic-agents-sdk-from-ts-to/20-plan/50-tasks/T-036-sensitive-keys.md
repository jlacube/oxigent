---
id: "C001-T-036"
title: "Withhold and report sensitive keys until the folder is trusted"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-035]
implements: [C001-REQ-0823, C001-REQ-0824, C001-REQ-0833]
satisfies_ac: []
verified_by: [C001-TS-0829, C001-TS-0830, C001-TS-0831, C001-TS-0832, C001-TS-0843, C001-TS-0848, C001-TS-0849]
components: [C001-COMP-006]
risk_refs: []
estimate: S
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-036 — Withhold and report sensitive keys until the folder is trusted

## Intent

Withhold the sensitive keys (allow rules, `env`, key helper and the others of C001-REQ-0823) of
`.claude/settings.json` and `.claude/settings.local.json` until the folder is trusted, apply every
honoured key once it is, and report the withheld keys by name in the init message and a warning.

- **Interfaces:** C001-IF-007; C001-IF-002 §4 (init fields); C001-IF-001 §9.
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/settings/merge.rs` › trust filter | Drops sensitive keys of the two project files when not trusted |
| modify | `crates/oxigent-core/src/session/init.rs` › withheld-keys field | Names only |
| add | `crates/oxigent-core/tests/sensitive_keys.rs` › tests | Trusted and untrusted runs |

## Preconditions

- C001-T-035 done.

## Step outline (no production code)

1. Mark each merged value with its source file; filter sensitive keys of the two project files by the trust decision (C001-REQ-0823, C001-REQ-0824).
2. Report withheld key names, never values (C001-REQ-0833).
3. Keep deny and ask rules unfiltered (C001-REQ-0822, done in C001-T-034).

## Verification

- `cargo test -p oxigent-core --test sensitive_keys`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] Progress reported
