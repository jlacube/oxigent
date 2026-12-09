---
id: "C001-T-033"
title: "Settings validation and the programmatic settings layer"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-008, C001-T-032]
implements: [C001-REQ-0817, C001-REQ-0818, C001-REQ-0820, C001-REQ-0821]
satisfies_ac: []
verified_by: [C001-TS-0827, C001-TS-0854, C001-TC-031]
components: [C001-COMP-006, C001-COMP-014]
risk_refs: []
estimate: S
report: { commit: d19e5cd, completed_at: 2026-12-01, notes: "per-entry validation with invalid_entry and invalid_file warnings naming file and key, strict programmatic layer (ERR-CFG-012/011, ERR-PERM); CI green with the start fix in 7071f36" }
---

# C001-T-033 — Settings validation and the programmatic settings layer

## Intent

Validate each settings layer against C001-IF-007 entry by entry: skip an invalid entry with a
warning, skip an unparseable file at query start with a warning, and accept a programmatic
settings layer whose invalid content fails the query with a typed error. No malformed file can
panic the runtime (C001-NFR-009).

- **Interfaces:** C001-IF-007 (`settings.schema.json`); C001-IF-001 §9; errors.md §1, §5.
- **Scenarios run elsewhere:** C001-TS-0821, C001-TS-0822 and C001-TS-0825 end in a deny outcome, which needs the merge of C001-T-034, and run in the C001-T-035 extension of C001-TC-031; C001-TS-0826 checks that the trust filter does not withhold the programmatic layer and runs in the C001-T-036 extension (`60-test-plan.md` §8, critic CR-19).
- **Size:** S: two scenarios and module-level checks (`60-test-plan.md` §11 items 52 and 63).
- **DoD:** C001-DOD-008, C001-DOD-024 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/settings/validate.rs` › per-entry validation | Typed layer from raw JSON, warnings with file and key names, no values |
| add | `crates/oxigent/src/options.rs` › programmatic settings setter and validation | Typed configuration error |
| add | `crates/oxigent-core/tests/settings_validate.rs` › tests and schema fixtures | Module level: every invalid-entry kind, every unparseable text, the programmatic layer parsed; C001-TS-0827, C001-TS-0854. C001-T-035 and C001-T-036 add the other scenarios of C001-TC-031 to the same file |

## Preconditions

- C001-T-008 and C001-T-032 done.

## Step outline (no production code)

1. Parse each file; on a parse error emit the warning of C001-REQ-0818 and use an empty layer.
2. Validate known keys entry by entry; drop invalid entries with the warning of C001-REQ-0817; keep unknown keys ignored.
3. Accept the programmatic layer through the options (C001-REQ-0820); validate it strictly and fail the query on invalid content (C001-REQ-0821).
4. Fixture tests validate sample files against `settings.schema.json` through the C001-T-008 harness.

## Verification

- `cargo test -p oxigent-core --test settings_validate`

## Done when

- [ ] C001-TS-0827, C001-TS-0854 and the module-level part of C001-TC-031 pass on Linux, macOS and Windows: each invalid entry of C001-TS-0821 is dropped from the typed layer with one warning of code "settings.invalid_entry" naming the file and the key while the other entries stay, each text of C001-TS-0822 gives an empty layer and one warning naming the file, and the programmatic layer of C001-TS-0825 parses into a typed layer; C001-TS-0821, C001-TS-0822, C001-TS-0825 and C001-TS-0826 count through the C001-T-035 and C001-T-036 extensions of C001-TC-031 (C001-DOD-008)
- [ ] Warnings name files and keys, never values
- [ ] Progress reported
