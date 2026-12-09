---
id: "C001-T-011"
title: "Connection seam, rustls configuration and proxy rules"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-003, C001-T-100]
implements: [C001-REQ-0204, C001-REQ-0239, C001-REQ-0241, C001-NFR-004, C001-NFR-006]
satisfies_ac: []
verified_by: [C001-TC-009]
components: [C001-COMP-002]
risk_refs: [C001-RISK-010, C001-RISK-011, C001-RISK-024]
estimate: L
report: { commit: e87c761, completed_at: 2026-11-29, notes: "proxy rule matrix + ERR-CFG-021, ring TLS config, connection seam + test connector, redirect rule, recording proxy, provider source search" }
---

# C001-T-011 — Connection seam, rustls configuration and proxy rules

## Intent

Build the shared network foundation of C001-ADR-001 and C001-ADR-009 inside `oxigent-model`: the
connection seam (resolve and connect) with its production implementation and the `test-connector`
override slot, the explicit rustls configuration with the ring provider and the platform verifier,
and the proxy rule function of C001-IF-014 §2 over the session's merged environment.

- **Interfaces:** C001-IF-014 §2 ("Checked values", "Where it runs"; proxy-value rule recorded by C001-T-100); C001-IF-012 §10 (seam contract); `errors.md` §1 ERR-CFG-021.
- **ADRs:** C001-ADR-001 points 2, 3, 4, 7 and its amendment of 2026-11-29 (shared proxy check); C001-ADR-009 points 2, 6.
- **Proxy value (C001-REQ-0239; Q-proxyscheme-01, 20-plan Round 5; Q-proxyscheme-02, Round 6):** a non-empty `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY` or `http_proxy` value that is not an absolute `http` or `https` URL is the configuration error ERR-CFG-021, which names the first rejected variable in the order of C001-IF-014 §2 and never shows its value; `NO_PROXY` does not exempt a value, an empty value counts as unset, and the error is never retried under C001-IF-014 §7. The check lives in the shared proxy rule function, so every evaluation gives the same error: at session start (this task), after a turn-start reload that introduces the value (C001-REQ-0240, C001-T-047), and on WebFetch's opt-in proxy path (C001-REQ-0634, C001-T-063). A value without a scheme such as `proxy.local:3128` gives the same error (O-3, decided by P-01 in Q-proxyscheme-03, 10-spec questions-log Round 11). The `env` settings-key case of the start check (C001-TS-02088) is verified in C001-T-034, which feeds the merged environment to this function.
- **Redirects (C001-REQ-0241; Q-apiredirect-01, 10-spec questions-log Round 14, "Never follow"):** the model client follows no redirect for any Messages API request, the secondary requests of the web tools included (C001-IF-014 §2 "Redirects"). This task owns the rule as part of the shared network configuration: redirect policy none, and the mapping of a 300–399 answer to ERR-API-009 (category `unknown`, text naming the status, never retried; `errors.md`, C001-IF-014 §7). C001-T-013 applies the policy when it builds the reqwest client and C001-T-015 keeps the status out of the retry causes. The end-to-end scenarios need `query()` over HTTP and the turn loop, so C001-TS-02092 and C001-TS-02093 (C001-TC-103, `crates/oxigent-it/tests/api_redirect.rs`) are written and run by C001-T-028, which depends on C001-T-023 and, through C001-T-027 and C001-T-015, on C001-T-013; C001-T-013 depends on this task, so this task cannot depend on it. C001-TS-02094 (the WebFetch secondary request) runs in C001-T-064.
- **Start-check scenarios (`60-test-plan.md` §8, critic CR-12):** for the same reason, C001-TS-02008, C001-TS-02009, C001-TS-02010, C001-TS-02075, C001-TS-02085, C001-TS-02086, C001-TS-02087 and C001-TS-02089 observe `query()`, `Client::connect`, the mock server and the retry loop, so they run in the C001-T-115 extension of C001-TC-009 (`crates/oxigent-it/tests/start_checks.rs`). This task owns the module-level part of C001-TC-009: the rule-function matrix, the hiding of the value in Display and Debug, the second evaluation and the redirect mapping.
- **Recording proxy:** this task owns the refusing, recording proxy of the `net` fixture (`60-test-plan.md` §2), which the module-level part of C001-TC-009 self-tests first; the C001-T-115 extension of C001-TC-009, C001-TC-062, C001-TC-063, C001-TC-108 and C001-TC-094 use it.
- **Provider rule (C001-CON-19; C001-NFR-004 metric (b) and method (b)):** every rustls configuration names its provider explicitly; no workspace crate installs a process-wide `CryptoProvider`; `aws-lc-sys` stays banned while ring is the provider (C001-ADR-001; ring passed C001-T-003, `docs/dependencies.md` C001-ADR-001 section). This task adds the CI source search of method (b) next to the `deny` job of C001-T-002.
- **DoD:** C001-DOD-002, C001-DOD-018, C001-DOD-020 (seam).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/net/seam.rs` › connection seam trait | `resolve(host, port)`, `connect(host, address)`; `#[doc(hidden)]` |
| add | `crates/oxigent-model/src/net/system.rs` › production connector | `tokio::net::lookup_host`, `TcpStream::connect` |
| add | `crates/oxigent-model/src/net/test_connector.rs` › override slot and recording connector | Behind the non-default feature `test-connector`; JSON table from `OXIGENT_TEST_CONNECTOR`; test root certificate via `rustls-pki-types` PEM |
| add | `crates/oxigent-model/src/tls.rs` › rustls `ClientConfig` builder | `builder_with_provider(ring)`, platform verifier; never installs a process-wide provider |
| add | `crates/oxigent-model/src/proxy.rs` › proxy rule function | Case precedence, empty values, `NO_PROXY` suffixes and `*`; reads the merged environment, never writes the process environment; a non-empty value that is not an absolute `http` or `https` URL, scheme-less values included, is ERR-CFG-021 naming the variable at every evaluation (C001-REQ-0239, C001-IF-014 §2) |
| add | `crates/oxigent-model/src/net/redirect.rs` › redirect rule | Redirect policy none for every model request, handed to C001-T-013 with the other client parts; a 300–399 status maps to ERR-API-009 naming the status, not retryable (C001-REQ-0241, C001-IF-014 §2 and §7) |
| add | `crates/oxigent-it/src/recording_proxy.rs` › refusing recording proxy | Records every request target and refuses it; used by C001-TC-009 (self-test and the C001-T-115 extension), C001-TC-062, C001-TC-063, C001-TC-108 and C001-TC-094 |
| modify | `crates/oxigent/Cargo.toml`, `crates/oxigent-cli/Cargo.toml` › `[features] test-connector` | Forwarding only, no code |
| modify | `.github/workflows/ci.yml` › job `deny`, step `no-process-wide-provider`; `scripts/ci/` › source search | Fails when a workspace source installs a process-wide rustls `CryptoProvider` (C001-NFR-004 method (b), C001-CON-19) |

