---
id: "C001-T-010"
title: "Compiled model table: aliases, default model, thinking, effort and prices"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-001]
implements: [C001-REQ-0211, C001-REQ-0212]
satisfies_ac: []
verified_by: [C001-TC-008]
components: [C001-COMP-002]
risk_refs: [C001-RISK-009]
estimate: S
report: { commit: 166223c, completed_at: 2026-11-29, notes: "13-model table reviewed 2026-11-29, ModelTable lookups, module-level TC-008; schema gaps raised as D-002" }
---

# C001-T-010 — Compiled model table

## Intent

Compile the release's model table into `oxigent-model`: model IDs, aliases (including `haiku`),
the default model, thinking and effort support, context windows, compaction defaults and prices.
Alias resolution and the default model come from this table only.

- **Interfaces:** C001-IF-015 (`model-table.schema.json`).
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** C001-TS-02023 to C001-TS-02025 are `@mock-http` queries, so they run in the C001-T-115 extension of C001-TC-008 (`model_selection.rs`); this task owns the module-level part of C001-TC-008.
- **Spec revision of 2026-12-02 (defect D-002, raised by this task; Q-modeltable-01, 10-spec questions-log Round 18):** C001-IF-015 gained the optional `reviewed`, `price_tiers` and `thinking.disabled` fields, so the date of step 1 now goes into `reviewed`. Filling them and C001-TS-02099 are C001-T-126; the request and cost code that reads them is C001-T-127 and C001-T-128. The task stays done.
- **DoD:** C001-DOD-002, C001-DOD-035 (review of the table against Anthropic's published pages on the release date).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/data/model-table.json` › table | Data validated against C001-IF-015 at build or test time |
| add | `crates/oxigent-model/src/table.rs` › `ModelTable`, alias resolution, default model | Module level: schema validation, alias resolution, non-alias pass-through, default model |
| add | `crates/oxigent-model/tests/table.rs` › schema and resolution tests | Uses the C001-T-008 harness when available, else a local schema copy |

## Preconditions

- C001-T-001 done.

## Step outline (no production code)

1. Write the table from Anthropic's published model and pricing pages as of the implementation date; record the date in the file.
2. Embed it with `include_str!` and parse it lazily once; a parse failure is a test failure, never a runtime panic path in library code (the table is validated in tests).
3. Resolve aliases to model IDs; unknown names pass through unchanged as model IDs.
4. Expose lookups used by later tasks: thinking support, effort support, context window, compaction default, prices.

## Verification

- `cargo test -p oxigent-model table`

## Done when

- [ ] The module-level part of C001-TC-008 passes on Linux, macOS and Windows: every alias resolves to its model ID, a non-alias value passes unchanged, no model gives the table's default; its scenarios count through the C001-T-115 extension (C001-DOD-002)
- [ ] The table validates against `model-table.schema.json`
- [ ] Progress reported
