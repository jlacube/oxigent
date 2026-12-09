---
id: "C001-T-124"
title: "Context-threshold scenarios through compaction and project-context scenarios of earlier tasks"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-073, C001-T-074]
implements: [C001-REQ-1002, C001-REQ-1016, C001-REQ-1017, C001-REQ-1018, C001-REQ-0227, C001-REQ-0743, C001-REQ-0808]
satisfies_ac: []
verified_by: [C001-TS-1005, C001-TS-1006, C001-TS-1007, C001-TS-1008, C001-TS-1048, C001-TS-1049, C001-TS-1050, C001-TS-1051, C001-TS-1052, C001-TS-1053, C001-TS-1054, C001-TS-1055, C001-TS-02054, C001-TS-0758, C001-TS-0808]
components: [C001-COMP-008, C001-COMP-009, C001-COMP-007]
risk_refs: [C001-RISK-008]
estimate: L
report: { commit: 7deb269, completed_at: 2026-12-04, notes: "Threshold rows TS-1005..1008, 1048, 1052..1055 in oxigent-core/tests/compaction.rs with a test table listing test-model-1m at 1M (fallback switches through HTTP 529 overload); TS-1049..1051 need settings and options and run in oxigent-it/tests/compaction_threshold.rs; wired the autoCompactWindow settings key as the threshold when the option is unset (C001-REQ-1016, start.rs); TS-02054, TS-0758, TS-0808 run in oxigent-it/tests/context_prefix.rs (they need the facade's settings, callbacks and Bash, not core project_context.rs); TS-0808 reads the host's ~/.oxigent and checks it unchanged instead of writing a HOME-MEMORY file there; workspace 1364 passed (-j 1, 2 threads), clippy clean" }
---

# C001-T-124 — Context-threshold scenarios through compaction and project-context scenarios of earlier tasks

## Intent

Run, as written, scenarios whose rules earlier tasks build but whose steps need compaction
(C001-T-074) or the project-context loader (C001-T-073). The plan re-review split them from
C001-T-074 (15 to 27 scenarios) and C001-T-073 (23 to 26 scenarios) to keep both within the L cap
(critic CR-14).

- **Extension of C001-TC-024 (`crates/oxigent-core/tests/compaction.rs`):** C001-TS-1005 to C001-TS-1008 and C001-TS-1048 to C001-TS-1055, the threshold scenarios of the context account of C001-T-026; each observes a summary request, which compaction sends (`60-test-plan.md` §8).
- **Extension of C001-TC-074 (`project_context.rs`, `crates/oxigent-it/tests/context_prefix.rs`):** C001-TS-02054 (from C001-T-014: project context leads every request as a byte-identical prefix, against `mock-api`), C001-TS-0758 (from C001-T-041: configuration in an added directory is ignored) and C001-TS-0808 (from C001-T-031: own files under the storage directory with a transcript and CLAUDE.md files).
- **Interfaces:** C001-IF-012 §3; C001-IF-015; C001-IF-007; C001-IF-010 §2, §8; C001-IF-014 §3, §4.
- **DoD:** C001-DOD-002, C001-DOD-007, C001-DOD-008, C001-DOD-010, C001-DOD-011.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/tests/compaction.rs` › tests (created by C001-T-074) | Extension of C001-TC-024 with the mocked model client |
| modify | `crates/oxigent-core/tests/project_context.rs` › tests (created by C001-T-073) | C001-TS-0758 and C001-TS-0808 |
| add | `crates/oxigent-it/tests/context_prefix.rs` › tests through `query()` against `mock-api` | C001-TS-02054 |

## Preconditions

- C001-T-073 and C001-T-074 done; through them C001-T-026, C001-T-014, C001-T-031, C001-T-041 and C001-T-067.

## Step outline (no production code)

1. Threshold scenarios: configure the model, the threshold option or settings key per row; script responses whose usage crosses the threshold; assert whether and when the summary request is sent.
2. Project context: build the CLAUDE.md files and added directories per scenario; assert the loaded context and, for C001-TS-02054, the byte-identical prefix of two consecutive requests in the `mock-api` request log.
3. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-core --test compaction`
- `cargo test -p oxigent-core --test project_context`
- `cargo test -p oxigent-it --test context_prefix`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002, C001-DOD-007, C001-DOD-008, C001-DOD-010, C001-DOD-011)
- [ ] Progress reported
