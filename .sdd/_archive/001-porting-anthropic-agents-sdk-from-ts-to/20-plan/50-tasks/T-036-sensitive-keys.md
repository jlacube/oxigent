---
id: "C001-T-036"
title: "Withhold and report sensitive keys until the folder is trusted"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-035]
implements: [C001-REQ-0823, C001-REQ-0824, C001-REQ-0833]
satisfies_ac: []
verified_by: [C001-TS-0829, C001-TS-0830, C001-TS-0832, C001-TS-0843, C001-TS-0848, C001-TS-0849, C001-TS-0809, C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0852, C001-TS-0801, C001-TS-0826, C001-TS-0814, C001-TS-0828, C001-TS-0847]
components: [C001-COMP-006]
risk_refs: []
estimate: L
report: { commit: 0bb5eba, completed_at: 2026-12-01, notes: "sensitive keys withheld until trusted, applied once trusted, reported by name in a settings_not_in_effect notice; TC-029 to TC-033 extensions; CI green" }
---

# C001-T-036 — Withhold and report sensitive keys until the folder is trusted

## Intent

Withhold the sensitive keys (allow rules, `env`, key helper and the others of C001-REQ-0823) of
`.claude/settings.json` and `.claude/settings.local.json` until the folder is trusted, apply every
honoured key once it is, and report the withheld keys by name in the init message and a warning.

- **Interfaces:** C001-IF-007; C001-IF-002 §4 (init fields); C001-IF-001 §9.
- **Trust-filter scenarios (`60-test-plan.md` §8, critic CR-19):** the scenarios whose untrusted outcome relies on a withheld key, or whose trusted outcome relies on a sensitive key applied, run here, the first task with the filter: the untrusted-outcome scenarios of C001-T-035 and the two tenants of C001-TS-0809 (extensions of C001-TC-033 and C001-TC-029), C001-TS-0801 and C001-TS-0814 (trusted allow rules of the project and local files), C001-TS-0826 (programmatic layer not withheld), C001-TS-0828 and C001-TS-0847 (deny and ask rules left in place). The Bash call of C001-TS-0809 is a stub tool (`60-test-plan.md` §8 rule 3).
- **Weak spot (`60-test-plan.md` §8 "Known weak spots", §11 items 44 and 61):** the "no key helper runs" step of C001-TS-0830 passes trivially here, because the key helper does not exist before C001-T-050 (C001-M-04). Its other steps already prove the withholding here: the first model request carries the option key, the redirected base URL receives no request and no tool subprocess environment holds the project file's key. C001-T-050 re-runs C001-TS-0830 with a real helper configured and also lists it in its `verified_by`; the scenario counts when both tasks are done (`60-test-plan.md` §8 rule 4). The key-helper step of the last row of C001-TS-0848 is the same case; the `apiKeyHelper` row of C001-TS-0832 cannot pass before C001-T-050 and runs only there (rule 4).
- **Scenarios run elsewhere:** C001-TS-0831 rewrites the shared file after turn 1 and needs the turn-start reload of C001-T-047, so it runs there.
- **Size:** L (20 scenarios). The branch C001-T-045 → C001-T-032 → C001-T-033 → C001-T-034 → C001-T-035 → C001-T-036 → C001-T-079 ends on day 25 with C001-T-032 and C001-T-033 at S, tied with the critical path (`40-work-breakdown.md`; `60-test-plan.md` §11 item 63).
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/settings/merge.rs` › trust filter | Drops sensitive keys of the two project files when not trusted |
| modify | `crates/oxigent-core/src/session/init.rs` › withheld-keys field | Names only |
| add | `crates/oxigent-core/tests/sensitive_keys.rs` › tests | Trusted and untrusted runs; permission outcomes of Bash, WebFetch, Write and Read calls through stub tools under the built-in names with their C001-IF-013 input schemas (`60-test-plan.md` §8 rule 3); without C001-TS-0831; without the `apiKeyHelper` row of C001-TS-0832 |
| modify | `crates/oxigent-core/tests/trust.rs` (created by C001-T-035) › tests | The permission outcomes of C001-TS-0833, C001-TS-0834, C001-TS-0836, C001-TS-0838, C001-TS-0841, C001-TS-0842, C001-TS-0850, C001-TS-0852 (extension of C001-TC-033) |
| modify | `crates/oxigent-core/tests/store.rs` (created by C001-T-031) › tests | C001-TS-0809: two tenants with their own storage directories started at the same time (extension of C001-TC-029) |
| modify | `crates/oxigent-core/tests/settings_sources.rs` (created by C001-T-032) › tests | C001-TS-0801 (extension of C001-TC-030) |
| modify | `crates/oxigent-core/tests/settings_validate.rs` (created by C001-T-033) › tests | C001-TS-0826 (extension of C001-TC-031) |
| modify | `crates/oxigent-core/tests/settings_merge.rs` (created by C001-T-034) › tests | C001-TS-0814, C001-TS-0828, C001-TS-0847 (extension of C001-TC-032) |

Every test row runs through stub tools under the built-in names (`60-test-plan.md` §8 rule 3) and
the recording permission handler.

## Preconditions

- C001-T-035 done (through it C001-T-031 to C001-T-034 and the permission engine and callback of C001-T-043 and C001-T-045).

## Step outline (no production code)

1. Mark each merged value with its source file; filter sensitive keys of the two project files by the trust decision (C001-REQ-0823, C001-REQ-0824).
2. Report withheld key names, never values (C001-REQ-0833).
3. Keep deny and ask rules unfiltered (C001-REQ-0822, done in C001-T-034).
4. Add the extensions of C001-TC-029 to C001-TC-033 listed in Targets; each scenario as written, with the trust decision of C001-T-035 and this filter in place.

## Verification

- `cargo test -p oxigent-core --test sensitive_keys`
- `cargo test -p oxigent-core --test trust`
- `cargo test -p oxigent-core --test store`
- `cargo test -p oxigent-core --test settings_sources`
- `cargo test -p oxigent-core --test settings_validate`
- `cargo test -p oxigent-core --test settings_merge`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows; C001-TS-0830 and the last row of C001-TS-0848 without their key-helper steps and C001-TS-0832 without its `apiKeyHelper` row, which count through C001-T-050 (C001-DOD-008)
- [ ] Progress reported
