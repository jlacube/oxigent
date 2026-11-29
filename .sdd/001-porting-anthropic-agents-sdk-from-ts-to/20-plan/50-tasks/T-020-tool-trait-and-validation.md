---
id: "C001-T-020"
title: "Tool trait, registry, tool names and input-schema validation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-003, C001-T-007, C001-T-100]
implements: [C001-REQ-0301, C001-REQ-0302, C001-REQ-0303, C001-REQ-0304]
satisfies_ac: []
verified_by: [C001-TS-03001, C001-TS-03002, C001-TS-03003, C001-TS-03004, C001-TS-03005, C001-TS-03006, C001-TS-03007, C001-TS-03008, C001-TS-03009, C001-TS-03044, C001-TS-03045]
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
- **Spec revision (C001-T-100, Q-specrev-01):** in-memory-only `$ref` resolution (C001-ADR-004 item 5) and the rejection of a `pattern` that needs look-around or backreferences with ERR-CFG-009 naming the pattern (item 6) are recorded in C001-IF-012 §2 and C001-REQ-0303 there, with new scenarios that the planner adds to `verified_by`; the ADR binds the implementation already. If C001-T-003 found no `regex`-engine option, apply the pre-check row of `10-strategy.md` §5.
- **DoD:** C001-DOD-003.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent/src/tool.rs` › `Tool` trait, `ToolBuilder`, `ToolOutput`, `ToolContext` | Public API of C001-IF-001 §7 |
| add | `crates/oxigent-core/src/tools/registry.rs` › registry, name rule | Pattern of C001-IF-012 §2 |
| add | `crates/oxigent-core/src/tools/schema.rs` › schema compile and validate | Dialect from `$schema`, top-level `type: object`, ERR-CFG-009 with the reason as a `String` |
| add | `crates/oxigent-core/tests/tool_schema.rs` › tests | Names, dialects, external `$ref` refused, invalid input |

## Preconditions

- C001-T-003 (jsonschema API verified), C001-T-007 and C001-T-100 done.

## Step outline (no production code)

1. Define the public trait and builder exactly as C001-IF-001 §7; no validator type in any public signature.
2. Validate names at options validation (C001-REQ-0302); compile custom schemas once (C001-REQ-0303), mapping build errors to `Error::InvalidInputSchema`.
3. Validate every call input before deserialisation or handler call; failures become ERR-TOOL-002 error results with instance paths (C001-REQ-0304).
4. Build tool definitions for the request (C001-REQ-0301).
5. Tests include a schema with an external `$ref` failing with ERR-CFG-009 and no I/O, and a schema whose `pattern` uses look-around failing with ERR-CFG-009 naming the pattern.

## Verification

- `cargo test -p oxigent-core tools::registry tools::schema`
- `cargo test -p oxigent-core --test tool_schema`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-003)
- [ ] No schema causes a network or file access
- [ ] Progress reported
