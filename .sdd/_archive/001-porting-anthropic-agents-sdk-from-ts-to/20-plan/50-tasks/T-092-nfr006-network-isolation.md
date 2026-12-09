---
id: "C001-T-092"
title: "NFR-006 network isolation test and the release-build feature check"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-050, C001-T-063, C001-T-064, C001-T-079]
implements: [C001-NFR-006, C001-REQ-0602, C001-REQ-0628, C001-REQ-0629]
satisfies_ac: []
verified_by: [C001-TS-0603, C001-TS-0661, C001-TC-094]
components: [C001-COMP-002, C001-COMP-013, C001-COMP-015]
risk_refs: []
estimate: M
report: { commit: d799650, completed_at: 2026-12-06, notes: "PR run 47687779732 green: nfr006 SDK and CLI sessions (web tools denied; approved WebFetch without and with the proxy opt-in; key helper) pass on Linux, macOS and Windows with 0 unexpected connections and proxy requests only for docs.example.test in the opt-in session; deny job release-features step on and passing, with a self-check that it sees test-connector when switched on. RecordingProxy target_hosts/session_report red then green. Note: the connector records the model client's name lookups, so IP-literal base URLs are not recorded. Reports in network-report-<os> artifacts." }
---

# C001-T-092 — NFR-006 network isolation test

## Intent

Run the method of C001-NFR-006 in the unpublished test crate: test resolver and recording connector
through the `test-connector` seam, the mock Messages API listed in `NO_PROXY`, `HTTP_PROXY` and
`HTTPS_PROXY` pointing to a refusing, recording proxy; scripted sessions through the SDK and the
CLI with web tools denied, one approved WebFetch without and with the proxy opt-in, and a key-helper
credential. Switch on the CI check that the release binary resolves without `test-connector`.

- **NFR:** C001-NFR-006 (0 connections and 0 requests to other hosts).
- **ADRs:** C001-ADR-009 point 6.
- **CLI variant (Q-connectorrecords-02, 20-plan questions-log Round 15; critic CR-66):** the CLI binary runs in its own process, so the test cannot read its test-connector records. "No connection" is observed through local recording servers: the test-connector table routes each documentation address the session must not reach to a local recording server that counts accepted connections, 0 expected. C001-ADR-009 point 6 is unchanged.
- **Scenario sweep 2026-12-06:**
  - SW-B-08: C001-TS-0664 needs a forwarding proxy, while this method uses a refusing recording
    proxy, so this task no longer lists it; it runs in C001-T-064 (C001-TC-108).
  - SW-B-09: connections to the proxy's own address are expected. A request sent through the proxy
    counts under its target host, as the proxy records it, not under the proxy address.
- **DoD:** C001-DOD-020.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr006_network.rs` › scripted sessions | SDK and CLI variants |
| modify | `crates/oxigent-it/src/recording_proxy.rs` › refusing recording proxy (built by C001-T-011) | Adds the per-session report of target hosts for the `network-report` artifact |
| modify | `.github/workflows/ci.yml` › job `deny`, step `release-features` (placeholder from C001-T-002) | Switched on: `cargo tree -e features` on the release binary shows no `test-connector`, failing the `deny` job otherwise |

## Preconditions

- C001-T-050, C001-T-063, C001-T-064 and C001-T-079 done.

## Step outline (no production code)

1. Install the recording connector (SDK) or set `OXIGENT_TEST_CONNECTOR` (CLI) with documentation addresses routed to local servers.
2. Run the four scripted sessions; collect connection attempts (SDK: connector records; CLI: accepted-connection counts of the local recording servers) and proxy records.
3. Assert only the mock API and the approved WebFetch target appear. Connections to the proxy address are expected and not counted as other hosts; each request recorded by the proxy counts under its target host (SW-B-09).
4. Switch on the `release-features` step of the required `deny` job.

## Verification

- `cargo test -p oxigent-it --test nfr006_network`

## Done when

- [ ] 0 unexpected connections and requests in every session (C001-DOD-020)
- [ ] The `release-features` step of the `deny` job is on and fails on a release build with `test-connector`
- [ ] Progress reported
