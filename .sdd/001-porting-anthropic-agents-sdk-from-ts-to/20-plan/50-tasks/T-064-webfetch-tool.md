---
id: "C001-T-064"
title: "WebFetch tool: conversion, secondary request, cache and errors"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-005, C001-T-015, C001-T-044, C001-T-063, C001-T-100]
implements: [C001-REQ-0606, C001-REQ-0607, C001-REQ-0608, C001-REQ-0609, C001-REQ-0610, C001-REQ-0611, C001-REQ-0617, C001-REQ-0618, C001-REQ-0619]
satisfies_ac: []
verified_by: [C001-TS-0616, C001-TS-0617, C001-TS-0618, C001-TS-0619, C001-TS-0620, C001-TS-0621, C001-TS-0622, C001-TS-0632, C001-TS-0633, C001-TS-0634, C001-TS-0635, C001-TS-0638, C001-TS-0639, C001-TS-0640, C001-TS-0657, C001-TS-0658, C001-TS-0659, C001-TS-0660, C001-TS-02094, C001-TS-0661, C001-TS-0664, C001-TS-0665]
components: [C001-COMP-013]
risk_refs: [C001-RISK-013, C001-RISK-024]
estimate: L
report: { commit: 2a0797d, completed_at: 2026-12-01, notes: "WebFetch tool with conversion, cache and secondary request; query-level scenarios in ce4f89c; CI green on 452fda1" }
---

# C001-T-064 — WebFetch tool: conversion, secondary request, cache and errors

## Intent

Build the WebFetch tool on the fetch layer of C001-T-062 and C001-T-063: prefer Markdown in
`Accept`, identify the app in the `User-Agent`, refuse content that is not text, convert HTML with the
runtime's own converter of C001-T-005 in `spawn_blocking`, cache the converted page for 15 minutes on
the tokio clock, cut it to 100 000 characters, answer the prompt through a secondary request with
the `haiku` alias, and report failed fetches and failed secondary requests as error results. The
bounded body reader, the character decoding and the content-coding check of the spec revision are
split into C001-T-123, which depends on this task (critic CR-14); until it lands, this task reads the
body as UTF-8 with replacement through one reader function that C001-T-123 replaces.

