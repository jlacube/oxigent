---
id: "C001-T-031"
title: "Storage directory, project key, locks and atomic replace"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-001]
implements: [C001-REQ-0808, C001-REQ-0828, C001-NFR-007]
satisfies_ac: []
verified_by: [C001-TC-029]
components: [C001-COMP-006, C001-COMP-007]
risk_refs: []
estimate: M
report: { commit: b364d9d, completed_at: 2026-11-30, notes: "oxigent_core::store: storage dir, FNV-1a project key with collision rule, session and update locks, atomic replace, owner-only modes; module-level TC-029 in tests/store.rs" }
---

# C001-T-031 — Storage directory, project key, locks and atomic replace

## Intent

Implement the shared file conventions of C001-IF-010 that settings, trust, saved permissions,
transcripts and spill files use: the storage directory (default `~/.oxigent`, overridable for
tenants and tests), the canonical path and FNV-1a project key, OS file locks, and atomic replace
under an exclusive lock file with owner-only modes set at creation (C001-CON-17).

- **Interfaces:** C001-IF-010 §1 to §3, §5, §6, §9.
- **Constraints:** C001-CON-04, C001-CON-08, C001-CON-17.
- **Scenarios run elsewhere (`60-test-plan.md` §8, critic CR-12; ordering gap found by the test designer):** this task is the first of C001-M-03 and has no settings, trust, permission engine or callback in its closure, so it owns the module-level part of C001-TC-029 only (key vectors, locks, atomic replace, modes). C001-TS-0808 needs a transcript and CLAUDE.md files (C001-TC-074, C001-T-073, C001-M-05); C001-TS-0809 needs a trust record per tenant, the callback and the trust filter, so it runs in C001-T-036 (critic CR-19); C001-TS-0837 needs a trust record and saved permission updates, so it runs in C001-T-046.
- **DoD:** C001-DOD-008, C001-DOD-022 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/dir.rs` › storage directory resolution | Option over default; created 0700 on Unix |
| add | `crates/oxigent-core/src/store/key.rs` › canonical path and project key | FNV-1a per C001-IF-010 §3 |
| add | `crates/oxigent-core/src/store/lock.rs` › session lock and lock file | `std::fs::File::try_lock` |
| add | `crates/oxigent-core/src/store/atomic.rs` › atomic replace | Temporary file 0600, `sync_all`, rename, lock file |
| add | `crates/oxigent-core/tests/store.rs` › tests | Module level: modes under umask 0022, concurrent writers, key vectors; C001-T-036 and C001-T-046 add C001-TS-0809 and C001-TS-0837 to the same file |
| modify | `crates/oxigent-core/tests/store.rs` › `store_two_concurrent_writers_end_with_one_complete_file` (D-064) | D-064 (closed 2026-12-08), decided under P-01's standing approval (mailbox cnd-0049): the reader reads until both writers have ended and needs at least one successful read, so under CPU load it can no longer finish before either writer has created the file (mailbox impl-0055). Test-only. Built in c32a32a |

## Preconditions

- C001-T-001 done (MSRV at least 1.89 for file locking).

## Step outline (no production code)

1. Resolve the storage directory from the option or the home directory; create it 0700 on Unix.
2. Canonicalise working directories and compute the project key with the test vectors of C001-IF-010 §3.
3. Implement atomic replace with an exclusive lock file and owner-only creation modes; all blocking file work runs in `spawn_blocking`.
4. Implement the non-blocking session lock with release on drop and on process death.
5. Tests on Linux and macOS check modes 0600 and 0700 with umask 0022.

## Verification

- `cargo test -p oxigent-core store`
- `cargo test -p oxigent-core --test store`

## Done when

- [ ] The module-level part of C001-TC-029 passes on Linux, macOS and Windows: the project-key vectors of C001-IF-010 §3, two concurrent writers ending with one complete file, a held session lock refusing a second holder and released on drop; its scenarios count through C001-T-035, C001-T-046 and C001-TC-074 (C001-DOD-008)
- [ ] Files and directories are created with owner-only modes on Unix
- [ ] Progress reported
