---
id: "C001-T-013"
title: "HTTPS transport, authentication headers, base URL validation and the SSE parser"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-02"
status: done
depends_on: [C001-T-011, C001-T-012]
implements: [C001-REQ-0201, C001-REQ-0202, C001-REQ-0236, C001-REQ-0237, C001-NFR-009]
satisfies_ac: []
verified_by: [C001-TC-011]
components: [C001-COMP-002]
risk_refs: []
estimate: L
report: { commit: 5bb5926, completed_at: 2026-11-29, notes: "SSE parser + 10k proptest, auth headers, base-URL ERR-CFG-016, reqwest seam client with proxy rules, no redirects, header timeout" }
---

# C001-T-013 — HTTPS transport, authentication headers and the SSE parser

## Intent

Implement the HTTP implementation of the model-client seam on reqwest (C001-ADR-001): one client
per session with the preconfigured rustls configuration, own proxy rule and seam resolver; the
credential headers; base-URL validation; and the own SSE parser yielding raw events, unknown ones
included, covered by property tests.

- **Interfaces:** C001-IF-014 §2, §5; C001-IF-001 §3 (start errors from `Client::connect` or as the first item of a `Query`), §5.
- **ADRs:** C001-ADR-001 points 1, 4, 5, 7 and its amendment of 2026-11-29 (client rebuilt when a turn-start reload changes the merged proxy variables).
- **Proxy-value error (C001-REQ-0239, C001-REQ-0240; recorded by C001-T-100):** this task carries ERR-CFG-021 from the rule function of C001-T-011 to the start or the turn; the start-check scenarios run in the C001-T-115 extension of C001-TC-009, and C001-T-011 owns the module-level rule matrix of C001-TC-009; the reload scenarios run in C001-T-047.
- **Scenarios (`60-test-plan.md` §8, critic CR-12):** the header and base-URL scenarios run in the C001-T-115 extension of C001-TC-011, the option and start-error scenarios in C001-TC-025 (C001-T-114) and C001-TS-02080 in C001-TC-032 (C001-T-034), because each needs `query()`, the options builder or the turn loop. This task owns the module-level part of C001-TC-011.
- **DoD:** C001-DOD-002, C001-DOD-024 (SSE property tests).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-model/src/http.rs` › HTTP model client | reqwest with default features off, `no_proxy()` plus `Proxy::custom`, `dns_resolver` from the seam, HTTP/1.1 |
| add | `crates/oxigent-model/src/sse.rs` › SSE parser | Byte-stream to raw events; unknown event types preserved |
| add | `crates/oxigent-model/src/auth.rs` › header assembly | `x-api-key` or `Authorization: Bearer`; secrets never in `Debug` |
| add | `crates/oxigent-model/src/base_url.rs` › validation | Absolute `http` or `https` URL; typed configuration error naming the URL |
| add | `crates/oxigent-model/tests/sse_props.rs` › property tests | 10 000 cases of malformed streams, no panic |

## Preconditions

- C001-T-011 and C001-T-012 done.

## Step outline (no production code)

1. Build the reqwest client per session from the C001-T-011 parts; rebuild it when a turn-start reload changes the merged proxy variables (C001-REQ-0836; C001-REQ-0834 holds the permission rules and directories of the reload). ERR-CFG-021 from the proxy rule function at build ends the start (C001-REQ-0239); at a rebuild it ends that turn (C001-REQ-0240); it is never classified as a retryable connection failure (Q-proxyscheme-02). Build the client with the redirect rule of C001-T-011 (redirect policy none, C001-REQ-0241, Q-apiredirect-01), so a 300–399 answer reaches the caller and no request goes to its `Location`.
2. Assemble headers from the selected credential; mark header values sensitive.
3. Validate the base-URL option at options validation and `ANTHROPIC_BASE_URL` at session start (C001-REQ-0236, C001-REQ-0237); empty counts as unset.
4. Write the SSE parser over the response byte stream: field parsing, multi-line data, comments, unknown events passed through.
5. Test against the mock server fixtures and with proptest on random byte streams.

## Verification

- `cargo test -p oxigent-model http sse auth base_url`
- `cargo test -p oxigent-model --test sse_props`

## Done when

- [ ] The module-level part of C001-TC-011 passes on Linux, macOS and Windows: `x-api-key` or `Authorization: Bearer` from a given credential, header values marked sensitive and absent from `Debug`, the base-URL check accepting and rejecting the forms of C001-TS-02076 and C001-TS-02077 with ERR-CFG-016 naming the URL, and the SSE parser on the `sse` fixtures; its scenarios count through C001-TC-025, the C001-T-115 extension and C001-TC-032 (C001-DOD-002)
- [ ] The SSE property test runs 10 000 cases without a panic
- [ ] Progress reported
