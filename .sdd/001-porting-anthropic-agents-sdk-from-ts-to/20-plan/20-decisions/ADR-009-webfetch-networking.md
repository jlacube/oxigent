---
id: "C001-ADR-009"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-009 — WebFetch networking: host parsing, pinned resolution, proxy opt-in and connection seam

## Context and problem

C001-IF-012 §10 fixes what WebFetch page requests must do and leaves the mechanism to 20-plan
(architecture §6.2, candidate 9). It requires:

- a WHATWG host parser (C001-REQ-0613);
- literal-host checks in every spelling, and on a direct connection, one name resolution after
  approval with every resolved address checked and the connection pinned to those addresses
  (C001-REQ-0612);
- the same checks on each same-host redirect (C001-REQ-0614);
- direct connections by default (C001-REQ-0628), and the proxy only through the application's
  opt-in, with literal checks only (C001-REQ-0629; Q-proxy-01, Q-proxycli-01);
- the 300 s deadline (C001-REQ-0616) and the media-type check (C001-REQ-0618);
- a connection seam through which every lookup and every connection passes, which tests replace
  and release builds leave out (C001-NFR-006).

Without a decision, an implementer could pick a client whose own resolver or proxy handling
silently bypasses the pinning, which is the hole critic CR-5 found. The C001-NFR-006 test would
then have no seam to observe direct connections.

Forces: reuse of the stack chosen in C001-ADR-001; rustls only (C001-NFR-004); no internal types
in public signatures (C001-CON-12); the one-way crate graph, under which the cli crate reaches
only `oxigent` and `oxigent-protocol` (C001-CON-13, C001-NFR-013); no `unsafe` code
(C001-CON-16); minimal dependencies (Principle 7).

Decision owner: P-01 (sdd-architect proposed, Q-webfetchnet-01); decided 2026-11-28, see
"Decision outcome".

## Considered options

Analysis: [C001-OA-005](OA-005-webfetch-networking.md).

- **A. Own connector on hyper's HTTP/1.1 client connection**: 4.50 (recommended).
- **B. reqwest with hooks** (custom resolver, `Proxy::custom`, connector layer): 3.80. Connections
  to IP-literal hosts and to proxies bypass the seam.
- **C. ureq 3 with its own resolver and transport**: 3.25. A second, blocking HTTP stack.
- D. Do less, with the model client unchanged (3.05): rejected because it violates C001-REQ-0612
  and C001-REQ-0628.

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-webfetchnet-01, Round 2 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "Own connector on hyper (Recommended)"

Chosen: **candidate A.** WebFetch opens its sockets itself
through the connection seam, with hyper's HTTP/1.1 client connection on top. The code that checks
the addresses is then the code that connects, so pinning holds by construction. The crates hyper,
`tokio-rustls`, rustls and `url` are already in the graph with C001-ADR-001, as are its rustls
configuration and provider. There is no near tie: B is 0.70 behind, and it overtakes only if
reqwest 0.13 offers a full custom-connector hook (C001-OA-005, Sensitivity).

The binding points for the implementation:

1. **Parsing and literal checks (steps 2 and 3).**
   - `url` parses the URL; the host comes as `url::Host` (domain, IPv4 or IPv6). The `idna`
     version must include the fix for RUSTSEC-2024-0421 (recalled, to verify).
   - Addresses are classified with `std::net` only: loopback, unspecified, link-local
     (`is_unicast_link_local` for IPv6), and the two single metadata addresses.
   - IPv4-mapped IPv6 forms go through `Ipv6Addr::to_ipv4_mapped()`, not `to_ipv4()`. `to_ipv4()`
     would also convert IPv4-compatible forms, so the refusal set would differ from the table of
     C001-IF-012 §10.
   - The `localhost` and dotless rules apply to domain hosts.
2. **Connection seam.** An internal trait in `oxigent-model` (C001-COMP-002), `#[doc(hidden)]` and
   outside the semver promise (C001-CON-12), with two async operations:
   - `resolve(host, port)` returns the socket addresses;
   - `connect(host, address)` returns a boxed `AsyncRead + AsyncWrite` stream. The host name is
     passed for recording, as C001-TS-0661 asserts.

   Production uses `tokio::net::lookup_host` and `tokio::net::TcpStream::connect`. WebFetch uses
   the seam for every lookup and every connection, the proxy connection included. The model
   client uses its resolve operation (C001-ADR-001, point 7).
