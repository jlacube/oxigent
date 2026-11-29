---
id: "C001-T-011"
title: "Connection seam, rustls configuration and proxy rules"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: todo
depends_on: [C001-T-003, C001-T-100]
implements: [C001-REQ-0204, C001-NFR-004, C001-NFR-006]
satisfies_ac: []
verified_by: [C001-TS-02008, C001-TS-02009, C001-TS-02010, C001-TS-02075]
components: [C001-COMP-002]
risk_refs: [C001-RISK-010, C001-RISK-011, C001-RISK-024]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-011 — Connection seam, rustls configuration and proxy rules

## Intent

Build the shared network foundation of C001-ADR-001 and C001-ADR-009 inside `oxigent-model`: the
connection seam (resolve and connect) with its production implementation and the `test-connector`
override slot, the explicit rustls configuration with the ring provider and the platform verifier,
and the proxy rule function of C001-IF-014 §2 over the session's merged environment.

- **Interfaces:** C001-IF-014 §2 as revised by C001-T-100; C001-IF-012 §10 (seam contract).
- **ADRs:** C001-ADR-001 points 2, 3, 4, 7; C001-ADR-009 points 2, 6.
- **Proxy value (Q-proxyscheme-01, Round 5; Q-proxyscheme-02, Round 6):** a proxy variable (`HTTP_PROXY`, `HTTPS_PROXY` or their lowercase forms) whose value is not an `http` or `https` URL is a configuration error that names the variable and never shows its value, as C001-REQ-0237 does for an invalid base URL; it is never retried under C001-IF-014 §7. The check lives in the shared proxy rule function, so every evaluation gives the same error: at session start, at the first request after a turn-start reload that introduces the value (C001-T-047; that turn fails), and on WebFetch's opt-in proxy path (C001-T-063). A value without a scheme is open sub-case O-3, decided by P-01 in C001-T-100; this task follows the recorded answer.
- **Recording proxy:** this task owns the refusing, recording proxy of the `net` fixture (`60-test-plan.md` §2), which C001-TC-009 needs first; C001-T-063 and C001-T-092 reuse it.
- **Spec revision (C001-T-100):** no process-wide rustls `CryptoProvider` and the `aws-lc-sys` ban (C001-ADR-001) are recorded in the spec there; this task already implements them.
- **DoD:** C001-DOD-002, C001-DOD-018, C001-DOD-020 (seam).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/net/seam.rs` › connection seam trait | `resolve(host, port)`, `connect(host, address)`; `#[doc(hidden)]` |
| add | `crates/oxigent-model/src/net/system.rs` › production connector | `tokio::net::lookup_host`, `TcpStream::connect` |
| add | `crates/oxigent-model/src/net/test_connector.rs` › override slot and recording connector | Behind the non-default feature `test-connector`; JSON table from `OXIGENT_TEST_CONNECTOR`; test root certificate via `rustls-pki-types` PEM |
| add | `crates/oxigent-model/src/tls.rs` › rustls `ClientConfig` builder | `builder_with_provider(ring)`, platform verifier; never installs a process-wide provider |
| add | `crates/oxigent-model/src/proxy.rs` › proxy rule function | Case precedence, empty values, `NO_PROXY` suffixes and `*`; reads the merged environment, never writes the process environment; a non-http(s) value is one configuration error naming the variable at every evaluation (Q-proxyscheme-01, Q-proxyscheme-02) |
| add | `crates/oxigent-it/src/recording_proxy.rs` › refusing recording proxy | Records every request target and refuses it; used by C001-TC-009, C001-TC-063 and C001-TC-094 |
| modify | `crates/oxigent/Cargo.toml`, `crates/oxigent-cli/Cargo.toml` › `[features] test-connector` | Forwarding only, no code |

## Preconditions

- C001-T-003 done (reqwest, rustls, ring, verifier, hyper versions verified).
- C001-T-100 done: C001-IF-014 §2 records the proxy-value rule and the O-3 outcome.

## Step outline (no production code)

1. Define the seam trait and the production implementation; keep every type internal (C001-CON-12).
2. Build the rustls configuration once per session from the ring provider and the platform verifier; add the test root when the test connector supplies one.
3. Implement the proxy rule function per C001-IF-014 §2 and write its test matrix (case precedence, empty values, `NO_PROXY` forms, merged `env` key). The function validates the non-empty value it selects every time it is evaluated: a value that does not parse as an `http` or `https` URL (for example `socks5://host:1080`; a value without a scheme as C001-T-100 records it) returns the configuration error naming the variable and never its value (Q-proxyscheme-01, Q-proxyscheme-02; values may hold credentials, C001-NFR-003). Session start evaluates it before the first request; callers never map the error to a retryable failure.
4. Build the refusing, recording proxy in `oxigent-it` for the matrix tests.
5. Implement the `test-connector` slot: process-wide, installable by a hidden function in tests, or read once from `OXIGENT_TEST_CONNECTOR` by a test build of the binary; record each lookup and connection with host, address and port; refuse unmapped connections.
6. Base-URL selection (option over variable, empty counts as unset) lives here as data for C001-T-013.

## Verification

- `cargo test -p oxigent-model net proxy tls`
- `cargo test -p oxigent-model --features test-connector`
- `cargo tree -i aws-lc-sys` is empty

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-002)
- [ ] The proxy rule matrix passes and is shared with WebFetch (C001-T-063)
- [ ] A `socks5://` proxy value fails the session start with a configuration error naming the variable and not showing the value, with no request sent and no retry
- [ ] The rule function returns that same error on every later evaluation (unit test of a second evaluation with a changed merged environment)
- [ ] The recording proxy exists in `oxigent-it` and C001-TC-009 uses it
- [ ] No workspace crate installs a process-wide rustls provider
- [ ] Progress reported
