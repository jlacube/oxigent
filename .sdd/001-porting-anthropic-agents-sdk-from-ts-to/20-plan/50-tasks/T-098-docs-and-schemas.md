---
id: "C001-T-098"
title: "Crate documentation and published schemas"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: todo
depends_on: [C001-T-081, C001-T-088]
implements: [C001-REQ-0151, C001-REQ-0905, C001-REQ-0411, C001-REQ-0732, C001-NFR-011]
satisfies_ac: []
verified_by: [C001-TS-01097, C001-TS-0908, C001-TS-0423, C001-TS-0742]
components: [C001-COMP-014, C001-COMP-015]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-098 — Crate documentation and published schemas

## Intent

Publish the documentation C001-DOD-034 requires: the diagnostics mechanism, the transcript record
format, the `json` and JSON-lines output schemas, the Read tool's binary-extension list and the
permission engine's safe-variable list, linked from the crate docs; ship `schemas/v1/` with the
documentation; name the `test-connector` feature testing-only, outside the semver promise.

- **Interfaces:** C001-IF-001, C001-IF-003, C001-IF-005, C001-IF-006, C001-IF-009, C001-IF-011 §4.5.
- **DoD:** C001-DOD-034, DOD-G-03.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent/src/lib.rs` › crate docs | Links to every item of C001-DOD-034 |
| add | `docs/` › transcript format, output formats, lists | Generated from the source tables where possible |
| modify | `crates/oxigent-cli/README.md` › output formats and schemas | Links |

## Preconditions

- C001-T-081 and C001-T-088 done.

## Step outline (no production code)

1. Write the crate-level documentation with the links of C001-DOD-034.
2. Generate the binary-extension and safe-variable lists from their source tables to avoid drift.
3. Run `cargo doc` with broken-link denial.

## Verification

- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `cargo test --workspace --doc`

## Done when

- [ ] Every link of C001-DOD-034 resolves in the built docs
- [ ] Progress reported
