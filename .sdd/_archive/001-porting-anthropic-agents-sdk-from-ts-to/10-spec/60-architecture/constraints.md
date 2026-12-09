---
id: "C001-SPEC-CONSTRAINTS"
artifact: spec/constraints
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Architecture constraints

## Constraints added by the architecture
| ID | Constraint | Source | Affects |
|---|---|---|---|
| C001-CON-12 | The public API of `oxigent` and `oxigent-protocol` exposes only their own types, `std` types, `serde` traits, `serde_json::Value` and `futures_core::Stream`; no type of `oxigent-model`, `oxigent-core`, `oxigent-tools` or of their dependencies (HTTP client, UUID, cancellation-token crates) appears in a public signature, so those choices stay reversible without a semver break. | Constitution Principle 3; C001-NFR-014 | C001-COMP-001, C001-COMP-014 |
| C001-CON-13 | Crate dependencies point one way: protocol ← model ← core ← tools ← facade ← cli; `oxigent-protocol` performs no I/O; the cli crate depends only on `oxigent` and `oxigent-protocol` among workspace crates. | C001-DEC-002, C001-DEC-003, C001-NFR-013 | C001-COMP-001 to C001-COMP-016 |
| C001-CON-14 | The Messages API client implementation and the rustls crypto provider are not chosen in the spec: an ADR in 20-plan decides them (OQ-2, Q-mclient-01); every component depends only on the model-client seam and the wire behaviour of C001-IF-014, and TLS goes through rustls only. | C001-DEC-003 (ideation §11 OQ-2); NFR-D-04, C001-NFR-004 | C001-COMP-002, C001-COMP-013 |
| C001-CON-15 | Library crates run on the caller's tokio runtime (time and I/O drivers enabled) and create no runtime of their own; polling outside a runtime yields `Error::RuntimeUnavailable`, not a panic. The CLI app creates its own multi-thread runtime. | Constitution Principles 4 and 5 | C001-COMP-003, C001-COMP-009, C001-COMP-014, C001-COMP-015, C001-COMP-016 |
| C001-CON-16 | Workspace crates contain no `unsafe` code: process groups, Job Objects, signal delivery to groups, the effective-user-ID check, the macOS case-sensitivity query of C001-IF-011 §6, the terminal input-buffer flush of C001-IF-004 ("Terminal input") and the Windows console-mode query of C001-IF-004 ("Terminal state") use safe APIs of `std` (for example `CommandExt::process_group`) or a vetted dependency chosen in 20-plan. | Constitution Principle 2 | C001-COMP-005, C001-COMP-015, C001-COMP-016 |
| C001-CON-17 | Own files are created with owner-only modes at creation time and replaced atomically (temporary file, `sync_all`, rename) under an exclusive lock file; session-in-use relies on `std::fs::File::try_lock`, so the MSRV of NFR-D-01 may not fall below the Rust release that stabilised file locking (1.89). | C001-NFR-007, C001-NFR-010 | C001-COMP-006, C001-COMP-007 |
| C001-CON-18 | Custom tool handlers, the permission handler and the trust handler run on their own tokio tasks: a panic is observed as a task failure (error tool result, denial or "not trusted"), and interrupt, cancel or drop can abandon them without waiting. | Constitution Principle 5 | C001-COMP-003, C001-COMP-004, C001-COMP-005, C001-COMP-006 |
| C001-CON-19 | Every rustls configuration of the workspace (model client and WebFetch) names its crypto provider explicitly; no workspace crate, the cli crate included, installs a process-wide rustls `CryptoProvider`, which stays the host application's state (C001-CON-15). While ring is the provider, the cargo-deny ban list includes `aws-lc-sys`, so that no second provider enters the dependency graph; the C001-NFR-004 check runs it. | C001-ADR-001 (points 2 and 8, proposed constraints), recorded under Q-specrev-01 | C001-COMP-002, C001-COMP-013, C001-COMP-015 |

## Scope constraints by component
The constraints C001-CON-01 to C001-CON-11 are defined in
[scope.md](../10-context/scope.md) §4; this table shows which components each one binds.

| Component | Bound by |
|---|---|
| C001-COMP-001 Protocol types | C001-CON-03, C001-CON-09, C001-CON-10 |
| C001-COMP-002 Model client | C001-CON-01, C001-CON-05, C001-CON-06, C001-CON-10 |
| C001-COMP-003 Agent runtime | C001-CON-01, C001-CON-03, C001-CON-10 |
| C001-COMP-004 Tool framework | C001-CON-03, C001-CON-07, C001-CON-10 |
| C001-COMP-005 Permission engine | C001-CON-03, C001-CON-05, C001-CON-10 |
| C001-COMP-006 Settings and trust | C001-CON-04, C001-CON-08, C001-CON-10 |
| C001-COMP-007 Session store | C001-CON-04, C001-CON-08, C001-CON-10 |
| C001-COMP-008 Context manager | C001-CON-07, C001-CON-10 |
| C001-COMP-009 Prompt assembler | C001-CON-04, C001-CON-07, C001-CON-10 |
| C001-COMP-010 Credential resolver | C001-CON-06, C001-CON-10 |
| C001-COMP-011 File and search tools | C001-CON-01, C001-CON-03, C001-CON-07, C001-CON-10 |
| C001-COMP-012 Bash tool | C001-CON-03, C001-CON-07, C001-CON-10 |
| C001-COMP-013 Web tools | C001-CON-05, C001-CON-07, C001-CON-10 |
| C001-COMP-014 SDK facade | C001-CON-02, C001-CON-03, C001-CON-08, C001-CON-10, C001-CON-11 |
| C001-COMP-015 CLI app | C001-CON-02, C001-CON-08, C001-CON-09, C001-CON-10, C001-CON-11 |
| C001-COMP-016 Process runner | C001-CON-01, C001-CON-10 |
