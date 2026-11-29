---
id: "C001-T-035"
title: "Workspace trust decision, trust handler and trust record"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-034]
implements: [C001-REQ-0825, C001-REQ-0826, C001-REQ-0827, C001-REQ-0829, C001-REQ-0830, C001-REQ-0831, C001-REQ-0832]
satisfies_ac: []
verified_by: [C001-TS-0833, C001-TS-0834, C001-TS-0835, C001-TS-0836, C001-TS-0838, C001-TS-0839, C001-TS-0840, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0851, C001-TS-0852, C001-TS-0853, C001-TS-0855]
components: [C001-COMP-006, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-035 — Workspace trust decision, trust handler and trust record

## Intent

Decide the trust of the primary working directory in the order option, trust record, trust
handler; ask the handler only when a loaded project file holds a sensitive key; record only a
"trust and remember" answer in `trust.json`; never read trust from the project; treat undecided,
failing or panicking handlers as not trusted.

- **Interfaces:** C001-IF-008 (`trust-record.schema.json`); C001-IF-001 §9; C001-IF-010 §2, §6; `60-architecture/sequences/session-start.md`.
- **Constraints:** C001-CON-18 (handler on its own task).
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/trust.rs` › trust decision and record | Atomic replace through C001-T-031 |
| add | `crates/oxigent/src/trust.rs` › trust option and `TrustHandler` trait | Public API of C001-IF-001 §9 |
| add | `crates/oxigent-core/tests/trust.rs` › tests with the recording trust handler | Every decision path |

## Preconditions

- C001-T-034 done.

## Step outline (no production code)

1. Accept the trust option or a handler (C001-REQ-0829).
2. Look up the trust record by canonical path (C001-REQ-0825); never consult project files (C001-REQ-0827).
3. Call the handler only under the conditions of C001-REQ-0830, on its own task; error or panic means not trusted plus a warning (C001-REQ-0832); undecided means not trusted (C001-REQ-0831).
4. Record only "trust and remember" answers atomically with owner-only modes (C001-REQ-0826).
5. Validate the written record against C001-IF-008 in tests.

## Verification

- `cargo test -p oxigent-core --test trust`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] A refusal is never written to the trust record
- [ ] Progress reported
