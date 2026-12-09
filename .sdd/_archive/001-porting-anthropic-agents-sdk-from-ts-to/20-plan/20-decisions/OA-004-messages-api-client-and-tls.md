---
id: "C001-OA-004"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-004 — Messages API client and TLS crypto provider

## Problem

C001-CON-14 leaves two choices to 20-plan (ideation OQ-2, Q-mclient-01; risks RK-7 and RK-11):

1. the implementation behind the model-client seam of C001-IF-014 §1 in `oxigent-model`
   (C001-COMP-002);
2. the rustls crypto provider.

The client must deliver the wire behaviour of C001-IF-014:

- every raw stream event passed on in order, unknown events included (C001-REQ-0120,
  C001-REQ-0123, C001-REQ-0125);
- the failure classification of §7 and the policy of C001-IF-001 §4: 10 retries, backoff 1 s to
  32 s, `retry-after` honoured up to 60 s, a 60 s header timeout (Q-retry-01, Q-retryafter-01);
- no retry after an emitted assistant message (C001-REQ-0226);
- the base URL and the proxy rules of §2: lower-case name wins, an empty value counts as unset,
  values from the host environment merged with the `env` settings key, which the SDK never writes
  to the process (C001-REQ-0815, C001-REQ-0816);
- cancellation by drop within C001-NFR-002, and a mocked model client for C001-NFR-001, whose
  benchmark excludes the HTTP layer.

Binding constraints: rustls only (C001-NFR-004); no RustSec vulnerability or unmaintained advisory
(C001-NFR-005); stable toolchain at the MSRV of C001-NFR-010, which is the latest stable release
minus 2 with a floor of 1.89 (C001-CON-17); builds on Linux, macOS and Windows (C001-NFR-015); no
`unsafe` code in workspace crates (C001-CON-16); no dependency type in a public signature
(C001-CON-12); library crates on the caller's tokio runtime (C001-CON-15); each dependency
justified (constitution Principle 7).

Out of scope: WebFetch page requests (C001-OA-005), and the HTML, JSON Schema and CLI-parser
crates. Providers that link OpenSSL, such as a rustls provider built on the `openssl` crate, are
excluded upfront by the constitution's Forbidden technologies and are not scored.

Evidence: C001-R-002 §D and §G, C001-R-003 §G (crates.io registry data read on 2026-11-28). Facts
marked **(unverified)** are the architect's knowledge without a source read in this change. No web
source, `cargo deny` or `cargo tree` run was available for this analysis. The section "Facts to
verify" lists the checks that can move a score.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Fit to the Messages API contract | 30 |
| Supply-chain compliance | 25 |
| Low dependency weight and unsafe exposure | 15 |
| Reversibility and control | 15 |
| Low delivery effort and build portability | 15 |

- **Fit to the Messages API contract:** how fully the candidate delivers C001-IF-014 behind the
  seam of §1: raw event stream, retry classification, proxy rules, cancellation, a mockable seam.
- **Supply-chain compliance:** permissive licence, rustls only, maintained, no RustSec advisory,
  no telemetry, stable toolchain within the MSRV.
- **Low dependency weight and unsafe exposure:** crates added to the graph and `unsafe` or non-Rust
  code they bring (Principles 2 and 7).
- **Reversibility and control:** the behaviour is owned by the workspace, and replacing the crate
  stays a change inside one module (C001-CON-12, Principle 6).
- **Low delivery effort and build portability:** code to write and test, and build requirements
  on the CI matrix (C001-NFR-015).

### Crypto provider sub-decision

Every client candidate reaches TLS through rustls, so the provider is scored on its own and does
not change the client ranking.

| Criterion | Weight (%) |
|---|---|
| Build portability | 30 |
| Provider supply-chain compliance | 30 |
| Little non-Rust code | 20 |
| Maturity and TLS coverage | 20 |

