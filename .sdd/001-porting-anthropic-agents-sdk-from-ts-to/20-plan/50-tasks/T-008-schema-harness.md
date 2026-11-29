---
id: "C001-T-008"
title: "Schema validation and signature-sheet test harness"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-002, C001-T-007]
implements: [C001-REQ-0118, C001-NFR-011]
satisfies_ac: []
verified_by: [C001-TS-01034, C001-TS-01035, C001-TS-07501, C001-TS-07502]
components: [C001-COMP-001, C001-COMP-015]
risk_refs: []
estimate: M
report: { commit: 04156f4, completed_at: 2026-11-29, notes: "schemas/v1 + byte check, in-memory schema helper, TC-004 and TC-105 schema checks, blocking syn+rustdoc-JSON sheet checker" }
---

# C001-T-008 — Schema validation and signature-sheet test harness

## Intent

Give every later task one way to check documents against the published JSON Schemas of
`50-interfaces/` and to keep the Rust signature sheets honest. The schemas are registered in memory
under their `$id` base, so no test resolves a remote reference (C001-ADR-004 item 5).

- **Interfaces:** C001-IF-001, C001-IF-002 (signature sheets); C001-IF-003, C001-IF-005 to C001-IF-009, C001-IF-013, C001-IF-015 (schemas).
- **ADRs:** C001-ADR-004 (dev-dependency with the same features, in-memory retriever).
- **Permission JSON (Q-permjson-01, 10-spec Round 15; D-001):** this task extends C001-TC-105 of C001-T-007 with the schema-validity assertions: every serialised permission value validates against its C001-IF-003 `$defs` entry (`PermissionUpdate`, `PermissionRule`, `RuleBehavior`, `UpdateDestination`), and the rejected texts of C001-TS-07502 are also invalid against the schema.
- **DoD:** C001-DOD-026 (harness), C001-DOD-033 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `schemas/v1/*.json` › copies of the spec schemas | Source of truth for tests and for publication with the docs (C001-T-098) |
| add | `schemas/SOURCE` › location of the spec schema files | One path read by the byte-identity check; repointed by C001-T-101 |
| add | `crates/oxigent-it/src/schema.rs` › schema registry helper | Loads `schemas/v1/`, registers each under its `$id`, validates a `serde_json::Value` and reports instance paths |
| add | `crates/oxigent-protocol/tests/schema_messages.rs` › fixture tests | Every message variant serialised and validated against `message.schema.json` |
| modify | `crates/oxigent-protocol/tests/permission_json.rs` › schema-validity assertions | C001-TC-105 extension: values of C001-TS-07501 valid and texts of C001-TS-07502 invalid against the `$defs` of `message.schema.json`, through the registry helper |
| add | `scripts/ci/signature-sheets` › checker | `syn` parse of every `rust` block of C001-IF-001 and C001-IF-002; rustdoc JSON lookup that each documented item exists |

## Preconditions

- C001-T-002 and C001-T-007 done.

## Step outline (no production code)

1. Copy the schema files into `schemas/v1/` with a CI check that they stay byte-identical to the spec files. The check reads the spec location from one file, `schemas/SOURCE` (today the change folder's `10-spec/50-interfaces/`), so that C001-T-101 can repoint it when `sdd archive 001` moves the folder.
2. Build the registry helper with `jsonschema` (no default features), draft chosen from `$schema`, references resolved only from memory.
3. Add fixture tests for the protocol types against `message.schema.json`, and the schema-validity assertions of C001-TS-07501 and C001-TS-07502 to `permission_json.rs` against the permission `$defs` (C001-TC-105).
4. Implement the signature-sheet checker and switch its CI job to blocking; items not yet implemented are listed in an allow file that later tasks shrink to empty.

## Verification

- `cargo test -p oxigent-protocol --test schema_messages`
- `cargo test -p oxigent-protocol --test permission_json`
- `cargo test -p oxigent-it schema`
- CI job `doc` runs the signature-sheet checker

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows
- [ ] A schema with an external `$ref` fails in the harness without a network or file access
- [ ] The signature-sheet checker runs in CI
- [ ] Progress reported
