---
id: "C001-T-062"
title: "WebFetch networking: URL parsing, host checks and pinned direct connections"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-003, C001-T-011]
implements: [C001-REQ-0612, C001-REQ-0613, C001-REQ-0628]
satisfies_ac: []
verified_by: [C001-TS-0623, C001-TS-0624, C001-TS-0625, C001-TS-0626, C001-TS-0627, C001-TS-0652, C001-TS-0653, C001-TS-0654, C001-TS-0662, C001-TS-0663, C001-TS-0668, C001-TS-0669, C001-TS-0670, C001-TS-0671]
components: [C001-COMP-013, C001-COMP-002]
risk_refs: [C001-RISK-024]
estimate: L
report: { commit: f656217, completed_at: 2026-12-01, notes: "WebFetch URL and host checks, resolved-address check and pinned requests; CI green on cb66691" }
---

# C001-T-062 — WebFetch networking: URL parsing, host checks and pinned direct connections

## Intent

Build WebFetch's own HTTP/1.1 request path on hyper (C001-ADR-009 candidate A): parse with `url`,
refuse non-HTTP(S) URLs, refuse loopback, unspecified, link-local, dotless and `localhost` hosts and
the two cloud metadata addresses in every spelling, resolve once through the connection seam, refuse
the call if any resolved address is of a refused kind, connect directly to the checked addresses
only, run TLS with the shared rustls configuration, and send one origin-form `GET`.

- **Interfaces:** C001-IF-012 §10.
- **ADRs:** C001-ADR-009 points 1, 2, 3, 5.
- **Revised scenario (C001-T-100; `60-test-plan.md` §8, critic CR-12):** C001-TS-0661 runs as written in C001-TC-108 (C001-T-064), because its secondary-request, query-stream and tool-result steps need the WebFetch tool; this task checks the direct path at the fetch layer (C001-TC-062): with valid proxy variables set and no opt-in, no ERR-CFG-021 (C001-REQ-0628, C001-IF-014 §2).
- **DoD:** C001-DOD-006, C001-DOD-020 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/web_fetch/host.rs` › literal host checks | `std::net` classification; `to_ipv4_mapped()` for mapped forms |
| add | `crates/oxigent-tools/src/web_fetch/direct.rs` › resolve, check, pin, connect, TLS, request | Through the connection seam of C001-T-011 |
| add | `crates/oxigent-tools/tests/web_fetch_net.rs` › tests with the recording connector | Every scenario in `verified_by`; fetch-layer check of the direct path with valid proxy variables and no opt-in; documentation addresses (RFC 5737) routed to local servers |

## Preconditions

- C001-T-003 (`url`, `idna`, hyper facts verified) and C001-T-011 done.

## Step outline (no production code)

1. Parse with `url`; refuse schemes other than `http` and `https` (C001-REQ-0613).
2. Apply the literal-host rules of C001-IF-012 §10 to domain, IPv4 and IPv6 hosts (C001-REQ-0612).
3. Resolve once through the seam; refuse if any address is refused; connect to checked addresses in resolver order (C001-REQ-0612, C001-REQ-0628).
4. TLS through `tokio-rustls` with server name from the URL host and ALPN `http/1.1`; hyper `http1` handshake; one `GET` with the headers of §10 and no `Accept-Encoding`; no pool.
5. Bound connection set-up by its own timeout; drop closes the socket.
6. Tests record every lookup and connection attempt, including rebinding (C001-TS-0654).

## Verification

- `cargo test -p oxigent-tools --test web_fetch_net --features oxigent-model/test-connector`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] No connection reaches an address that was not checked
- [ ] With valid proxy variables set and no opt-in, the fetch layer connects directly to the checked address, the recording proxy records 0 requests and no ERR-CFG-021 is returned
- [ ] Progress reported