3. **Direct path, for each hop.**
   - Resolve once and refuse the call if any address is of a refused kind (step 4).
   - Connect to the checked addresses in resolver order until one succeeds (no Happy Eyeballs).
   - For `https`, run TLS through `tokio-rustls` with the server name taken from the URL host and
     ALPN `http/1.1`. The rustls configuration derives from that of C001-ADR-001: same provider,
     same verifier.
   - Run the `hyper::client::conn::http1` handshake over the stream and send one origin-form
     `GET` with the headers of C001-IF-012 §10 and no `Accept-Encoding`.
   - Use no pool: the connection closes after the hop. The client never follows redirects;
     WebFetch applies C001-REQ-0614 and C001-REQ-0615 itself and repeats steps 2 to 4 for each hop.
4. **Proxy path, only with `web_fetch_via_proxy`.**
   - Proxy selection uses the rule function shared with the model client (C001-ADR-001, point 4)
     for the page URL's scheme. A host excluded by `NO_PROXY`, or an unset or empty variable,
     takes the direct path with all four steps.
   - The proxy host is resolved and connected through the seam. Its address is not checked
     against the refused kinds: the proxy is configured by the user or the application and often
     runs on loopback.
   - `https` page: `CONNECT host:port` through hyper's upgrade support; a status other than 2xx
     gives `network_failure` (ERR-TOOL-020). TLS to the page host then runs inside the tunnel.
   - `http` page: an absolute-form `GET` to the proxy.
   - Proxy URL schemes `http` and `https` are supported; for `https`, TLS to the proxy uses the
     same configuration. Credentials in the proxy URL's user info are sent as
     `Proxy-Authorization: Basic` and handled as secrets (C001-NFR-003). Any other proxy scheme
     gives `network_failure` naming the proxy.
5. **Deadline and cancellation.** C001-REQ-0616's 300 s run from sending the request to the last
   body byte (`tokio::time::timeout`). Connection set-up (TCP, `CONNECT`, TLS) has its own bound of
   the same length, so no stage can hang. Interrupt and drop close the socket by dropping the
   future.
6. **Test connector mechanism.**
   - **Feature.** A non-default cargo feature `test-connector` on `oxigent-model`, forwarded by
     `oxigent` and by the cli crate. This is the only path that C001-CON-13 and C001-NFR-013
     allow. `oxigent-tools` needs no feature, because it takes its connector from `oxigent-model`.
   - **Activation.** With the feature compiled in, a process-wide override slot is available. SDK
     integration tests install a recording connector through a hidden function. A test build of
     the `oxigent` binary reads `OXIGENT_TEST_CONNECTOR` once, naming a JSON table: host names to
     addresses, test addresses to local servers, and a test root certificate. The certificate is
     parsed with the PEM support of `rustls-pki-types`.
   - **Behaviour.** The recording connector records each lookup and connection attempt with host,
     address and port, and refuses every connection not mapped to a test server.
   - **Test crate.** The C001-NFR-006 tests live in an unpublished workspace test crate, so that
     `cargo bench` and release builds of the published crates never unify the feature.
   - **CI check.** CI checks that the release build of the binary resolves without
     `test-connector`, using `cargo tree -e features`. Crate documentation names the feature
     testing-only, outside the semver promise.

```mermaid
sequenceDiagram
  %% WebFetch page request: direct path realizes C001-TS-0653, C001-TS-0654, C001-TS-0661
  %% proxy path (opt-in) realizes C001-TS-0664, C001-TS-0667
  participant C001_COMP_013 as Web tools (WebFetch)
  participant C001_COMP_002 as Model client (connection seam, rustls configuration)
  participant proxy as Proxy (opt-in only)
  participant host as Web host
  C001_COMP_013->>C001_COMP_013: after approval, parse with url, literal-host checks
  alt direct (default, or NO_PROXY match, or variable unset)
    C001_COMP_013->>C001_COMP_002: resolve(host, port)
    C001_COMP_002-->>C001_COMP_013: addresses
    C001_COMP_013->>C001_COMP_013: refuse if any address is of a refused kind
    C001_COMP_013->>C001_COMP_002: connect(host, checked address)
    C001_COMP_002->>host: TCP to the pinned address
    C001_COMP_013->>host: TLS (server name = host), GET over HTTP/1.1
  else proxy (web_fetch_via_proxy and the scheme's variable set)
    C001_COMP_013->>C001_COMP_002: resolve and connect(proxy host, proxy address)
    C001_COMP_002->>proxy: TCP
    C001_COMP_013->>proxy: CONNECT host:443 (https) or absolute-form GET (http)
    proxy->>host: connection resolved by the proxy (weaker check, C001-REQ-0629)
  end
  host-->>C001_COMP_013: status, headers, body within 300 s
```

