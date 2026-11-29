---
id: "C001-T-020"
title: "Tool trait, registry, tool names and input-schema validation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-003, C001-T-007, C001-T-011, C001-T-100]
implements: [C001-REQ-0301, C001-REQ-0302, C001-REQ-0303, C001-REQ-0304, C001-REQ-0325, C001-REQ-0326]
satisfies_ac: []
verified_by: [C001-TS-03001, C001-TS-03002, C001-TS-03003, C001-TS-03004, C001-TS-03005, C001-TS-03006, C001-TS-03007, C001-TS-03008, C001-TS-03009, C001-TS-03044, C001-TS-03045, C001-TS-03050, C001-TS-03051, C001-TS-03052, C001-TS-03053, C001-TS-03054]
components: [C001-COMP-004]
risk_refs: [C001-RISK-011]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-020 — Tool trait, registry, tool names and input-schema validation

## Intent

Provide the public `Tool` trait of C001-IF-001 §7 with closure-friendly construction, the tool
registry, tool-name validation and the JSON Schema handling of C001-IF-012 §2 through `jsonschema`
configured as C001-ADR-004 fixes: explicit dialect, no format assertions, in-memory-only references,
`regex` pattern engine. Every tool input, built-in or custom, passes the same validation.

- **Interfaces:** C001-IF-001 §7; C001-IF-012 §1, §2; errors.md ERR-CFG-009, ERR-TOOL-002.
- **ADRs:** C001-ADR-004.
- **Schema rules recorded by C001-T-100 (Q-specrev-01):** C001-IF-012 §2 and C001-REQ-0303. An external `$ref` is rejected with ERR-CFG-009 naming the tool, without a network request or a file read; references inside the schema resolve in memory (C001-REQ-0325, C001-ADR-004 item 5; C001-TS-03050, C001-TS-03051). A `pattern` or `patternProperties` regular expression with look-around or a backreference is rejected with ERR-CFG-009 naming the tool and the expression; patterns run on the linear-time `regex` engine (C001-REQ-0326, C001-ADR-004 item 6, parity note against the reference; C001-TS-03052 to C001-TS-03054). C001-T-003 found the `regex`-engine option in `jsonschema` 0.63.2 and no reachable resolver feature (`docs/dependencies.md`, C001-ADR-004 section), so the pre-check row of `10-strategy.md` §5 is not needed; `MIT-0` (`borrow-or-share`) is allowed by P-01's decision recorded there.
- **DoD:** C001-DOD-003.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent/src/tool.rs` › `Tool` trait, `ToolBuilder`, `ToolOutput`, `ToolContext` | Public API of C001-IF-001 §7 |
| add | `crates/oxigent-core/src/tools/registry.rs` › registry, name rule | Pattern of C001-IF-012 §2 |
| add | `crates/oxigent-core/src/tools/schema.rs` › schema compile and validate | Dialect from `$schema`, top-level `type: object`, ERR-CFG-009 with the reason as a `String` |
| add | `crates/oxigent-core/tests/tool_schema.rs` › tests | Names, dialects, look-around and backreference patterns, linear-time pattern check, invalid input |
| add | `crates/oxigent-it/tests/schema_refs.rs` › tests with the recording connector | C001-TS-03050, C001-TS-03051: external references refused with no connection or file access recorded, in-document references resolved (`test-connector`) |

## Preconditions

- C001-T-003 (jsonschema API verified), C001-T-007, C001-T-011 (connection seam and recording connector for C001-TS-03050) and C001-T-100 (C001-REQ-0325, C001-REQ-0326 recorded) done.

## Step outline (no production code)

1. Define the public trait and builder exactly as C001-IF-001 §7; no validator type in any public signature.
2. Validate names at options validation (C001-REQ-0302); compile custom schemas once (C001-REQ-0303), mapping build errors to `Error::InvalidInputSchema`.
3. Validate every call input before deserialisation or handler call; failures become ERR-TOOL-002 error results with instance paths (C001-REQ-0304).
4. Build tool definitions for the request (C001-REQ-0301).
5. Tests: C001-TS-03050 (external `$ref` forms rejected, the connection seam and the file system record no access), C001-TS-03051 (internal references resolve), C001-TS-03052 and C001-TS-03053 (look-around and backreferences rejected in `pattern` and `patternProperties`, other expressions accepted), C001-TS-03054 (a nested-quantifier pattern checks a hostile input in linear time).

## Verification

- `cargo test -p oxigent-core tools::registry tools::schema`
- `cargo test -p oxigent-core --test tool_schema`
- `cargo test -p oxigent-it --test schema_refs --features oxigent-model/test-connector`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003)
- [ ] No schema causes a network or file access
- [ ] Progress reported
