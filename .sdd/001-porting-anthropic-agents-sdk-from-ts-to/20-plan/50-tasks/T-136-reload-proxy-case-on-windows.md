---
id: "C001-T-136"
title: "Turn-start proxy merge compares variable names without regard to case on Windows"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-034, C001-T-047]
implements: [C001-REQ-0815, C001-REQ-0836]
satisfies_ac: []
verified_by: [C001-TC-045]
components: [C001-COMP-014, C001-COMP-006, C001-COMP-002]
risk_refs: [C001-RISK-024]
estimate: S
report: { commit: 3cdf50f, completed_at: 2026-12-06, notes: "Windows proxy name case at turn-start reload and env merge via settings::env::same; red 7 unit + regression on Windows; CI 47639099973 green" }
---

# C001-T-136 — Turn-start proxy merge compares variable names without regard to case on Windows

## Intent

Fix a code fault found by the scenario sweep of 2026-12-06. At session start the session
environment replaces a host variable by an `env` entry whose name differs only in letter case on
Windows (`crates/oxigent-core/src/settings/env.rs`, `same` and `overlay`). The turn-start reload
of C001-T-047 merges the proxy variables letter for letter instead
(`crates/oxigent/src/start.rs` › `proxy_vars`, `overlay_proxy` and the start-environment filter of
`Reload::run`; `crates/oxigent-core/src/settings/reload.rs` › the `PROXY_VARIABLES` filter). So on
Windows a reloaded `HTTPS_PROXY` does not replace a host `https_proxy`, and the host value keeps
winning under the lower-case rule. That contradicts C001-REQ-0815, C001-REQ-0836 and the Windows
rule of C001-IF-014 §2. The settings merge has the same fault for the `env` key
(`crates/oxigent-core/src/settings/merge.rs:147-148`): it keeps the first entry per name letter for
letter, so on Windows a higher layer's `HTTPS_PROXY` and a lower layer's `https_proxy` both stay
(plan critic CR-78). This task makes the turn-start merge and the `env` merge follow the
session-start rule and adds the regression tests.

- **Mixed-case names (Q-mixedcaseproxy-01, 10-spec questions-log Round 47, "Keep as built"):** only
  the all-upper and all-lower spellings are read as proxy variables. An entry spelled another way,
  such as `Http_Proxy`, is not read on any platform (C001-IF-014 §2); on Windows it still names the
  same variable as `http_proxy` for the replacement rule. This task does not change what is read.

- **Interfaces:** C001-IF-014 §2 "Proxy variables" (Windows rule; "the other proxy variables").
- **Placement:** no open C001-M-06 task has these files in its Targets (C001-T-086 and C001-T-106
  are CLI prompt tasks), so the fix is its own task; C001-T-047 (done) is not reopened.
- **Test case:** a regression extension of C001-TC-045 (no scenario; C001-TS-0857 stays with
  C001-T-047 and C001-T-053).
- **DoD:** C001-DOD-008.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent/src/start.rs` › `proxy_vars`, `overlay_proxy`, `Reload::run` | Names compared through the one platform rule of `settings::env` (case-insensitive on Windows, letter for letter elsewhere): a later layer's entry removes every earlier entry of the same variable before it is added, and the start-environment filter drops every case variant of a proxy name |
| modify | `crates/oxigent-core/src/settings/reload.rs` › proxy filter of `Reloader::reload` | Selects the proxy entries of the reloaded `env` key by the same name rule |
| modify | `crates/oxigent-core/src/settings/env.rs` › `same` | Made reachable from `start.rs`, `reload.rs` and `merge.rs`, so one function holds the rule |
| modify | `crates/oxigent-core/src/settings/merge.rs` › `env` merge (`:147-148`) | A lower layer's entry is added only when no higher layer holds the same variable under `settings::env::same`: on Windows a higher layer's entry removes the lower-layer case variants; elsewhere names stay compared letter for letter (CR-78) |
| add | `crates/oxigent-core/src/settings/merge.rs` › unit test (`#[cfg(test)]`) | Local `env` `HTTPS_PROXY` = B over user `env` `https_proxy` = A: on Windows one entry, spelled `HTTPS_PROXY`, valued B; on Linux and macOS both entries (CR-78) |
| add | `crates/oxigent/src/start.rs` › unit tests (`#[cfg(test)]`) | The merge of host, reloaded and option layers for each of the three proxy names in both letter cases |
| modify | `crates/oxigent/tests/reload.rs` › Windows regression test (`#[cfg(windows)]`) | Host `http_proxy` naming one forwarding recording proxy, reloaded `HTTP_PROXY` naming a second one: every request of turn 2 goes through the second proxy only |