- **Build portability:** builds on Linux, macOS and Windows (MSVC) with the Rust toolchain and the
  platform C compiler only, for CI and for downstream applications (RK-11).
- **Provider supply-chain compliance:** licence acceptable to the cargo-deny licence check,
  maintenance, RustSec state.
- **Little non-Rust code:** C, assembly and `unsafe` code the provider brings, and its size.
- **Maturity and TLS coverage:** production use, TLS 1.2 and 1.3 with the suites that
  api.anthropic.com and arbitrary web hosts negotiate.

## Candidates

- **A. In-house thin client on reqwest + rustls** — `reqwest` with default features off and its
  rustls feature without a bundled provider; an own SSE parser, own retry loop and failure
  classification, own proxy selection handed to reqwest as one `Proxy::custom`; the rustls
  `ClientConfig` built by the workspace with an explicit provider and passed in with
  `use_preconfigured_tls` (API names **(unverified)** for reqwest 0.13).
- **B. `genai`** — multi-provider chat client (C001-R-002 §D, C001-R-003 §G) behind the seam.
- **C. `claudius`** — Anthropic-specific client with an agent layer (C001-R-002 §D and §G,
  C001-R-003 §G) behind the seam; the agent layer stays unused.
- **D. Reuse an agent-loop crate (`rig-core`, `yoagent`)** — use the provider client of an agent
  framework (C001-R-002 §D, C001-R-003 §G); two variants of one idea, scored once.
- **E. In-house client directly on hyper** — `hyper` 1 with the `hyper-util` client and
  `hyper-rustls`; own SSE parser, retry loop, proxy tunnelling and pool settings; no `reqwest`.

Crypto provider candidates:

- **ring** — rustls's `ring` provider.
- **aws-lc-rs** — rustls's default provider, which reqwest's default TLS feature selects
  (C001-R-003 §G).
- **rustls-rustcrypto** — pure-Rust provider on the RustCrypto crates.
- **rustls-graviola** — provider on the `graviola` cryptography crate.

## Scores

| Candidate | Fit to the Messages API contract | Supply-chain compliance | Low dependency weight and unsafe exposure | Reversibility and control | Low delivery effort and build portability | Weighted |
|---|---|---|---|---|---|---|
| A. In-house thin client on reqwest + rustls | 5 | 5 | 4 | 5 | 4 | 4.70 |
| B. genai | 2 | 4 | 2 | 2 | 3 | 2.65 |
| C. claudius | 3 | 3 | 3 | 2 | 4 | 3.00 |
| D. Reuse an agent-loop crate | 1 | 3 | 1 | 1 | 2 | 1.65 |
| E. In-house client directly on hyper | 5 | 5 | 5 | 5 | 2 | 4.55 |

Weighted = Σ score × weight, with the weights as fractions 0.30, 0.25, 0.15, 0.15 and 0.15:

- A = 1.50 + 1.25 + 0.60 + 0.75 + 0.60 = 4.70
- B = 0.60 + 1.00 + 0.30 + 0.30 + 0.45 = 2.65
- C = 0.90 + 0.75 + 0.45 + 0.30 + 0.60 = 3.00
- D = 0.30 + 0.75 + 0.15 + 0.15 + 0.30 = 1.65
- E = 1.50 + 1.25 + 0.75 + 0.75 + 0.30 = 4.55

Justifications:

