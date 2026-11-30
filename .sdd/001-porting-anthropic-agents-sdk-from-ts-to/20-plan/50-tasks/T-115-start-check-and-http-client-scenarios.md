---
id: "C001-T-115"
title: "Start-check, model-selection, HTTP-client and API-error scenarios over query()"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-028]
implements: [C001-REQ-0201, C001-REQ-0202, C001-REQ-0204, C001-REQ-0211, C001-REQ-0212, C001-REQ-0225, C001-REQ-0237, C001-REQ-0239]
satisfies_ac: []
verified_by: [C001-TS-02008, C001-TS-02009, C001-TS-02010, C001-TS-02075, C001-TS-02085, C001-TS-02086, C001-TS-02087, C001-TS-02089, C001-TS-02023, C001-TS-02024, C001-TS-02025, C001-TS-02001, C001-TS-02003, C001-TS-02079, C001-TS-02050, C001-TS-02051, C001-TS-02072]
components: [C001-COMP-002, C001-COMP-014]
risk_refs: [C001-RISK-024, C001-RISK-025]
estimate: L
report: { commit: 8d2124e, completed_at: 2026-11-30, notes: "start_checks, model_selection, http_client, api_errors extensions; no production change" }
---

# C001-T-115 — Start-check, model-selection, HTTP-client and API-error scenarios over query()

## Intent

Run, as written, the CAP-02 `@mock-http` scenarios whose rules C001-T-010, C001-T-011, C001-T-013
and C001-T-023 build but whose steps need `query()` or a `Client` over the real HTTP client and an
answered request (`60-test-plan.md` §8 rule 1). C001-T-028 is the first task with both; these four
extensions were split from it by the plan re-review to keep it within the L cap (critic CR-12 and
CR-14). The start-check scenarios guard a security outcome: no request is sent and the proxy value
is never shown.

- **Extension of C001-TC-009 (`crates/oxigent-it/tests/start_checks.rs`):** C001-TS-02008, C001-TS-02009, C001-TS-02010 and C001-TS-02075 (base-URL selection), C001-TS-02085, C001-TS-02086, C001-TS-02087 and C001-TS-02089 (proxy-value check at the start of `query()` and `Client::connect`, C001-REQ-0239). The rule matrix stays with C001-T-011.
- **Extension of C001-TC-008 (`model_selection.rs`):** C001-TS-02023 to C001-TS-02025.
- **Extension of C001-TC-011 (`http_client.rs`):** C001-TS-02001, C001-TS-02003, C001-TS-02079.
- **Extension of C001-TC-021 (`api_errors.rs`):** C001-TS-02050, C001-TS-02051 and C001-TS-02072, failures over HTTP and a `Client` turn after them.
- **Interfaces:** C001-IF-014 §2, §5, §7; C001-IF-001 §2, §3, §5; C001-IF-015; `errors.md` §1 ERR-CFG-016, ERR-CFG-021.
- **DoD:** C001-DOD-002.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/start_checks.rs` › tests through `query()` and `Client::connect` | Extension of C001-TC-009 with the refusing recording proxy of C001-T-011 on `127.0.0.1:1080` and `mock-api` |
| add | `crates/oxigent-it/tests/model_selection.rs` › tests through `query()` against `mock-api` | Extension of C001-TC-008 |
| add | `crates/oxigent-it/tests/http_client.rs` › tests through `query()` and a `Client` against `mock-api` | Extension of C001-TC-011 |
| add | `crates/oxigent-it/tests/api_errors.rs` › tests through `query()` and a `Client` against `mock-api` | Extension of C001-TC-021 |

## Preconditions

- C001-T-028 done; through it C001-T-010, C001-T-011, C001-T-013, C001-T-014 and C001-T-015 (via C001-T-027) and C001-T-023 are done, and the `oxigent-it` pattern of C001-T-028 (`mock-api` behind the base-URL option, request-log assertions) exists.

## Step outline (no production code)

1. Start `mock-api` per test and point the base-URL option or `ANTHROPIC_BASE_URL` at it; set the proxy variables per example row in a scrubbed environment.
2. For the start-check scenarios assert ERR-CFG-021 naming the variable, that the error text and its `Debug` output hold no part of the value, that the mock server and the recording proxy recorded nothing, and that no API retry message was emitted.
3. Assert headers and the request target from the mock server's request log for the HTTP-client and model-selection scenarios.
4. Script the failing answers of the API-error scenarios and assert the result message fields and that a `Client` session goes on.
5. A failure that shows a defect in a rule is fixed in the module of the task that built it, with its module-level test extended.

## Verification

- `cargo test -p oxigent-it --test start_checks`
- `cargo test -p oxigent-it --test model_selection`
- `cargo test -p oxigent-it --test http_client`
- `cargo test -p oxigent-it --test api_errors`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002)
- [ ] A `socks5://` or scheme-less proxy value fails the start of `query()` and `Client::connect` with ERR-CFG-021 naming the variable and not showing the value, with no request sent and no retry
- [ ] Progress reported
