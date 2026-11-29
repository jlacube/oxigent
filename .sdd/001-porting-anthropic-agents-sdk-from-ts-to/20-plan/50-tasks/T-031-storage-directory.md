---
id: "C001-T-031"
title: "Storage directory, project key, locks and atomic replace"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: todo
depends_on: [C001-T-001]
implements: [C001-REQ-0808, C001-REQ-0828, C001-NFR-007]
satisfies_ac: []
verified_by: [C001-TS-0808, C001-TS-0809, C001-TS-0837]
components: [C001-COMP-006, C001-COMP-007]
risk_refs: []
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-031 — Storage directory, project key, locks and atomic replace

## Intent

Implement the shared file conventions of C001-IF-010 that settings, trust, saved permissions,
transcripts and spill files use: the storage directory (default `~/.oxigent`, overridable for
tenants and tests), the canonical path and FNV-1a project key, OS file locks, and atomic replace
under an exclusive lock file with owner-only modes set at creation (C001-CON-17).

- **Interfaces:** C001-IF-010 §1 to §3, §5, §6, §9.
- **Constraints:** C001-CON-04, C001-CON-08, C001-CON-17.
- **DoD:** C001-DOD-008, C001-DOD-022 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/store/dir.rs` › storage directory resolution | Option over default; created 0700 on Unix |
| add | `crates/oxigent-core/src/store/key.rs` › canonical path and project key | FNV-1a per C001-IF-010 §3 |
| add | `crates/oxigent-core/src/store/lock.rs` › session lock and lock file | `std::fs::File::try_lock` |
| add | `crates/oxigent-core/src/store/atomic.rs` › atomic replace | Temporary file 0600, `sync_all`, rename, lock file |
| add | `crates/oxigent-core/tests/store.rs` › tests | Modes under umask 0022, concurrent writers, key vectors |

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

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] Files and directories are created with owner-only modes on Unix
- [ ] Progress reported
