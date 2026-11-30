---
id: "C001-T-034"
title: "Settings merge, honoured keys and the session environment"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-011, C001-T-033]
implements: [C001-REQ-0239, C001-REQ-0811, C001-REQ-0812, C001-REQ-0813, C001-REQ-0814, C001-REQ-0815, C001-REQ-0816, C001-REQ-0822]
satisfies_ac: []
verified_by: [C001-TS-02088, C001-TS-02080, C001-TS-0812, C001-TS-0813, C001-TS-0815, C001-TS-0816, C001-TS-0817, C001-TS-0819]
components: [C001-COMP-006]
risk_refs: []
estimate: M
report: { commit: 7071f36, completed_at: 2026-12-01, notes: "merge by precedence, list merge with layers, untrusted project files keep deny and ask only, bypass_ignored, session env over an unchanged host feeding credentials, base URL and proxy checks; CI green" }
---

# C001-T-034 — Settings merge, honoured keys and the session environment

## Intent

Merge the layers into the effective settings: scalar keys by the precedence programmatic,
saved-permission, local, project, user; dedicated options win; list keys merge; only the honoured
keys of C001-REQ-0814 take effect; deny and ask rules apply at once (before trust). The `env` key
builds the session environment that tool subprocesses and environment-derived configuration read,
without touching the host process environment.

- **Interfaces:** C001-IF-007; C001-IF-001 §9, §11; C001-IF-014 §2 (merged environment read by the proxy rule).
- **Proxy value from the `env` key (C001-REQ-0239, recorded by C001-T-100):** a proxy variable applied through the `env` settings key passes the same start check as one from the host environment; C001-TS-02088 is verified here because it needs the settings sources and the merge (the rule function itself is C001-T-011). C001-TS-02080 (an `env` key with an invalid `ANTHROPIC_BASE_URL`, from C001-T-013) runs here for the same reason.
- **Scenarios run elsewhere (`60-test-plan.md` §8 rule 3):** C001-TS-0818 and C001-TS-0820 observe a Bash tool result, which a stand-in cannot give, so they run in C001-TC-053 (C001-T-053, C001-M-04). C001-TS-0814, C001-TS-0828 and C001-TS-0847 need the trust decision and the filter (C001-T-035, C001-T-036) and run in the C001-T-036 extension of C001-TC-032 (critic CR-19). C001-TS-0812 and C001-TS-0817 stay: their trust record is a fixture file and their outcomes do not depend on trust (`model` and `hooks` are no sensitive keys).
- **Size:** M (8 scenarios).
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/settings/merge.rs` › `EffectiveSettings` | Precedence, list merge, honoured keys |
| add | `crates/oxigent-core/src/settings/env.rs` › session environment | Host environment overlaid by `env`; read-only view of the host |
| add | `crates/oxigent-core/tests/settings_merge.rs` › tests | Every precedence and list case; host environment unchanged; session start with an `env`-key proxy value failing ERR-CFG-021 before any request (C001-TS-02088); C001-TS-02080 (the `env` key with an invalid `ANTHROPIC_BASE_URL`); permission outcomes through stub tools under the built-in names (`60-test-plan.md` §8 rule 3); module-level check that deny and ask rules of the project and local layers carry their source layer; C001-T-036 adds C001-TS-0814, C001-TS-0828 and C001-TS-0847 |

## Preconditions

- C001-T-011 (proxy rule function) and C001-T-033 done.

## Step outline (no production code)

1. Merge scalars by layer precedence (C001-REQ-0811); let dedicated options override (C001-REQ-0812); merge lists (C001-REQ-0813).
2. Apply only honoured keys; record the source layer of each value for later trust filtering (C001-REQ-0814).
3. Build the session environment: host values overlaid by `env` (C001-REQ-0815); never call `std::env::set_var` (C001-REQ-0816); feed it to the proxy rule (C001-T-011), the base URL and the credential resolver. Add C001-TS-02088: an `env` key setting `HTTPS_PROXY` to `proxy.local:3128` fails the start with ERR-CFG-021 and no request is sent (C001-REQ-0239).
4. Make deny and ask rules of every loaded layer available immediately, independent of trust (C001-REQ-0822).

## Verification

- `cargo test -p oxigent-core --test settings_merge`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-008)
- [ ] A test proves the host environment is unchanged after a session with an `env` key
- [ ] Deny and ask rules of the project and local layers reach the merged rule set with their source layer recorded (module level); C001-TS-0814, C001-TS-0828 and C001-TS-0847 count through the C001-T-036 extension of C001-TC-032
- [ ] Progress reported