## Consequences

Good:

- Pinning (C001-REQ-0612) holds for names, IP literals, redirects and rebinding (C001-TS-0654)
  without relying on a library's internals.
- The C001-NFR-006 seam observes every WebFetch lookup and connection, the proxy connection
  included, as C001-IF-012 §10 requires.
- No new crate is expected beyond those C001-ADR-001 brings, and no `unsafe` code is added to the
  workspace (C001-CON-16).

Bad:

- WebFetch has its own HTTP/1.1 request path, a few hundred lines. Proxy tunnelling and proxy
  credentials then exist twice: in reqwest for model requests and in WebFetch for opt-in page
  requests. The shared rule function and one shared test matrix for the C001-IF-014 §2 rules limit
  the drift.
- WebFetch gets no HTTP/2, no connection reuse across hops, and no Happy Eyeballs. An unreachable
  first address delays the hop until its connect attempt fails.

Affected components:

- C001-COMP-013 owns the fetcher, the checks and the redirect handling.
- C001-COMP-002 owns the seam, the rustls configuration and the proxy rule function.
- C001-COMP-014 and C001-COMP-015 only forward the `test-connector` feature and contain no code
  for it.

Affected constraints: C001-CON-12 (the seam stays internal), C001-CON-13 and C001-NFR-013 (the
feature path runs through `oxigent` only), C001-CON-14 (TLS through the C001-ADR-001
configuration), C001-CON-16. No new constraint follows; the release-build exclusion is already
stated in C001-IF-012 §10.

Follow-up tasks for the plan:

1. Verify the facts listed in [C001-OA-005](OA-005-webfetch-networking.md), section "Facts to
   verify": `url` behaviour on the spellings of C001-TS-0624 and C001-TS-0652, the `idna`
   advisory, hyper's `CONNECT` upgrade, no duplicate hyper or rustls versions, and reqwest 0.13's
   connector hooks.
2. Add the CI check of point 6 for the release binary.

Open points, outside this ADR's authority (for the conductor):

- C001-IF-012 §10 sets no limit on the size of a downloaded page; only the converted text is cut
  at 100 000 characters (C001-REQ-0609). A body cap, for example 10 MB with an error result, would
  be a spec revision.
- Decoding of a `charset` other than UTF-8 is not specified. It belongs with the HTML-to-Markdown
  converter decision (architecture §6.2, candidate 5).

## Amendments

The decision text above is unchanged. The notes below take precedence where they differ from it.

### 2026-11-29 — Point 4, unsupported proxy schemes (Q-proxyscheme-02)

- **Amends:** point 4, last bullet, the sentence "Any other proxy scheme gives `network_failure`
  naming the proxy." The rest of point 4 and of the decision stands, including `network_failure`
  (ERR-TOOL-020) for a `CONNECT` status other than 2xx.
- **Decider:** P-01, Q-proxyscheme-02, Round 6 of the [20-plan questions log](../questions-log.md).
  P-01's answer (verbatim): "Same config error everywhere (Recommended)". It extends
  Q-proxyscheme-01 (Round 5), which made such a value a configuration error at session start.
- **Amended rule:** a proxy value that is not an `http` or `https` URL is the same configuration
  error at session start and at every later evaluation of the proxy rules: the turn-start reload
  and WebFetch's opt-in proxy path. One check in the proxy rule function shared with the model
  client (C001-COMP-002, C001-ADR-001 point 4) produces it. The error names the variable, never its
  value. On the opt-in path, WebFetch passes that error on and attempts no connection; it does not
  return `network_failure` for it.
