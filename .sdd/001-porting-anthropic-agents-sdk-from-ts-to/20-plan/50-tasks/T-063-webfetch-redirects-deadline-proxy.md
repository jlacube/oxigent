---
id: "C001-T-063"
title: "WebFetch networking: redirects, deadline and the proxy opt-in"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-062]
implements: [C001-REQ-0614, C001-REQ-0615, C001-REQ-0616, C001-REQ-0629, C001-REQ-0634]
satisfies_ac: []
verified_by: [C001-TS-0628, C001-TS-0629, C001-TS-0630, C001-TS-0631, C001-TS-0655, C001-TS-0656, C001-TS-0666, C001-TS-0667, C001-TS-0682, C001-TS-0683]
components: [C001-COMP-013, C001-COMP-002, C001-COMP-014]
risk_refs: [C001-RISK-024]
estimate: M
report: { commit: 7e411df, completed_at: 2026-12-01, notes: "WebFetch redirects, 300 s deadline and proxy opt-in at the fetch layer; CI green on cb66691" }
---

# C001-T-063 — WebFetch networking: redirects, deadline and the proxy opt-in

## Intent

Follow same-host redirects with the full checks per hop (capped at 10), report a redirect to
another host instead of following it, abort a download after 300 s, and use the proxy variables for
page requests only with the application's `web_fetch_via_proxy` opt-in, applying the shared proxy
rule function and literal-host checks only (the documented weaker check).

- **Interfaces:** C001-IF-012 §10; C001-IF-001 §7 (opt-in); C001-IF-014 §2 (rule function); `errors.md` §1 ERR-CFG-021.
- **ADRs:** C001-ADR-009 points 3 to 5, except the last sentence of point 4, which the architect's superseding note of C001-T-100 replaces (see next line).
- **Unsupported proxy value (C001-REQ-0634, C001-REQ-0629 as revised; Q-proxyscheme-02, 20-plan Round 6):** the opt-in path calls the shared proxy rule function of C001-T-011, which returns ERR-CFG-021 naming the variable (never its value) for a value that is not an absolute `http` or `https` URL, the scheme-less value of O-3 included (Q-proxyscheme-03, 10-spec Round 11). WebFetch fails the call with that error and attempts no connection; it never returns `network_failure` for it. C001-TS-0664 and C001-TS-0665 run as written in C001-TC-108 (C001-T-064); this task checks at the fetch layer that accepted, unset and empty values and `NO_PROXY` hosts select the proxy or the direct path and give neither ERR-CFG-021 nor `network_failure` (C001-TC-063; `60-test-plan.md` §8, critic CR-12). With the opt-in, the same value already fails the query start before any WebFetch call (C001-TS-0683, C001-REQ-0239).
- **Recording proxy:** reused from C001-T-011.
- **DoD:** C001-DOD-006, C001-DOD-020 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/web_fetch/redirect.rs` › hop loop | Re-check per hop, cap 10 |
| add | `crates/oxigent-tools/src/web_fetch/proxy.rs` › proxy path | `CONNECT` for https, absolute-form for http, `Proxy-Authorization` as a secret |
| modify | `crates/oxigent/src/options.rs` › `web_fetch_via_proxy` setter | Public opt-in |
| add | `crates/oxigent-tools/tests/web_fetch_redirect_proxy.rs` › tests with a recording proxy | Every scenario in `verified_by`; fetch-layer proxy-selection checks; `@slow` deadline case in the scheduled job |

## Preconditions

- C001-T-062 done (and through it C001-T-011 and C001-T-100: C001-REQ-0629, C001-REQ-0634 and C001-IF-014 §2 record the proxy-value rule).

## Step outline (no production code)

1. Follow same-host redirects, repeating parse, checks, resolution and pinning per hop (C001-REQ-0614); report cross-host redirects (C001-REQ-0615).
2. Apply the 300 s deadline from request to last body byte (C001-REQ-0616).
3. With the opt-in and a set variable not excluded by `NO_PROXY`, connect to the proxy through the seam (no refused-kind check on the proxy address), tunnel or forward, and apply literal checks only (C001-REQ-0629); otherwise take the direct path.
4. A proxy value that is not an absolute `http` or `https` URL: fail the call with the ERR-CFG-021 the shared rule function returns, naming the variable and never the value; no connection is attempted (C001-REQ-0634). Test it with `socks5://` and with the scheme-less `proxy.local:3128` (C001-TS-0682), and add C001-TS-0683 for the failed query start with the opt-in.

## Verification

- `cargo test -p oxigent-tools --test web_fetch_redirect_proxy --features oxigent-model/test-connector`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] Proxy credentials never appear in diagnostics
- [ ] An unsupported proxy value on the opt-in path, scheme-less values included, gives ERR-CFG-021 as at session start, with no connection attempt and never `network_failure`
- [ ] With the opt-in, the fetch layer sends the page request through the proxy of the URL's scheme for each accepted value form, connects directly with the full check for `NO_PROXY` hosts and unset or empty variables, and returns neither ERR-CFG-021 nor `network_failure` for them
- [ ] Progress reported
