---
id: "C001-OA-005"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-005 — WebFetch networking: host parsing, pinned resolution, proxy opt-in and connection seam

## Problem

The WebFetch tool of C001-COMP-013 needs a networking layer that C001-IF-012 §10 specifies but
leaves to 20-plan (architecture §6.2, candidate 9). It must provide:

- **Parsing:** a URL host parser with WHATWG semantics, including the numeric IPv4 forms and the
  rejection of zone identifiers (C001-REQ-0613; §10 step 2).
- **Literal checks:** literal-host checks in every spelling (C001-REQ-0612; step 3).
- **Resolution and pinning:** on a direct connection, one name resolution after approval; refusal
  when any resolved address is of a refused kind; connections only to the checked addresses
  (C001-REQ-0612; step 4; C001-TS-0653, C001-TS-0654).
- **Redirects:** the same checks on each followed same-host redirect, at most 10 (C001-REQ-0614).
- **Direct by default:** page requests ignore the proxy variables (C001-REQ-0628; Q-proxy-01).
- **Proxy by opt-in:** with `web_fetch_via_proxy`, a `CONNECT` for `https` and an absolute-form
  `GET` for `http`, with literal checks only (C001-REQ-0629; Q-proxy-01, Q-proxycli-01).
- **Deadline and media type:** the 300 s deadline (C001-REQ-0616) and the media-type check on the
  response headers (C001-REQ-0618).
- **Connection seam:** every lookup and every connection, direct or to a proxy, goes through one
  internal connector with a resolve and a connect operation. Tests replace it to record attempts,
  route documentation addresses (RFC 5737) to local servers and refuse the rest. Release builds do
  not contain it, and 20-plan fixes the mechanism (C001-IF-012 §10, C001-NFR-006).

Binding constraints: rustls only (C001-NFR-004); no dependency type in a public signature
(C001-CON-12); the cli crate depends only on `oxigent` and `oxigent-protocol` among workspace
crates (C001-CON-13, C001-NFR-013); no `unsafe` code (C001-CON-16); minimal dependencies
(Principle 7). The brief asks to reuse the HTTP stack of C001-ADR-001 where possible; this
analysis assumes its recommended candidate (reqwest + rustls with ring, C001-OA-004).

Out of scope: HTML conversion, the 15-minute cache, the secondary request and the refused-address
list itself, which C001-IF-012 §10 fixes.

Evidence: C001-IF-012 §10 and the CAP-06 scenarios (C001-TS-0623 to C001-TS-0667); crate facts
from C001-R-003 §G. Facts marked **(unverified)** are the architect's knowledge without a source
read in this change. No `cargo tree` run was available.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Exactness of the address checks | 30 |
| Testability through the connection seam | 25 |
| Reuse of the ADR-001 stack and few new dependencies | 20 |
| Low implementation effort | 15 |
| Async cancellation and deadline fit | 10 |

- **Exactness of the address checks:** every connection lands only on a checked address, IP
  literals and redirects included, and the proxy path behaves as C001-REQ-0629 states.
- **Testability through the connection seam:** every lookup and connection attempt is observable
  with host, address and port, test addresses can be routed to local servers, and release builds
  leave the seam out (C001-NFR-006, C001-IF-012 §10).
- **Reuse of the ADR-001 stack and few new dependencies:** same crates, same rustls
  configuration and provider, no second HTTP stack (Principle 7).
- **Low implementation effort:** code to write, test and maintain.
- **Async cancellation and deadline fit:** interrupt and drop close the connection at once; the
  300 s deadline is easy to enforce (C001-REQ-0616, C001-CON-15).

## Candidates

- **A. Own connector on hyper's HTTP/1.1 client connection.** `url` parses the URL; `std::net` types
  classify the addresses. The seam (resolve, connect) is the only path to sockets. `tokio-rustls`
  uses the rustls configuration of C001-ADR-001. `CONNECT` goes through hyper's upgrade support.
  One connection per hop, no pool.
- **B. reqwest with hooks.** The model client's crate, with:
  - a custom `dns::Resolve` that resolves through the seam, checks and returns only checked
    addresses (pinning);
  - `Proxy::custom` for the opt-in, or `no_proxy()`;
  - redirects off (`redirect::Policy::none()`);
  - connection recording through `ClientBuilder::connector_layer` (APIs **(unverified)** for
    0.13).

  A variant pre-resolves and pins per call with `resolve_to_addrs`; it scores the same.
- **C. ureq 3 with its own resolver and transport.** A second, blocking HTTP stack on tokio's
  blocking pool; its resolver and transport traits form the seam.
- **D. Do less: the model client unchanged.** Page requests go through the model layer's client
  with literal-host checks only; the proxy variables are honoured as for model requests.

## Scores

| Candidate | Exactness of the address checks | Testability through the connection seam | Reuse of the ADR-001 stack and few new dependencies | Low implementation effort | Async cancellation and deadline fit | Weighted |
|---|---|---|---|---|---|---|
| A. Own connector on hyper's HTTP/1.1 client connection | 5 | 5 | 4 | 3 | 5 | 4.50 |
| B. reqwest with hooks | 4 | 2 | 5 | 4 | 5 | 3.80 |
| C. ureq 3 with its own resolver and transport | 4 | 4 | 2 | 3 | 2 | 3.25 |
| D. Do less: the model client unchanged | 1 | 2 | 5 | 5 | 5 | 3.05 |

Weighted = Σ score × weight, with the weights as fractions 0.30, 0.25, 0.20, 0.15 and 0.10:

