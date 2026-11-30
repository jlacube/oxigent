---
id: "C001-T-116"
title: "Request-shape, custom-tool and schema-rule scenarios over query()"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-028]
implements: [C001-REQ-0216, C001-REQ-0217, C001-REQ-0218, C001-REQ-0219, C001-REQ-0227, C001-REQ-0228, C001-REQ-0229, C001-REQ-0301, C001-REQ-0302, C001-REQ-0303, C001-REQ-0325, C001-REQ-0326]
satisfies_ac: []
verified_by: [C001-TS-02033, C001-TS-02034, C001-TS-02035, C001-TS-02036, C001-TS-02037, C001-TS-02055, C001-TS-02056, C001-TS-02057, C001-TS-02058, C001-TS-02082, C001-TS-03001, C001-TS-03003, C001-TS-03004, C001-TS-03005, C001-TS-03006, C001-TS-03044, C001-TS-03050, C001-TS-03051, C001-TS-03052, C001-TS-03053, C001-TS-03054]
components: [C001-COMP-002, C001-COMP-004, C001-COMP-014]
risk_refs: [C001-RISK-011]
estimate: L
report: { commit: a2f7e92, completed_at: 2026-11-30, notes: "request_shape, custom_tools, schema_rules; no production change" }
---

# C001-T-116 — Request-shape, custom-tool and schema-rule scenarios over query()

## Intent

Run, as written, the scenarios whose rules C001-T-014 (request assembly) and C001-T-020 (tool trait
and schema rules) build but whose steps need multi-request queries or `Client` turns over HTTP, or a
custom tool registered on the options builder through the public `Tool` trait (`60-test-plan.md` §8
rule 1). C001-T-028 is the first task with the facade and the turn loop together; these extensions
were split from it by the plan re-review to keep it within the L cap (critic CR-12 and CR-14).

- **Extension of C001-TC-012 (`crates/oxigent-it/tests/request_shape.rs`):** C001-TS-02033 to C001-TS-02037, C001-TS-02055 to C001-TS-02058 and C001-TS-02082 (thinking, effort, unsupported parameters, prefix order and cache markers across the requests of a query or a `Client` turn).
- **Extension of C001-TC-018 (`crates/oxigent/tests/custom_tools.rs`):** C001-TS-03001, C001-TS-03003 to C001-TS-03006 and C001-TS-03044.
- **C001-TC-107 (`crates/oxigent-it/tests/schema_rules.rs`):** C001-TS-03050 to C001-TS-03054, the schema-reference and pattern rules of the spec revision (C001-REQ-0325, C001-REQ-0326; C001-ADR-004 items 5 and 6), with the recording connector and the mocked model client; the module-level checks stay with C001-T-020.
- **Interfaces:** C001-IF-014 §3, §4; C001-IF-001 §3, §4, §7; C001-IF-012 §1, §2; `errors.md` ERR-CFG-009.
- **DoD:** C001-DOD-002, C001-DOD-003.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/request_shape.rs` › tests through `query()` and a `Client` against `mock-api` | Extension of C001-TC-012; request bodies read from the request log |
| add | `crates/oxigent/tests/custom_tools.rs` › tests through `query()` with custom tools | Extension of C001-TC-018 |
| add | `crates/oxigent-it/tests/schema_rules.rs` › tests through the options builder and `query()` | C001-TC-107, with the recording connector of `test-connector` and the mocked model client |

## Preconditions

- C001-T-028 done; through it C001-T-014 and C001-T-027, and C001-T-020 (through C001-T-022 and C001-T-023).

## Step outline (no production code)

1. Request shape: script multi-request queries and `Client` turns against `mock-api`; compare the recorded bodies with the scenario expectations (prefix bytes, markers, thinking and effort fields, dropped parameters with their warning).
2. Custom tools: register tools through the public builder, script calls, assert the tool definitions of request 1 and the results of request 2.
3. Schema rules: build options with each schema of C001-TS-03050 to C001-TS-03053 and assert ERR-CFG-009 naming the tool (and the expression for patterns) while the recording connector records no lookup or connection and no file is read; run C001-TS-03054 through `query()` with a nested-quantifier pattern on a hostile input and assert the error tool result arrives within 1 s and the handler did not run.
4. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-it --test request_shape`
- `cargo test -p oxigent-it --test schema_rules --features oxigent-model/test-connector`
- `cargo test -p oxigent --test custom_tools`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002, C001-DOD-003)
- [ ] No schema in `schema_rules.rs` causes a lookup, a connection or a file read
- [ ] Progress reported
