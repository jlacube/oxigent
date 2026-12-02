---
id: "C001-T-126"
title: "Model table: price tiers, disabled-thinking rule and review date"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-008, C001-T-010]
implements: [C001-REQ-0219, C001-REQ-0232]
satisfies_ac: []
verified_by: [C001-TS-02099]
components: [C001-COMP-002]
risk_refs: [C001-RISK-009]
estimate: S
report: { commit: 03144ce, completed_at: 2026-12-02, notes: "Table reviewed 2026-12-02: Haiku 5.5 tier, disabled-thinking rules, reviewed field; TS-02099 and lookups for T-127/T-128; schema copy already in place" }
---

# C001-T-126 — Model table: price tiers, disabled-thinking rule and review date

## Intent

Defect D-002 (Q-modeltable-01, 10-spec questions-log Round 18) added three optional fields to
C001-IF-015: `price_tiers` per model, `thinking.disabled` per model and a top-level `reviewed` date.
C001-T-010 is done, so this task fills the release table with them, extends the table types and
lookups that C001-T-127 and C001-T-128 read, and checks the table and the refused variants against
the revised schema.

- **Interfaces:** C001-IF-015 (`model-table.schema.json`: `reviewed`, `price_tiers`, `PriceTier`, `thinking.disabled`, `dependentRequired`).
- **Data:** the values come from Anthropic's published pricing and models pages on the implementation date (C001-DOD-035). Hand-off `docs/handoffs/chg-001-spec-revision-handoff.md` §2 D-002 records what the implementer found on 2026-12-02 (the Haiku 5.5 tier above 100 000 prompt tokens; the models that reject or limit `thinking: disabled`); re-check them, do not copy them unchecked.
- **Schema copy first (plan critic CR-22):** the revision changed `10-spec/50-interfaces/model-table.schema.json`, not its copy in `schemas/v1/`. The `metadata` job compares the two byte for byte (C001-T-008, `scripts/ci/check_schemas.py`), so every pull request fails until the copy is updated. Until then, the C001-T-008 harness also validates against the old schema, which refuses the new fields. So this task comes first among the revision tasks (`handoff.md`, rule "The spec revision of 2026-12-02", step 1), and its first commit is the copy. If the conductor's commit of the revised spec already carries the copy, step 1 only checks it.
- **DoD:** C001-DOD-002, C001-DOD-035.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `schemas/v1/model-table.schema.json` › copy of C001-IF-015 (created by C001-T-008) | Byte-identical to `10-spec/50-interfaces/model-table.schema.json` as revised (check of C001-T-008 in the `metadata` job) |
| modify | `crates/oxigent-model/data/model-table.json` › table (created by C001-T-010) | Top-level `reviewed`; `price_tiers` on the models that have a prompt-length tier; `thinking.disabled` on the models that reject or limit disabled thinking |
| modify | `crates/oxigent-model/data/README.md` › review date | Points to the `reviewed` field instead of holding the date |
| modify | `crates/oxigent-model/src/table.rs` › `ModelTable` entry types and lookups | Optional tiers (ascending thresholds) and the disabled-thinking rule (absent counts as accepted); lookups used by C001-T-127 and C001-T-128 |
| modify | `crates/oxigent-model/tests/table.rs` › schema tests (created by C001-T-010) | C001-TS-02099: the release table and its five variants validated against the revised schema through the C001-T-008 harness |

## Preconditions

- C001-T-008 and C001-T-010 done.
- 10-spec G2 approved again with the revised `model-table.schema.json`.

## Step outline (no production code)

1. Copy `10-spec/50-interfaces/model-table.schema.json` over `schemas/v1/model-table.schema.json` as the first commit and run `python3 scripts/ci/check_schemas.py`. This task's pull request is the first one after the revised spec is committed, so the `metadata` job passes from then on.
2. Check the prices, tiers and disabled-thinking support of every model in the table against Anthropic's published pages; write `reviewed` with that date.
3. Add `price_tiers` where a model has a prompt-length tier and `thinking.disabled` where a model rejects disabled thinking or accepts it only up to effort `high`.
4. Extend the parsed entry types with the optional fields; a table without them keeps its meaning (schema description of C001-IF-015).
5. Expose the tier lookup (the tier with the highest threshold below a request's prompt tokens, else the base prices) and the disabled-thinking rule.
6. Write C001-TS-02099: the release table is accepted with and without `reviewed`; a `reviewed` in another format, `price_tiers` without `prices` and a disabled-thinking value outside the set are refused.

## Verification

- `python3 scripts/ci/check_schemas.py`
- `cargo test -p oxigent-model table`

## Done when

- [ ] `schemas/v1/model-table.schema.json` is byte-identical to the revised spec file, and the schema check of the `metadata` job passes
- [ ] C001-TS-02099 passes on Linux, macOS and Windows, and the module-level part of C001-TC-008 still passes (C001-DOD-002)
- [ ] The release table carries `reviewed` with the date of the check (C001-DOD-035)
- [ ] Progress reported
