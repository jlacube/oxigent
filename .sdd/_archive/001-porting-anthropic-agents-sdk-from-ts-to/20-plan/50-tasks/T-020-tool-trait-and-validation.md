---
id: "C001-T-020"
title: "Tool trait, registry, tool names and input-schema validation"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-003, C001-T-007, C001-T-011, C001-T-100]
implements: [C001-REQ-0301, C001-REQ-0302, C001-REQ-0303, C001-REQ-0304, C001-REQ-0325, C001-REQ-0326]
satisfies_ac: []
verified_by: [C001-TC-018]
components: [C001-COMP-004]
risk_refs: [C001-RISK-011]
estimate: M
report: { commit: 52e2d87, completed_at: 2026-11-30, notes: "Tool trait and FnTool, registry with name rule, schema compile/validate per ADR-004 (in-memory refs, regex engine)" }
---

# C001-T-020 — Tool trait, registry, tool names and input-schema validation

## Intent

Provide the public `Tool` trait of C001-IF-001 §7 with closure-friendly construction, the tool
registry, tool-name validation and the JSON Schema handling of C001-IF-012 §2 through `jsonschema`
configured as C001-ADR-004 fixes: explicit dialect, no format assertions, in-memory-only references,
`regex` pattern engine. Every tool input, built-in or custom, passes the same validation.

- **Interfaces:** C001-IF-001 §7; C001-IF-012 §1, §2; errors.md ERR-CFG-009, ERR-TOOL-002.
- **ADRs:** C001-ADR-004.
- **Schema rules recorded by C001-T-100 (Q-specrev-01):** C001-IF-012 §2 and C001-REQ-0303. An external `$ref` is rejected with ERR-CFG-009 naming the tool, without a network request or a file read; references inside the schema resolve in memory (C001-REQ-0325, C001-ADR-004 item 5; C001-TS-03050, C001-TS-03051). A `pattern` or `patternProperties` regular expression with look-around or a backreference is rejected with ERR-CFG-009 naming the tool and the expression; patterns run on the linear-time `regex` engine (C001-REQ-0326, C001-ADR-004 item 6, parity note against the reference; C001-TS-03052 to C001-TS-03054). C001-T-003 found the `regex`-engine option in `jsonschema` 0.63.2 and no reachable resolver feature (`docs/dependencies.md`, C001-ADR-004 section), so the pre-check row of `10-strategy.md` §5 is not needed; `MIT-0` (`borrow-or-share`) is allowed by P-01's decision recorded there. The scenarios as written run in C001-TC-107 (C001-T-116), because they register the tool through the options builder of C001-T-027 and C001-TS-03054 also needs dispatch and the turn loop; this task checks the same rules at the compile and validate functions (C001-TC-018).
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** the scenarios of C001-TC-018 run in its C001-T-113 extension (scripted calls through the turn loop) and its C001-T-116 extension (options builder), and C001-TS-03008 in C001-TC-055 (C001-T-055). This task owns the module-level part of C001-TC-018.
- **DoD:** C001-DOD-003.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent/src/tool.rs` › `Tool` trait, `ToolBuilder`, `ToolOutput`, `ToolContext` | Public API of C001-IF-001 §7 |
| add | `crates/oxigent-core/src/tools/registry.rs` › registry, name rule | Pattern of C001-IF-012 §2 |
| add | `crates/oxigent-core/src/tools/schema.rs` › schema compile and validate | Dialect from `$schema`, top-level `type: object`, ERR-CFG-009 with the reason as a `String` |
| add | `crates/oxigent-core/tests/tool_schema.rs` › tests | Names, dialects; module-level checks of external and in-document references with the recording connector installed, look-around and backreference patterns, linear-time pattern check, invalid input |

## Preconditions

- C001-T-003 (jsonschema API verified), C001-T-007, C001-T-011 (connection seam and recording connector for C001-TS-03050) and C001-T-100 (C001-REQ-0325, C001-REQ-0326 recorded) done.

## Step outline (no production code)

1. Define the public trait and builder exactly as C001-IF-001 §7; no validator type in any public signature.
2. Validate names at options validation (C001-REQ-0302); compile custom schemas once (C001-REQ-0303), mapping build errors to `Error::InvalidInputSchema`.
3. Validate every call input before deserialisation or handler call; failures become ERR-TOOL-002 error results with instance paths (C001-REQ-0304).
4. Build tool definitions for the request (C001-REQ-0301).
5. Module-level checks of C001-TC-018 at the schema compile and validate functions: external `$ref` forms rejected while the connection seam and the file system record no access, internal references resolved, look-around and backreferences rejected in `pattern` and `patternProperties`, other expressions accepted, and a nested-quantifier pattern checked on a hostile input in linear time. The scenarios C001-TS-03050 to C001-TS-03054 as written run in C001-TC-107 (C001-T-116).

## Verification

- `cargo test -p oxigent-core tools::registry tools::schema`
- `cargo test -p oxigent-core --test tool_schema --features oxigent-model/test-connector` (the reference checks install the recording connector)

## Done when

- [ ] The module-level part of C001-TC-018 passes on Linux, macOS and Windows: the name rule, dialect selection, and the schema compile and validate functions; its scenarios count through C001-TC-107, the C001-T-113 and C001-T-116 extensions of C001-TC-018 and C001-TC-055 (C001-DOD-003)
- [ ] The schema compile function refuses each external reference form with ERR-CFG-009 naming the tool while the recording connector records no lookup and no connection and no file is read, resolves in-document references, refuses look-around and backreferences in `pattern` and `patternProperties`, and validates `^(a+)+$` against 100 000 characters "a" followed by "!" in less than 1 s
- [ ] No schema causes a network or file access
- [ ] Progress reported
