---
id: "C001-T-047"
title: "Reload permission settings at each turn start"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-03"
status: done
depends_on: [C001-T-011, C001-T-036, C001-T-046]
implements: [C001-REQ-0240, C001-REQ-0834, C001-REQ-0835, C001-REQ-0836]
satisfies_ac: []
verified_by: [C001-TS-0844, C001-TS-0845, C001-TS-0846, C001-TS-0856, C001-TS-0857, C001-TS-0858, C001-TS-0859, C001-TS-0860, C001-TS-02090, C001-TS-02091, C001-TS-0798, C001-TS-0831]
components: [C001-COMP-006, C001-COMP-005, C001-COMP-002]
risk_refs: [C001-RISK-024]
estimate: M
report: { commit: 2599f05, completed_at: 2026-12-01, notes: "Turn-start reload (rules, directories, proxy variables) with swappable model client; core and facade scenarios green in CI" }
---

# C001-T-047 — Reload permission settings at each turn start

## Intent

Re-read the permission-relevant settings and the proxy variables of the `env` key at each turn
start, rebuild the compiled rule sets and the proxy rules, fail the turn on a reloaded proxy value
that is not an `http` or `https` URL, keep the last valid content of a file that became broken, and
re-apply session overlays and failed saves after the reload. This task checks C001-TS-0856 and
C001-TS-0857 without their Bash-output steps, because it does not depend on the Bash tool;
C001-T-053 (C001-M-04) checks those steps (`60-test-plan.md` §8 and §11 item 7).

- **Interfaces:** C001-IF-007; C001-IF-011 §10; C001-IF-014 §2 ("Where it runs": after a turn-start reload); `errors.md` §1 ERR-CFG-021.
- **ADRs:** C001-ADR-001 point 4 and its amendment of 2026-11-29 (the model client is rebuilt when the merged proxy variables change).
- **Reload scope (C001-REQ-0834 and C001-REQ-0836, split by critic CR-31 from the amendment of Q-proxyreload-01, 10-spec questions-log Round 13, "Re-apply proxy vars"):** a turn start applies the permission rules and the additional directories (C001-REQ-0834) and, to the proxy rules of C001-IF-014 §2 only, the proxy variables `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY`, `http_proxy`, `https_proxy` and `no_proxy` of the loaded files' `env` key, as the files are on disk then (C001-REQ-0836); the environment of tool subprocesses and of the key helper keeps the query-start values, so `echo "[$HTTP_PROXY]"` in Bash prints "[]" after a reload added the variable (C001-TS-0857). Every other `env` entry, the default mode, `apiKeyHelper`, `model` and `autoCompactWindow` keep their query-start value; the host process environment is not read again; trust rules apply to reloaded content (C001-REQ-0822, C001-REQ-0823).
- **Proxy value after a reload (C001-REQ-0240; Q-proxyscheme-02, 20-plan Round 6):** when the reload changes the merged proxy variables, the shared rule function of C001-T-011 checks them before the turn's first request. A value that is not an absolute `http` or `https` URL, the scheme-less value of O-3 included (Q-proxyscheme-03, 10-spec Round 11), fails that turn with ERR-CFG-021 naming the variable, never its value, and is not retried; the session stays open and the next turn checks again (C001-TS-02091).
- **Trust and sensitive keys (ordering gap found in this pass):** C001-TS-0860 writes a proxy variable into an untrusted project file and expects it not to be re-applied; that needs the trust decision of C001-T-035 and the withholding of sensitive keys of C001-T-036, so this task depends on C001-T-036.
- **Scenarios moved here (critic CR-19):** C001-TS-0798 (from C001-T-046) and C001-TS-0831 (from C001-T-036) rewrite a settings file between turns, so they need this task (`60-test-plan.md` §8); they run as the extensions of C001-TC-044 and C001-TC-034.
- **Size (critic CR-14, CR-19):** twelve scenarios, the forwarding mode of the recording proxy and the client-rebuild hand-off; the estimate is M (was S), at the M limit of the sizing rule (`10-strategy.md` §6).
- **DoD:** C001-DOD-007, C001-DOD-008, C001-DOD-014 (reload cost inside the benchmark).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-core/src/settings/reload.rs` › turn-start reload | Change detection by modification time and length, last-valid cache; re-applies the six proxy variables of the `env` key only |
| add | `crates/oxigent-core/tests/reload.rs` › tests | Edit between turns, broken file, overlays kept, proxy variables re-applied while other `env` entries stay, reloaded unsupported proxy value failing the turn; permission outcomes through stub tools under the built-in names (`60-test-plan.md` §8 rule 3) |
| modify | `crates/oxigent-it/src/recording_proxy.rs` › forwarding mode | Forwards and records requests, so C001-TS-0856, C001-TS-0857, C001-TS-0859 and C001-TS-0860 can show whether turn 2 goes through the proxy a reload introduced (`60-test-plan.md` §2 `net`) |
| modify | `crates/oxigent-core/tests/updates.rs` (created by C001-T-046) › tests | C001-TS-0798 (extension of C001-TC-044), through stub tools under the built-in names (`60-test-plan.md` §8 rule 3) |
| modify | `crates/oxigent-core/tests/sensitive_keys.rs` (created by C001-T-036) › tests | C001-TS-0831 (extension of C001-TC-034), through stub tools under the built-in names (`60-test-plan.md` §8 rule 3) |

## Preconditions

- C001-T-011 (shared proxy rule function), C001-T-036 (trust filter of sensitive keys) and C001-T-046 done; through C001-T-011, C001-T-100 has recorded C001-REQ-0240, C001-REQ-0834 and C001-REQ-0836.

## Step outline (no production code)

1. At turn start, re-read changed settings files off the session task; rebuild the rule sets and directories (C001-REQ-0834, C001-TS-0858), and overlay the six proxy variables of the reloaded `env` key on the host values read at query start, for the proxy rules only (C001-REQ-0836; C001-TS-0857, `NO_PROXY` in C001-TS-0859). Trust rules apply to the reloaded content, so a proxy variable in an untrusted project file is not re-applied (C001-TS-0860). Leave every other `env` entry, the tool-subprocess and key-helper environments and the other keys as loaded at query start (C001-TS-0856).
2. When the merged proxy variables changed, evaluate them through the shared proxy rule function of C001-T-011 and hand the result to the model client rebuild of C001-T-013 before the turn's first request. ERR-CFG-021 fails that turn with the result of C001-TS-02090 (subtype `error_during_execution`, terminal reason `turn_setup_failed`), sends no request and no retry message; the session stays open (C001-REQ-0240, C001-TS-02091).
3. On a parse failure keep the last valid content and warn (C001-REQ-0835).
4. Re-apply session overlays (C001-REQ-0771 behaviour from C001-T-046).

## Verification

- `cargo test -p oxigent-core --test reload`
- `cargo test -p oxigent-core --test updates`
- `cargo test -p oxigent-core --test sensitive_keys`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-007, C001-DOD-008); C001-TS-0856 and C001-TS-0857 without their Bash-output steps, which C001-T-053 checks
- [ ] An `env` settings edit that introduces `HTTP_PROXY=proxy.local:3128` or a `socks5` URL fails the next turn with ERR-CFG-021 as at session start, with no request sent and no value shown; a later edit to an empty value lets the next turn succeed
- [ ] A reload changes the proxy variables only; the credential and base URL keep their query-start values (C001-TS-0856 and C001-TS-0857 without their Bash-output steps; C001-T-053 checks that the Bash environment keeps its query-start values)
- [ ] Progress reported