- **A.**
  - Fit 5: every C001-IF-014 behaviour is own code written against the spec. The SSE parser yields
    raw events with an unknown-event fallback. The header timeout wraps `send()`, which completes
    at the response headers. `retry-after` parsing and its 60 s cap are own code. Proxy selection
    reads the session's merged environment with the §2 rules, and reqwest's own environment reading
    is switched off (`ClientBuilder::no_proxy`, **(unverified)** for 0.13); reqwest's own reading
    would also honour `ALL_PROXY`, which §2 does not name. Dropping the response future closes the
    connection (C001-NFR-002).
  - Compliance 5: `reqwest` 0.13.5 of 2026-09-08, MIT OR Apache-2.0 (C001-R-003 §G); rustls only
    by feature choice; its RustSec state was not checked (C001-R-003 §G), see Facts to verify.
  - Weight 4: reqwest is a thin layer over hyper, hyper-util, rustls and `url`. C001-OA-005's
    recommendation needs these crates anyway. With default features off, the platform proxy
    readers and the compression, charset and HTTP/2 crates stay out **(unverified)**. `unsafe` code
    only inside dependencies (tokio, hyper, the provider).
  - Reversibility 5: reqwest types stay inside `oxigent-model` behind the seam (C001-CON-12).
    Replacing reqwest touches one module.
  - Effort 4: SSE parser, retry loop and proxy rules are a few hundred lines with property tests
    (C001-NFR-009). Pool, CONNECT tunnelling, proxy credentials and TLS wiring come from reqwest.
    The Windows build cost is that of the provider (sub-decision).
- **B.**
  - Fit 2: a normalised multi-provider chat model. C001-REQ-0123 needs each raw Messages API event
    in order. C001-IF-014 also needs signature deltas, `pause_turn`, `cache_control` placement, the
    server-side web search tool and the `server_tool_use` usage field. Whether genai exposes these
    was not read. A normalising layer is the opposite of a raw stream, so the seam would wrap or
    bypass it.
  - Compliance 4: MIT OR Apache-2.0, updated 2026-11-28 (C001-R-002 §D). The TLS backend is left to
    the consumer: reqwest with default features off (C001-R-003 §G), so rustls must be enabled
    through feature unification, which `cargo tree` can confirm.
  - Weight 2: multi-provider code, plus reqwest with `gzip`, `charset` and `http2`
    (C001-R-003 §G), which pull compression, charset and HTTP/2 crates the SDK does not need.
  - Reversibility 2: frequent 0.x minor releases; retry and event mapping owned outside the
    workspace.
  - Effort 3: a fast first request; the gaps above are then written around the abstraction.
- **C.**
  - Fit 3: Anthropic-specific types fit better than B. Raw-event access with an unknown-variant
    fallback, the retry semantics (60 s `retry-after` cap, header timeout, SSE `error` event before
    the first message) and the proxy rules were not read and likely need own code around it.
  - Compliance 3: Apache-2.0 (C001-R-002 §D), not copyleft. Last release on 2026-06-10
    (C001-R-002 §D), five and a half months before this analysis. TLS left to the consumer
    (C001-R-003 §G). Maintainer count not read.
  - Weight 3: reqwest plus tokio with the `full` feature (C001-R-003 §G), forced on every
    application, and an unused agent layer.
  - Reversibility 2: version 0.33.0 of a 0.x line (C001-R-002 §D) suggests frequent breaking
    releases; behaviour coupled to one external project (C001-R-002 Implications).
  - Effort 4: less code at the start; adapters for the gaps.
- **D.**
  - Fit 1: C001-DEC-003 puts the turn loop, the permission order (C001-REQ-0715) and the tool
    scheduling in the workspace. Only the framework's provider client would be used, and it
    normalises like B.
  - Compliance 3: `yoagent` MIT (C001-R-003 §G); `rig-core` licence not read (C001-R-002 §D).
    `rig-core` is active (updated 2026-11-25); `yoagent` is small (about 16 k downloads).
  - Weight 1: framework code for many providers and features the SDK does not use.
  - Reversibility 1: the framework's release cadence and abstractions shape the model layer.
  - Effort 2: integration against an agent abstraction that the SDK then bypasses.
- **E.**
  - Fit 5: as A; all behaviour is own code.
  - Compliance 5: hyper, hyper-util and hyper-rustls come from the maintainers of the reqwest stack
    and are MIT or MIT OR Apache-2.0 licensed **(unverified)**.
  - Weight 5: the smallest graph, without the reqwest layer.
  - Reversibility 5: as A.
  - Effort 2: own proxy handling for model requests (CONNECT tunnel, absolute-form `http`, proxy
    credentials from the proxy URL), pool configuration and error mapping, each with its own tests.
    This is more new code on the request path that every session uses.