- A = 1.50 + 1.25 + 0.80 + 0.45 + 0.50 = 4.50
- B = 1.20 + 0.50 + 1.00 + 0.60 + 0.50 = 3.80
- C = 1.20 + 1.00 + 0.40 + 0.45 + 0.20 = 3.25
- D = 0.30 + 0.50 + 1.00 + 0.75 + 0.50 = 3.05

Justifications:

- **A.**
  - Exactness 5: the code that checks the addresses also opens the sockets, so pinning holds by
    construction for names, IP literals, redirects and the rebinding case of C001-TS-0654.
    `CONNECT` carries the host name, as C001-IF-012 §10 requires; sending the proxy the checked
    address with a `Host` header was rejected under Q-proxy-01.
  - Testability 5: the seam is the only path to sockets. The test connector sees every lookup and
    connection with host, address and port. It routes 192.0.2.0/24 addresses to local servers and
    refuses the rest, which is what C001-TS-0661, C001-TS-0664 and C001-TS-0667 assert.
  - Reuse 4: the crates are already in the graph with C001-ADR-001: hyper, hyper-util, rustls,
    `tokio-rustls`, `http-body-util` and `url` (**(unverified)**, confirm with `cargo tree`). It uses
    the same rustls configuration and provider and adds no crate if the versions unify. It does
    not reuse reqwest's client object.
  - Effort 3: connector, `CONNECT` exchange, TLS set-up and one `GET` per hop, a few hundred lines
    plus tests. No pool and no HTTP/2.
  - Cancellation 5: async throughout; the deadline is one `tokio::time::timeout`, and dropping the
    future closes the socket.
- **B.**
  - Exactness 4: host names resolve only through the custom resolver, so pinning holds for names.
    IP-literal hosts never reach a resolver and rely on step 3. Correctness depends on reqwest never
    resolving outside the hook (believed true of hyper-util's connector, **(unverified)**).
  - Testability 2: the resolver hook can route names to local servers. Connections to IP-literal
    hosts, and to a proxy given by address, bypass it. Recording or refusing a connection attempt
    needs `connector_layer`, whose request type does not expose the target address in 0.12
    **(unverified for 0.13)**. The host name per connection attempt (C001-TS-0661) is not
    available there.
  - Reuse 5: the same client crate as the model layer.
  - Effort 4: the least code.
  - Cancellation 5.
- **C.**
  - Exactness 4: its own resolver and transport give full control. ureq 3 keeps its transport API
    in an "unversioned" module that may change in minor releases **(unverified)**.
  - Testability 4: its traits form a complete seam.
  - Reuse 2: a second HTTP stack and a second TLS configuration path; ureq's default provider must
    be overridden **(unverified)**.
  - Effort 3.
  - Cancellation 2: blocking I/O on the blocking pool. An interrupt abandons the thread instead of
    closing the socket at once, and the deadline depends on ureq's timeouts.
- **D.**
  - Exactness 1: no resolved-address check, no pinning, and the proxy always honoured. This
    violates C001-REQ-0612 and C001-REQ-0628, both Must.
  - Testability 2: only a recording proxy, which cannot see direct connections (critic CR-5,
    C001-NFR-006 rationale).
  - Reuse 5, Effort 5, Cancellation 5.

## Sensitivity

- **A vs B (gap 0.70).** The difference is 0.30 × 1 + 0.25 × 3 − 0.20 × 1 − 0.15 × 1. By weights,
  B leads only when testability weighs almost nothing. Example: exactness 30 %, testability 0 %,
  reuse 35 %, effort 25 % and cancellation 10 %; then A = 4.15 and B = 4.45. Not plausible, because
  C001-NFR-006 and C001-IF-012 §10 make the seam a requirement.
- **Score risk.** B overtakes A if reqwest 0.13 offers a public connector hook that sees each
  connection's socket address and host name and lets tests replace the TCP connect. B's testability
  would then rise to 4 and its exactness to 5, giving B = 4.60 against A's 4.50. This is the one
  verification that can change the recommendation. A switch would only touch the inside of
  C001-COMP-013, because the seam API stays the same.
- **B vs C (gap 0.55).** With the other weights scaled in proportion, C passes B only when
  testability weighs more than about 41 %. Not plausible together with C's blocking model.
- No weights were changed after scoring.

### Facts to verify

1. `url` parses the numeric IPv4 forms of C001-IF-012 §10 to `Host::Ipv4` and rejects zone
   identifiers. Test with the spellings of C001-TS-0624 and C001-TS-0652, and with `[fe80::1%25eth0]`.
2. The `url`/`idna` versions in the graph include the fix for RUSTSEC-2024-0421 (`idna` 1.0 or
   later; recalled, **(unverified)**).
3. hyper 1's client connection supports `CONNECT` with upgrades in the version reqwest pulls.
4. `cargo tree -d` shows no duplicate versions of hyper, rustls or `tokio-rustls` after adding the
   direct dependencies.
5. Whether reqwest 0.13 exposes a full custom-connector hook (the score risk above).

## Presented

1. **A. Own connector on hyper's HTTP/1.1 client connection**: 4.50 (recommended)
2. **B. reqwest with hooks**: 3.80
3. **C. ureq 3 with its own resolver and transport**: 3.25

## Recommendation

**A. Own connector on hyper's HTTP/1.1 client connection** (4.50). It is the only candidate in which
the code that checks the addresses also opens every socket. C001-REQ-0612's pinning and the
C001-NFR-006 seam therefore hold by construction, and it reuses the crates and the rustls
configuration of C001-ADR-001. There is no near tie: B is 0.70 behind.

## Rejected

- **D. Do less: the model client unchanged**: 3.05. It violates C001-REQ-0612 (resolved-address
  check and pinning) and C001-REQ-0628 (direct connection by default), both Must.
