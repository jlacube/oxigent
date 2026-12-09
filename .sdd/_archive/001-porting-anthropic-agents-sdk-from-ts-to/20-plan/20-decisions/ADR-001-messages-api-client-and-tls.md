---
id: "C001-ADR-001"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-001 — Messages API client and TLS crypto provider

## Context and problem

The spec leaves the Messages API client and the rustls crypto provider to this ADR (C001-CON-14;
ideation OQ-2, Q-mclient-01). Until they are chosen, the model client C001-COMP-002 cannot be
built, the C001-NFR-004 and C001-NFR-005 checks cannot be configured, and the seam of the
C001-NFR-006 test has no API. Two risks stay open: RK-7 (no official Rust client) and RK-11 (the
build cost of reqwest's default provider, aws-lc-rs).

Forces:

- the wire behaviour of C001-IF-014: the raw event stream (C001-REQ-0123, C001-REQ-0125), the
  retry classification of §7 with the policy of C001-IF-001 §4 (Q-retry-01, Q-retryafter-01), no
  retry after an emitted message (C001-REQ-0226), and the base URL and proxy rules of §2
  (C001-REQ-0204, C001-REQ-0815, C001-REQ-0816);
- cancellation within C001-NFR-002;
- rustls only (C001-NFR-004), no RustSec advisory (C001-NFR-005), the MSRV (C001-NFR-010) and the
  Windows build (C001-NFR-015);
- no dependency type in a public signature (C001-CON-12), the caller's runtime (C001-CON-15), and
  no `unsafe` code in workspace crates (C001-CON-16);
- minimal dependencies (Principle 7) and reversibility (Principle 6).

C001-NFR-001 does not discriminate: its benchmark uses the mocked model client, so the HTTP layer
is outside the measured step.

Decision owner: P-01 (Q-mclient-01); decided 2026-11-28, see "Decision outcome".

## Considered options

Analysis: [C001-OA-004](OA-004-messages-api-client-and-tls.md).

- **A. In-house thin client on reqwest + rustls**: 4.70 (recommended).
- **E. In-house client directly on hyper**: 4.55, more own code on the request path.
- **C. `claudius`**: 3.00; raw-event access and retry semantics unverified, last release
  2026-06-10.
- B. `genai` (2.65) and D. an agent-loop crate such as `rig-core` or `yoagent` (1.65): rejected.

Crypto provider: **ring** 4.00 (recommended), rustls-rustcrypto 3.10 (experimental), aws-lc-rs
2.90 (C build, RK-11); rustls-graviola 2.50 rejected.

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-mclient-01, Round 2 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "In-house on reqwest, ring (Recommended)"

Chosen: **candidate A with the ring provider.** The workspace owns
every behaviour C001-IF-014 specifies: event parsing, retry classification and proxy selection.
reqwest supplies the transport parts in wide use, such as the connection pool, CONNECT tunnelling
and TLS wiring. ring builds on the three CI platforms with the toolchain's C compiler, which closes
RK-11. E is 0.15 behind; the tie-breaker is the lower risk on the request path that every session
uses, with equal reversibility (C001-OA-004, Recommendation).

The binding points of the decision for the implementation of C001-COMP-002:

1. **reqwest only inside `oxigent-model`.** Default features off. Enabled: the rustls feature
   without a bundled provider, and `stream` (feature names to confirm for 0.13). Not enabled:
   `http2`, `gzip`, `charset`, `json` (the crate uses `serde_json` directly), `socks` and any
   native-tls feature. Requests use HTTP/1.1 in CHG-001.
2. **Explicit rustls configuration.** `oxigent-model` builds the `rustls::ClientConfig` with
   `ClientConfig::builder_with_provider` and the ring provider, and hands it to reqwest with
   `use_preconfigured_tls`. No workspace crate installs a process-wide default provider: the host
   application owns that global state (C001-CON-15). The same provider and certificate verifier
   serve WebFetch (C001-ADR-009).
3. **Certificate verification** through the operating system's trust store
   (`rustls-platform-verifier`, built with the explicit provider). Users behind a TLS-inspecting
   proxy, who are the reason C001-IF-014 §2 honours the proxy variables, then need no extra
   option. This is a reversible internal default; the fallback is `webpki-roots`. With the
   `test-connector` feature of C001-ADR-009, tests add a test root certificate, which C001-TS-0661
   and C001-TS-0663 need.
4. **Proxy rules are own code.** One `reqwest::Client` per session.
   - `ClientBuilder::no_proxy()` switches off reqwest's own environment reading. That reading
     would also honour `ALL_PROXY` and might rank the upper-case names differently from §2.
   - One `Proxy::custom` applies the C001-IF-014 §2 rules to the session's merged environment
     (host environment and the `env` settings key).
   - The client is rebuilt when a turn-start reload changes the merged proxy variables.
   - The rule function is shared with WebFetch's opt-in path (C001-ADR-009). The SDK never writes
     the process environment (C001-REQ-0816).
5. **Own SSE parser.** It replaces `eventsource-stream`, whose last release was in 2022
   (C001-R-003 §G). It yields raw events, unknown event types included (C001-REQ-0120,
   C001-REQ-0123), and is covered by the property tests of C001-NFR-009.
6. **Own retry loop.**
   - Classification per C001-IF-014 §7.
   - Header timeout: `tokio::time::timeout` around `send()`, which completes at the response
     headers.
   - `retry-after`: delta-seconds or an HTTP date, honoured up to 60 s.
   - Backoff and jitter per C001-IF-001 §4.
   - Cancellation drops the request future, which closes the connection (C001-NFR-002).
7. **Name lookups through the connection seam.** The model client resolves names through the
   resolve operation of the connection seam (C001-ADR-009), plugged in with
   `ClientBuilder::dns_resolver`. The C001-NFR-006 test therefore sees every model-layer lookup. In
   production, this is the system resolver, the same mechanism as reqwest's default.
8. **Dependency checks in CI.** cargo-deny bans `openssl`, `openssl-sys` and `native-tls`
   (C001-NFR-004). With ring chosen, it also bans `aws-lc-sys`, so that no second provider enters
   the graph. `cargo deny check advisories` runs weekly and on every pull request
   (C001-NFR-005).

## Consequences

Good:

- Every C001-IF-014 behaviour is testable in the workspace against recorded SSE fixtures.
- No external type reaches a public signature (C001-CON-12), and the HTTP crate can be replaced
  inside one module.
- RK-7 is mitigated (no dependency on a community client) and RK-11 is closed if ring passes the
  follow-up checks below.

Bad:

- The workspace owns a few hundred lines of SSE, retry and proxy-rule code with their tests.
- ring has had a maintenance hand-over (recalled, unverified). An unmaintained or vulnerability
  advisory would force the switch to aws-lc-rs, which costs one argument in the configuration
  builder plus the RK-11 build cost.
- One reqwest client per session costs a little memory per concurrent session.

Affected components:

- C001-COMP-002 owns the client, the rustls configuration, the proxy rules and the connection seam.
- C001-COMP-013 reuses the rustls configuration, the proxy rule function and the seam
  (C001-ADR-009).
- C001-COMP-014 and C001-COMP-015 are affected only through the test feature forwarding of
  C001-ADR-009.

Affected constraints:

- C001-CON-14 is settled by this ADR.
- C001-CON-12, C001-CON-13, C001-CON-15 and C001-CON-16 are respected: no `unsafe` code in the
  workspace, and the provider and verifier are safe APIs.

Proposed constraints, for a spec revision (reported, not written, because 10-spec is approved):

- No workspace crate installs a process-wide rustls `CryptoProvider`. Every rustls configuration
  names its provider explicitly.
- The cargo-deny ban list includes `aws-lc-sys` while ring is the provider.

Follow-up tasks for the plan:

1. Verify the facts listed in [C001-OA-004](OA-004-messages-api-client-and-tls.md), section
   "Facts to verify", before the first commit that adds reqwest: reqwest 0.13 feature and API
   names, `cargo deny check` (licences, bans, advisories), `cargo tree -i aws-lc-sys` empty, the
   ring build on the Windows MSVC runner, and the MSRV of reqwest, rustls and ring.
2. Re-check the **verify** items of C001-IF-014 (effort field placement, web search tool version)
   against the live documentation when the client is built.
3. Write a test matrix for the §2 proxy rules: case precedence, empty values, `NO_PROXY` suffixes
   and `*`, and the merged `env` settings key.

Open point, outside this ADR's authority: C001-IF-014 §2 does not say what happens when a proxy
variable holds a value that is not an `http` or `https` URL, for example `socks5://…`. Under §7,
the failed connection would count as a connection failure and be retried 10 times. The plan
should either accept this or raise a spec revision that turns it into a configuration error at
session start.

## Amendments

The decision text above is unchanged. The notes below take precedence where they differ from it.

### 2026-11-29 — Unsupported proxy schemes (Q-proxyscheme-01, Q-proxyscheme-02)

- **Concerns:** the open point at the end of "Consequences" (a retried connection failure) and
  point 4 (the shared rule function and the rebuild on reload). This ADR never named
  `network_failure` for this case; the matching amendment of C001-ADR-009 point 4 is recorded in
  that ADR.
- **Decider:** P-01, in the [20-plan questions log](../questions-log.md): Q-proxyscheme-01,
  Round 5, answer (verbatim) "Config error at start (Recommended)"; Q-proxyscheme-02, Round 6,
  answer (verbatim) "Same config error everywhere (Recommended)".
- **Resolution:** the open point is closed. A proxy value that is not an `http` or `https` URL is
  a configuration error naming the variable, never its value, and is never retried under
  C001-IF-014 §7. One check in the point 4 rule function produces it at session start, at a
  turn-start reload that changes the merged proxy variables (the next turn fails with that error
  instead of rebuilding the client), and on WebFetch's opt-in proxy path.
- **Tasks:** C001-T-011, C001-T-013, C001-T-047, C001-T-063, and C001-T-100 (spec revision of
  C001-IF-014 §2 and `errors.md`).

### 2026-11-29 — Point 4, error code, scheme-less values and the turn-start reload (spec revision of C001-T-100)

- **Concerns:** point 4 and the amendment above. It states them in the terms of the revised spec;
  the decision is unchanged.
- **Deciders:** P-01, in the [10-spec questions log](../../10-spec/questions-log.md):
  Q-proxyscheme-03 (open sub-case O-3), Round 11, answer (verbatim) "Configuration error
  (Recommended)"; Q-proxyreload-01, Round 13, answer (verbatim) "Re-apply proxy vars
  (Recommended)".
- **Error code:** the configuration error of the amendment above is **ERR-CFG-021** of
  C001-IF-014 §2, "Proxy value check" (`10-spec/50-interfaces/errors.md`).
  - It names the first rejected variable, in the order `HTTPS_PROXY`, `https_proxy`,
    `HTTP_PROXY`, `http_proxy`, as it is set, and never its value.
  - A value without a scheme, such as `proxy.local:3128`, is rejected like any other non-`http(s)`
    value (Q-proxyscheme-03), the same rule that C001-REQ-0237 applies to the base URL.
  - Requirements: C001-REQ-0239 (session start), C001-REQ-0240 (turn after a reload),
    C001-REQ-0634 (WebFetch opt-in path, C001-ADR-009 amendments).
- **Merged environment at a turn start** (C001-REQ-0836, the requirement the spec revision added
  for Q-proxyreload-01):
  - In point 4, "the session's merged environment" means the host process environment read at
    query start, merged with the applied `env` settings key.
  - At each turn start, the reload re-applies only the proxy variables of the `env` key from the
    reloaded settings files. The rest of `env` stays as applied at query start, and the SDK
    neither re-reads nor writes the process environment (C001-REQ-0816).
  - So "a turn-start reload changes the merged proxy variables" (point 4) can happen only through
    the proxy variables of `env`.
- **Rebuild or fail:** the check runs at the first request of a turn whose merged proxy variables
  differ from the values that last passed it (C001-IF-014 §2, case 2).
  - If the values pass, the client is rebuilt with them, and every request of that turn uses them.
  - If they fail, no client is rebuilt. The turn ends before that request with the result subtype
    `error_during_execution`, the terminal reason `turn_setup_failed` and the ERR-CFG-021 message
    (C001-REQ-0240). The session stays open, and the next turn evaluates again.
- **Tasks:** C001-T-011, C001-T-013, C001-T-047.
- **Correction, 2026-11-29 (plan critic CR-16):**
  - This note first cited C001-REQ-0834 for the proxy reload.
  - After the spec revision, C001-REQ-0834 covers only the permission rules and the additional
    directories.
  - The proxy reload is C001-REQ-0836. The wording of the note is otherwise unchanged.

### 2026-12-02 — Follow-up 2, WebSearch server-tool version settled (Q-ratifycode-01)

- **Concerns:** follow-up task 2 of "Consequences", its item "web search tool version". The
  decision is unchanged.
- **Decider:** P-01, Q-ratifycode-01, Round 18 of the
  [10-spec questions log](../../10-spec/questions-log.md), answer (verbatim) "Ratify all 7
  (Recommended)". The choice was taken in code, commit `c50e7b1` (C001-T-065), and the spec
  revision of 2026-12-02 records it.
- **Resolution:** the WebSearch secondary request declares the server tool
  `web_search_20250305`, pinned in C001-IF-014 §6 (rationale there; C001-IF-012 §11).
  - Checked against the live documentation on 2026-12-01: `web_search_20260209` adds dynamic
    filtering, runs code on the server and exists only on some models.
  - The secondary request uses the query's model (C001-REQ-0626), so the basic version is
    pinned. A later version needs a spec revision.
- **Not settled by this note:** the other item of follow-up 2, the effort field placement
  (`output_config.effort`). C001-IF-014 §3 still marks it **verify**, and C001-T-014 carries the
  re-check. Follow-up 2 therefore stays open for that item only.
- **Components:** C001-COMP-013, which declares the tool in its secondary request.

### 2026-12-02 — Points 3 and 8, a test-only certificate generator (plan critic CR-27)

- **Concerns:** the test root certificate of point 3 and the dependency checks of point 8. The
  decision is unchanged.
- **Note:** the test certificates are generated by `rcgen` 0.14.10 with its ring backend, a
  dev-dependency of the unpublished test crate `oxigent-it` added by C001-T-064. The ring backend
  keeps `aws-lc-sys` out, so the ban of point 8 holds. The choice, its alternatives and its
  boundary are recorded in the 2026-12-02 amendment of C001-ADR-009 (point 6), which owns the test
  connector and its root certificate.
- **Components:** C001-COMP-002, C001-COMP-013.

## Verification outcome (C001-T-003)

Source: C001-T-003 (commits 6f4bc33 and fd159ed), `docs/dependencies.md`, section
"C001-ADR-001". Every check passed and no fallback was applied, so the decision stands. Pinned:
reqwest 0.13.5, rustls 0.23.46, ring 0.17.14, rustls-platform-verifier 0.7.1. RustSec forces these
minimum versions: rustls 0.23.46, url 2.5.9, ring 0.17.12 and rustls-webpki 0.103.16
(transitive).

Names that differ, with the same behaviour (`10-strategy.md` §5, row "API or feature names
differ"; no decision change):

- **Point 2:** `ClientBuilder::use_preconfigured_tls` is a deprecated alias in reqwest 0.13. The
  pinned name is **`ClientBuilder::tls_backend_preconfigured`**, which uses the
  `rustls::ClientConfig` as given.
- **Point 1:** the rustls feature without a bundled provider is `rustls-no-provider`. It also makes
  `rustls-platform-verifier` a reqwest dependency, so the `webpki-roots` fallback of point 3 would
  not remove that crate from the graph. The new 0.13 default feature `system-proxy` is off with
  default features off.
- **Point 3:** the verifier is built with `Verifier::new(provider)` or
  `Verifier::new_with_extra_roots(roots, provider)`. `ConfigVerifierExt::with_platform_verifier` is
  not used, because it builds the configuration with the process-wide default provider
  (C001-CON-19).

Precisions found by the check (no decision change):

- **Point 1:** reqwest sets no ALPN on a preconfigured configuration. The model client's
  `ClientConfig` sets `alpn_protocols` to `http/1.1` itself or leaves it empty, which matches the
  HTTP/1.1-only rule.
- **Point 7:** a base URL whose host is an IP literal causes no lookup, because hyper-util
  connects without calling the resolver. The seam therefore sees every model-layer lookup, as
  point 7 states, but not every model-layer connection.

Open point for the conductor (outside this ADR's authority): by default, reqwest follows up to 10
redirects. C001-IF-014 does not say what a 3xx answer to a model request does, and a redirect to
another host would contact a host that C001-IF-014 §2 excludes (C001-NFR-006).

Resolution of the open point (no change to the decision):

- **Decider:** P-01, Q-apiredirect-01, Round 14 of the
  [10-spec questions log](../../10-spec/questions-log.md), answer (verbatim) "Never follow
  (Recommended)".
- **Rule:** the model client follows no redirect. Point 4's `reqwest::Client` is built with the
  redirect policy none (`ClientBuilder::redirect(reqwest::redirect::Policy::none())`; C001-T-011
  confirms the name against the pinned 0.13.5, as C001-T-003 did for point 1). The retry loop of point 6 classifies a 300–399
  answer as the non-retried API error ERR-API-009, whose text names the status; no request goes
  to the `Location` URL (C001-REQ-0241; C001-IF-014 §2 "Redirects" and §7). The credential header
  is therefore sent only to the base URL, through the configured proxy when one applies.
- **Rejected:** reqwest's default policy (on a cross-host redirect it strips standard sensitive
  headers such as `authorization`, and `x-api-key` may not be among them), following same-host
  redirects only, and retrying a redirect as a transient failure (it would hide a misconfigured
  base URL).
- **Tasks:** C001-T-011.