### Crypto provider scores

| Candidate | Build portability | Provider supply-chain compliance | Little non-Rust code | Maturity and TLS coverage | Weighted |
|---|---|---|---|---|---|
| ring | 4 | 4 | 4 | 4 | 4.00 |
| aws-lc-rs | 2 | 3 | 2 | 5 | 2.90 |
| rustls-rustcrypto | 5 | 2 | 4 | 1 | 3.10 |
| rustls-graviola | 3 | 2 | 3 | 2 | 2.50 |

Weighted, with the weights as fractions 0.30, 0.30, 0.20 and 0.20:

- ring = 1.20 + 1.20 + 0.80 + 0.80 = 4.00
- aws-lc-rs = 0.60 + 0.90 + 0.40 + 1.00 = 2.90
- rustls-rustcrypto = 1.50 + 0.60 + 0.80 + 0.20 = 3.10
- rustls-graviola = 0.90 + 0.60 + 0.60 + 0.40 = 2.50

Justifications:

- **ring.** Portability 4: C and assembly built by the `cc` crate with the platform C compiler,
  which the MSVC Rust setup already installs; no CMake or NASM **(unverified)**. Compliance 4:
  licence `Apache-2.0 AND ISC` **(unverified)**. Maintenance moved to the rustls maintainers in
  2025 after an unmaintained notice. RUSTSEC-2025-0009 (AES functions that can panic) is fixed from
  0.17.12. Both facts are recalled, not read **(unverified)**; `cargo deny check advisories`
  decides. Non-Rust 4: one crate plus `cc`; its C and assembly are the non-Rust part. Maturity 4:
  in wide production use with TLS 1.2 and 1.3. rustls offers its post-quantum hybrid key exchange
  with aws-lc-rs, not with ring **(unverified)**.
- **aws-lc-rs.** Portability 2: `aws-lc-sys` compiles a large C library. C001-R-003 §G and RK-11
  name its build requirements, notably on Windows: historically CMake and NASM; newer releases may
  ship prebuilt objects **(unverified)**. Compliance 3: maintained by AWS. The `aws-lc-sys` licence
  includes OpenSSL-derived code (`ISC AND (Apache-2.0 OR ISC) AND OpenSSL` **(unverified)**), which
  needs a cargo-deny licence exception. C001-NFR-004's metric does not count it, but it sits
  against the constitution's reason for rustls ("pure Rust, consistent across platforms").
  Non-Rust 2: a large C code base and build script. Maturity 5: rustls's default provider, the
  broadest algorithm set, a FIPS option and post-quantum hybrid key exchange **(unverified)**.
- **rustls-rustcrypto.** Portability 5: pure Rust. Compliance 2: pre-1.0; maintenance and audit
  state not read. Non-Rust 4: pure Rust, but many small crates. Maturity 1: its documentation
  describes it as experimental **(unverified)**, which is not acceptable for the code that protects
  credentials in transit.
- **rustls-graviola.** Portability 3: x86_64 and aarch64 only **(unverified)**, which narrows the
  targets of downstream applications. Compliance 2: a young project. Non-Rust 3: no C, but
  assembly through `unsafe` intrinsics. Maturity 2: young.

## Sensitivity

- **Client, A vs E (gap 0.15).** The difference is −1 × w(weight) + 2 × w(effort). E overtakes A
  when the weight of "Low dependency weight and unsafe exposure" exceeds twice the weight of "Low
  delivery effort and build portability". Example: dependency weight 25 %, effort 10 % and
  reversibility 10 % (fit and compliance unchanged); then A = 4.65 and E = 4.70. E also ties A (4.70) when its effort
  score rises from 2 to 3. That happens if `hyper-util` ships CONNECT tunnelling **(unverified)**,
  or if the CONNECT code written for WebFetch (C001-OA-005, candidate A) is reused for model
  requests. Both are plausible, so the tie-breaker under Recommendation matters.