- **Interfaces:** C001-IF-012 §10; C001-IF-013 (WebFetch input); C001-IF-014 §3; `errors.md` §2.
- **ADRs:** C001-ADR-012 (own converter on the `html5ever` tokenizer; supersedes C001-ADR-005).
- **Converter (C001-REQ-0608 as revised; C001-T-005 outcome, `docs/dependencies.md` "C001-ADR-005 robustness gate"):** htmd failed the gate; the converter is the runtime's own `html_to_markdown` on the `html5ever` tokenizer, without a document tree or recursion, already in `crates/oxigent-tools/src/web_fetch/markdown.rs` with its fixtures and gate tests (C001-TC-006). This task integrates it and keeps the gate green; it does not replace it. C001-TS-0618 and C001-TS-0619 run here as the extension of C001-TC-006, because they observe the secondary request (`60-test-plan.md` §8).
- **Redirect of the secondary request (C001-REQ-0241; Q-apiredirect-01, 10-spec Round 14):** the secondary request goes through the model client, which follows no redirect (C001-T-011, C001-T-013); a 3xx answer is ERR-API-009, not retried, and the call reports the failed secondary request (C001-TS-02094).
- **Proxy paths as written (`60-test-plan.md` §8, critic CR-12):** C001-TS-0661, C001-TS-0664 and C001-TS-0665 (from C001-T-062 and C001-T-063) assert the secondary request, the query stream and the tool result, so they run here in C001-TC-108; their fetch-layer checks stay in C001-TC-062 and C001-TC-063.
- **Header-check order (`10-spec/90-critic-report.md` CR-42; plan critic CR-17):** this task checks the HTTP status, then the media type (C001-REQ-0618); C001-T-123 adds the content coding next to the media type in the order of C001-IF-012 §10. The spec revision of 2026-12-02 settled the open point as built: a response refused for both gets the media-type text (Q-ratifycode-01); its scenario C001-TS-0687 runs in C001-T-131, with C001-TS-0688 for the `network_failure` kind of a failed secondary request.
- **Files as built (hand-off §5):** the rows that observe the query (C001-TS-0634 result subtype, C001-TS-0640, C001-TS-02094) run in `crates/oxigent-it/tests/web_fetch_query.rs`, because `oxigent-tools` tests cannot reach the facade; the TLS page server uses `rcgen` 0.14.10 (ring backend), a dev-dependency of `oxigent-it` added by this task and recorded in `docs/dependencies.md`. The architect's 2026-12-02 note under C001-ADR-009 (test root certificate) records that choice (plan critic CR-27).
- **Oracle:** C001-TS-0637 runs in C001-T-096.
- **DoD:** C001-DOD-006.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/web_fetch/mod.rs` › WebFetch tool | Definition, description, flow |
| add | `crates/oxigent-tools/src/web_fetch/headers.rs` › response header checks | HTTP status, then media type (C001-REQ-0618); C001-T-123 adds the content coding and `Content-Length` |
| add | `crates/oxigent-tools/src/web_fetch/body.rs` › body reader | One reader function, UTF-8 with replacement; replaced by the bounded reader and decoder of C001-T-123 |
| modify | `crates/oxigent-tools/src/web_fetch/markdown.rs` › `page_text` | Called with the decoded text; no change to the converter rules of C001-T-005 |
| add | `crates/oxigent-tools/src/web_fetch/cache.rs` › 15-minute cache | Process memory, tokio clock (`@test-clock` cases) |
| add | `crates/oxigent-tools/src/web_fetch/secondary.rs` › secondary request | Through the model client with retry; usage reported |
| add | `crates/oxigent-tools/tests/web_fetch_tool.rs` › tests | Every scenario of C001-TC-065 in `verified_by`; the extension of C001-TC-006 (C001-TS-0618, C001-TS-0619) |
| add | `crates/oxigent-it/tests/web_fetch_query.rs` › tests through `query()` | The query-level rows of C001-TC-065: C001-TS-0634 (result subtype), C001-TS-0640, C001-TS-02094 |
| modify | `crates/oxigent-it/Cargo.toml` › `[dev-dependencies]` | `rcgen` 0.14.10 with the ring backend, for the TLS page server; recorded in `docs/dependencies.md` and in the 2026-12-02 note under C001-ADR-009 |
| add | `crates/oxigent-it/tests/web_fetch_proxy_paths.rs` › tests through `query()` | C001-TC-108: C001-TS-0661, C001-TS-0664, C001-TS-0665 with the recording connector, the recording and forwarding proxies and `mock-api` |

## Preconditions

- C001-T-005, C001-T-015, C001-T-044 and C001-T-063 done.
- C001-T-100 done: C001-IF-012 §10, C001-REQ-0608, C001-REQ-0618 and `errors.md` §2 record the converter and the refusal rules.

## Step outline (no production code)

1. Send the headers of C001-REQ-0610 and C001-REQ-0611 on the direct and the proxy path.
2. Check the HTTP status, then the media type (C001-REQ-0618), before reading the body.
3. Read the body through the one reader function; convert HTML through `page_text` (C001-REQ-0608), cache (C001-REQ-0619), cut to 100 000 scalar values (C001-REQ-0609).
4. Ask the secondary request with the `haiku` alias (C001-REQ-0606, C001-REQ-0607).
5. Map fetch and secondary failures to the error results of C001-REQ-0617.
6. Tests in `web_fetch_tool.rs`: the scenarios of C001-TC-065 in `verified_by`, C001-TS-0618 and C001-TS-0619 (extension of C001-TC-006), and C001-TS-02094 (`mock-api` answers the secondary request with HTTP 302 to a second recording server: not followed, error result reported).
7. Tests in `web_fetch_proxy_paths.rs` (C001-TC-108): C001-TS-0661 (direct path with valid proxy variables and no opt-in), C001-TS-0664 and C001-TS-0665 (accepted, unset and empty proxy values and `NO_PROXY` hosts with the opt-in), as written through `query()`.

## Verification

- `cargo test -p oxigent-tools --test web_fetch_tool --features oxigent-model/test-connector`
- `cargo test -p oxigent-it --test web_fetch_query`
- `cargo test -p oxigent-it --test web_fetch_proxy_paths`
- `cargo test --release -p oxigent-tools --test markdown_gate`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] The converter gate result of C001-T-005 still holds in the integrated tool: the step "Converter gate in a release build" of the `test` job (C001-T-005 Targets, C001-ADR-012 rule 7) is green on the three platforms
- [ ] The body is read through one reader function, so C001-T-123 can replace it without touching the flow
- [ ] Progress reported