## Preconditions

- C001-T-003 done (reqwest, rustls, ring, verifier, hyper versions verified).
- C001-T-100 done: C001-IF-014 §2, C001-REQ-0239 and `errors.md` §1 (ERR-CFG-021) record the proxy-value rule and the O-3 outcome.

## Step outline (no production code)

1. Define the seam trait and the production implementation; keep every type internal (C001-CON-12).
2. Build the rustls configuration once per session from the ring provider and the platform verifier; add the test root when the test connector supplies one.
3. Implement the proxy rule function per C001-IF-014 §2 and write its test matrix (case precedence, empty values, `NO_PROXY` forms, merged `env` key). The function checks every non-empty proxy variable each time it is evaluated, in the order of C001-IF-014 §2 "Checked values": a value that is not an absolute `http` or `https` URL (for example `socks5://host:1080`, `ftp://proxy.local`, or the scheme-less `proxy.local:3128` of O-3) returns ERR-CFG-021 naming the first rejected variable and never its value (C001-REQ-0239; values may hold credentials, C001-NFR-003). Session start evaluates it before the first request, also when the base URL's scheme would not use the variable (C001-TS-02085); callers never map the error to a retryable failure.
4. Build the refusing, recording proxy in `oxigent-it` for the matrix tests.
5. Implement the `test-connector` slot: process-wide, installable by a hidden function in tests, or read once from `OXIGENT_TEST_CONNECTOR` by a test build of the binary; record each lookup and connection with host, address and port; refuse unmapped connections.
6. Base-URL selection (option over variable, empty counts as unset) lives here as data for C001-T-013.
7. Define the redirect rule of C001-REQ-0241 next to it: redirect policy none, and a 300–399 status mapped to ERR-API-009 whose text names the status, marked not retryable. Unit-test the mapping for 300, 301, 302, 303, 307, 308 and 399. The `query()` scenarios C001-TS-02092 and C001-TS-02093 run in C001-T-028.
8. Add the `no-process-wide-provider` source search to the `deny` job (C001-NFR-004 method (b)).

## Verification

- `cargo test -p oxigent-model net proxy tls redirect`
- `cargo test -p oxigent-model --features test-connector`
- `cargo tree -i aws-lc-sys` is empty

## Done when

- [ ] The module-level part of C001-TC-009 passes on Linux, macOS and Windows; its scenarios count through the C001-T-115 extension (C001-DOD-002)
- [ ] The proxy rule matrix passes and is shared with WebFetch (C001-T-063)
- [ ] The proxy rule function returns ERR-CFG-021, marked not retryable, naming the first rejected variable in the order of C001-IF-014 §2 for a `socks5://`, other-scheme or scheme-less value, accepts `http` and `https` values, skips empty ones, and `NO_PROXY` exempts no value (matrix test)
- [ ] Neither the Display text nor the Debug output of that error contains the rejected value
- [ ] The rule function returns that same error on every later evaluation (unit test of a second evaluation with a changed merged environment)
- [ ] The recording proxy exists in `oxigent-it` and C001-TC-009 self-tests it
- [ ] The redirect rule exists: redirect policy none for model requests and a 300–399 status mapped to a non-retryable ERR-API-009 naming the status, unit-tested
- [ ] No workspace crate installs a process-wide rustls provider, and the `deny` job's source search proves it
- [ ] Progress reported