- **Client, A vs C (gap 1.70).** C stays behind even with fit 5 and reversibility 4 (3.90). Not
  plausible to flip.
- **Provider, ring vs rustls-rustcrypto (gap 0.90) and ring vs aws-lc-rs (gap 1.10).** ring scores
  4 on every criterion, so it totals 4.00 under any weights. aws-lc-rs passes it only when
  "Maturity and TLS coverage" weighs more than 50 % and the rest sits on supply-chain compliance.
  With a Windows build that needs no extra tools (portability 4), aws-lc-rs reaches 3.50. Not
  plausible to flip by weights.
- **Score risk for ring.** An open unmaintained or vulnerability advisory on ring would bar it
  under C001-NFR-005; aws-lc-rs is then the fallback. The switch is cheap: the provider is one
  argument of `ClientConfig::builder_with_provider`, and no workspace type exposes it.
- No weights were changed after scoring.

### Facts to verify

Each check can move a score above. Run them in the first plan task for C001-COMP-002, at the
pinned MSRV:

1. reqwest 0.13: the feature that enables rustls without a bundled provider, and the availability
   of `use_preconfigured_tls`, `Proxy::custom`, `ClientBuilder::no_proxy` and
   `ClientBuilder::dns_resolver`. A missing hook lowers A's fit score.
2. `cargo deny check` on the A + ring graph: licences (expected extra entries: ISC, Unicode-3.0
   for the ICU crates under `idna`, and the licence of the chosen root store); bans `openssl`,
   `openssl-sys` and `native-tls` (C001-NFR-004); advisories, including ring's current state
   (C001-NFR-005).
3. `cargo tree -i aws-lc-sys` returns nothing with ring selected, so no second provider enters the
   graph.
4. ring builds on the Windows MSVC runner of the CI matrix without extra tools (C001-NFR-015).
5. The `rust-version` of reqwest, rustls and ring is at or below the workspace MSRV
   (C001-NFR-010).
6. For candidate E only: whether `hyper-util` provides proxy tunnelling (moves E's effort score).

## Presented

1. **A. In-house thin client on reqwest + rustls**: 4.70, with ring (4.00) (recommended)
2. **E. In-house client directly on hyper**: 4.55, with ring
3. **C. claudius**: 3.00, with ring

Crypto provider: **ring** 4.00 (recommended), **rustls-rustcrypto** 3.10, **aws-lc-rs** 2.90.

## Recommendation

**A. In-house thin client on reqwest + rustls, with the ring provider.** Everything C001-IF-014
specifies is own code. reqwest supplies the transport parts that are in wide use (pool, CONNECT
tunnelling, TLS wiring), which keeps the delivery risk low on the request path of every session.
ring builds on the three CI platforms with the toolchain's C compiler and carries less non-Rust code
than aws-lc-rs, which closes RK-11.

E is 0.15 behind and ties A if its effort score rises to 3 (Sensitivity). **Tie-breaker: risk.**
The model request path carries every session; reqwest's proxy and pool code is in wide use, while
E's would be new. Reversibility is equal: both sit behind the seam (C001-CON-12), so a later move
from A to E stays a change inside `oxigent-model`.

## Rejected

- **B. genai**: 2.65. Its normalised multi-provider abstraction cannot be shown to deliver the raw
  event stream of C001-REQ-0123, and it enables reqwest features the SDK does not need.
- **D. Reuse an agent-loop crate (`rig-core`, `yoagent`)**: 1.65. Its loop conflicts with
  C001-DEC-003's own turn engine, and the framework weight buys only a normalising client.
- **rustls-graviola** (provider): 2.50. A young project with a limited target set.