## Preconditions

- C001-T-034 (session environment and its name rule) and C001-T-047 (turn-start reload) done.

## Step outline (no production code)

1. Write the tests first and record that they fail on the code as built on Windows.
2. Unit tests in `start.rs`: host layer `https_proxy` = A, reloaded layer `HTTPS_PROXY` = B. On
   Windows the merged map holds one entry for that variable, spelled `HTTPS_PROXY`, valued B; on
   Linux and macOS both entries stay and the lower-case rule of C001-IF-014 §2 picks A. Same for
   `http_proxy`/`HTTP_PROXY` and `no_proxy`/`NO_PROXY`, and for an option-layer entry over a
   reloaded one. One more row, `Http_Proxy` (Q-mixedcaseproxy-01): host layer `http_proxy` = A,
   reloaded layer `Http_Proxy` = C. On Windows the merged map holds one entry for that variable,
   spelled `Http_Proxy`, valued C, and that entry is not read, so no HTTP proxy is configured from
   it; on Linux and macOS both entries stay and A is read. In `merge.rs`, the unit test of the
   Targets row shows the same rule for the `env` key across settings layers.
3. Regression test in `crates/oxigent/tests/reload.rs` under `#[cfg(windows)]`. The host value
   cannot be set in-process (`std::env::set_var` is not used by the tests), so the test re-runs its
   own test binary as a child with `http_proxy` set to a first forwarding recording proxy. This is
   the child-mode pattern of `crates/oxigent-it/tests/resume.rs`. Turn 1 goes through the first
   proxy. A local settings `env` edit then sets `HTTP_PROXY` to a second forwarding recording proxy.
   Every request of turn 2 is recorded by the second proxy and none by the first. The mock API is
   plain HTTP, so `HTTP_PROXY` is the variable that applies.
4. Route every name comparison of the turn-start merge through `settings::env::same`: the
   `proxy_vars` filter, `overlay_proxy`, the start-environment filter of `Reload::run` and the
   `PROXY_VARIABLES` filter of `Reloader::reload`. Route the `env` merge of `merge.rs` through it
   too, so a higher layer's entry removes the lower-layer case variants on Windows. ERR-CFG-021 keeps naming the variable as its
   entry spells it (C001-IF-014 §2 "Outcome").
5. Run `cargo test -p oxigent --test reload` and `cargo test -p oxigent-core --test reload` on the
   three platforms; the existing scenarios of C001-T-047 still pass.

## Verification

- `cargo test -p oxigent --lib start::` (unit tests of the merge)
- `cargo test -p oxigent-core --lib settings::merge` (unit test of the `env` merge)
- `cargo test -p oxigent --test reload` (the Windows regression test on `windows-latest`)
- `cargo test -p oxigent-core --test reload`

## Done when

- [ ] On Windows a reloaded proxy variable replaces a host or earlier entry whose name differs only in letter case; on Linux and macOS names stay compared letter for letter (C001-REQ-0815, C001-REQ-0836, C001-IF-014 §2)
- [ ] The `env` merge of `merge.rs` keeps only the highest layer's entry of a variable on Windows (CR-78), and the `Http_Proxy` row of step 2 holds (Q-mixedcaseproxy-01)
- [ ] The unit tests pass on the three platforms and the regression test passes on Windows, after failing on the code as built
- [ ] The C001-T-047 scenarios in `crates/oxigent/tests/reload.rs` and `crates/oxigent-core/tests/reload.rs` still pass on the three platforms
- [ ] Progress reported
