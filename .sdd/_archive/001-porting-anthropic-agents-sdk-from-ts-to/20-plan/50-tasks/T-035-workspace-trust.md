---
id: "C001-T-035"
title: "Workspace trust decision, trust handler and trust record"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-034]
implements: [C001-REQ-0825, C001-REQ-0826, C001-REQ-0827, C001-REQ-0829, C001-REQ-0830, C001-REQ-0831, C001-REQ-0832]
satisfies_ac: []
verified_by: [C001-TS-0835, C001-TS-0839, C001-TS-0840, C001-TS-0851, C001-TS-0853, C001-TS-0855, C001-TS-0802, C001-TS-0803, C001-TS-0804, C001-TS-0805, C001-TS-0806, C001-TS-0807, C001-TS-0821, C001-TS-0822, C001-TS-0825]
components: [C001-COMP-006, C001-COMP-014]
risk_refs: []
estimate: L
report: { commit: 2f1280f, completed_at: 2026-12-01, notes: "trust option, record by canonical path, handler on its own task only for sensitive keys; failures not trusted with a warning; only remember answers written; extension scenarios of TC-030/TC-031; CI green" }
---

# C001-T-035 — Workspace trust decision, trust handler and trust record

## Intent

Decide the trust of the primary working directory in the order option, trust record, trust
handler; ask the handler only when a loaded project file holds a sensitive key; record only a
"trust and remember" answer in `trust.json`; never read trust from the project; treat undecided,
failing or panicking handlers as not trusted.

- **Interfaces:** C001-IF-008 (`trust-record.schema.json`); C001-IF-001 §9; C001-IF-010 §2, §6; `60-architecture/sequences/session-start.md`.
- **Constraints:** C001-CON-18 (handler on its own task).
- **Settings scenarios (`60-test-plan.md` §8, critic CR-19):** the source, validation and programmatic-layer scenarios of C001-T-032 and C001-T-033 that end in a permission outcome or a model request need the merge of C001-T-034; this task is the first after C001-T-034 off the critical branch C001-T-034 → C001-T-053 and runs them as extensions of C001-TC-030 (C001-TS-0802 to C001-TS-0807) and C001-TC-031 (C001-TS-0821, C001-TS-0822, C001-TS-0825). Through C001-T-034 and C001-T-032 this task has the permission engine and the callback of C001-T-045 in its closure.
- **Scenarios run elsewhere:** the scenarios that expect the callback to be asked for an untrusted folder (C001-TS-0809, C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0852) need the filter of C001-T-036, which withholds the cloned repository's allow rule, and run there.
- **Size:** L (15 scenarios).
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/trust.rs` › trust decision and record | Atomic replace through C001-T-031 |
| modify | `crates/oxigent/src/trust.rs` › trust option and `TrustHandler` trait | Public API of C001-IF-001 §9; replaces the stub trait of C001-T-021 |
| modify | `crates/oxigent-it/src/handlers.rs` › recording trust handler (created by C001-T-021) | Implement the public trust handler trait instead of the stub; its C001-TC-019 self-test re-runs against it |
| add | `crates/oxigent-core/tests/trust.rs` › tests with the recording trust handler | Every decision path at module level (the trust decision as a value per row of C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0842, C001-TS-0850 and C001-TS-0852); C001-TS-0835, C001-TS-0839, C001-TS-0840, C001-TS-0851, C001-TS-0853, C001-TS-0855 with the recording trust handler |
| modify | `crates/oxigent-core/tests/settings_sources.rs` (created by C001-T-032) › tests | C001-TS-0802 to C001-TS-0807 (extension of C001-TC-030), through stub tools under the built-in names (`60-test-plan.md` §8 rule 3) and the recording permission handler |
| modify | `crates/oxigent-core/tests/settings_validate.rs` (created by C001-T-033) › tests | C001-TS-0821, C001-TS-0822, C001-TS-0825 (extension of C001-TC-031), through stub tools under the built-in names (`60-test-plan.md` §8 rule 3) and the recording permission handler |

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
- `cargo test -p oxigent-core --test settings_sources`
- `cargo test -p oxigent-core --test settings_validate`
- `cargo test -p oxigent-it handlers`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] The trust decision passes its module-level checks: option before record before handler; the canonical-path lookup gives trusted for "/work/proj", "/work/proj/./sub/.." and the link of C001-TS-0833 and not trusted for "/work/proj/sub", "/work/proj-evil" and "/work"; no file of C001-TS-0836 declares trust; a handler error or panic gives not trusted with one warning; the trust option wins over a handler; the permission outcomes of these scenarios count through the C001-T-036 extension of C001-TC-033
- [ ] The C001-TC-019 self-test of the recording trust handler passes against the public trait
- [ ] A refusal is never written to the trust record
- [ ] Progress reported