- **Tasks:** C001-T-011 (the check in the shared rule function), C001-T-013 (model client build
  and rebuild), C001-T-047 (turn-start reload), C001-T-063 (WebFetch opt-in path), C001-T-100
  (records the error in C001-IF-014 §2 and `errors.md` in the spec revision).

### 2026-11-29 — Point 4, error code and scheme-less values (spec revision of C001-T-100)

- **Supersedes:** point 4, last bullet, the sentence "Any other proxy scheme gives
  `network_failure` naming the proxy", in the exact terms of the revised spec. It completes the
  amendment above and does not change it.
- **Deciders:** P-01: Q-proxyscheme-02, Round 6 of the [20-plan questions log](../questions-log.md),
  answer (verbatim) "Same config error everywhere (Recommended)"; Q-proxyscheme-03 (open sub-case
  O-3), Round 11 of the [10-spec questions log](../../10-spec/questions-log.md), answer (verbatim)
  "Configuration error (Recommended)".
- **Rule:** on the opt-in proxy path, the proxy variable selected for the page URL's scheme may
  hold a non-empty value that is not an absolute `http` or `https` URL with a host. That value can
  be another scheme (`socks5://…`), a value without a scheme (`proxy.local:3128`) or text that
  does not parse as a URL. It gives the configuration error **ERR-CFG-021** of C001-IF-014 §2
  ("Proxy value check", case 3; `10-spec/50-interfaces/errors.md`). The error names the variable
  as it is set and never its value. WebFetch attempts no connection and never returns
  `network_failure` (ERR-TOOL-020) for it (C001-REQ-0634, C001-AC-0634.1; C001-REQ-0629).
- **Where the check lives:** the proxy rule function of C001-COMP-002 that WebFetch shares with the
  model client (C001-ADR-001 point 4). The session-start check (C001-REQ-0239) and the turn-start
  check (C001-REQ-0240) run first on the same values, so a WebFetch call does not normally meet an
  unchecked value. The WebFetch outcome stays defined for any value that reaches it.
- **Unchanged:** `network_failure` (ERR-TOOL-020) for a `CONNECT` status other than 2xx, and the
  rest of point 4.
- **Tasks:** C001-T-011 (the check), C001-T-063 (the WebFetch opt-in path).

### 2026-12-02 — Point 6, generator of the test certificates (plan critic CR-27)

- **Concerns:** point 6, "Activation", which names "a test root certificate" but no way to make
  one. The decision is unchanged; this note brings a library choice taken in code inside the
  ADRs, as the hand-off rule (`20-plan/handoff.md`, "no library choice outside the ADRs") and
  C001-RISK-011 require.
- **Recorded choice:** `rcgen` 0.14.10, default features off, features `ring`, `pem` and `crypto`
  (MIT OR Apache-2.0). It is a dev-dependency of the unpublished test crate `oxigent-it` (the
  "Test crate" of point 6), added by C001-T-064 and recorded in `docs/dependencies.md`. It
  generates, per test run, the test root and the leaf certificate of the TLS page server that
  C001-TC-108 needs; no key material is committed.
- **Why it fits this decision:**
  - The ring backend is the provider of C001-ADR-001 point 2, so the cargo-deny ban of
    `aws-lc-sys` (C001-ADR-001 point 8, C001-NFR-004) still holds.
  - The root still reaches the connector as PEM text, parsed with `rustls-pki-types`
    (`CertificateDer::from_pem_slice` in `crates/oxigent-model/src/net/test_connector.rs` ›
    `root_certificate_pem`), as point 6 states.
  - As a dev-dependency of a crate that is never published, it is in no published crate and in
    no release build of the binary.
- **Alternatives:**
  - Certificates kept as fixtures, created once and committed: no new crate, but committed key
    material, a fixed expiry date that later breaks the tests, and a manual step to renew them.
  - Generating them at test time with the `openssl` command: an external tool on every runner,
    and the OpenSSL stack that C001-NFR-004 keeps out of the build.
- **Components:** C001-COMP-013 (the TLS page server tests of WebFetch), C001-COMP-002 (the test
  connector that takes the root). **Constraints:** C001-CON-14 and C001-CON-16 are unaffected;
  no workspace code is `unsafe`.
- **Tasks:** C001-T-064 (done).
