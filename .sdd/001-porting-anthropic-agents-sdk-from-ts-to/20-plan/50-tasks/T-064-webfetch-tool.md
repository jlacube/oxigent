---
id: "C001-T-064"
title: "WebFetch tool: conversion, secondary request, cache and errors"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: todo
depends_on: [C001-T-005, C001-T-015, C001-T-044, C001-T-063, C001-T-100]
implements: [C001-REQ-0606, C001-REQ-0607, C001-REQ-0608, C001-REQ-0609, C001-REQ-0610, C001-REQ-0611, C001-REQ-0617, C001-REQ-0618, C001-REQ-0619, C001-REQ-0630, C001-REQ-0631, C001-REQ-0632, C001-REQ-0633, C001-REQ-0635]
satisfies_ac: []
verified_by: [C001-TS-0616, C001-TS-0617, C001-TS-0618, C001-TS-0619, C001-TS-0620, C001-TS-0621, C001-TS-0622, C001-TS-0632, C001-TS-0633, C001-TS-0634, C001-TS-0635, C001-TS-0636, C001-TS-0638, C001-TS-0639, C001-TS-0640, C001-TS-0657, C001-TS-0658, C001-TS-0659, C001-TS-0660, C001-TS-0672, C001-TS-0673, C001-TS-0674, C001-TS-0675, C001-TS-0676, C001-TS-0677, C001-TS-0678, C001-TS-0679, C001-TS-0680, C001-TS-0681, C001-TS-0684, C001-TS-0685, C001-TS-0686, C001-TS-02094]
components: [C001-COMP-013]
risk_refs: [C001-RISK-013, C001-RISK-024]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-064 — WebFetch tool: conversion, secondary request, cache and errors

## Intent

Complete the WebFetch tool: prefer Markdown in `Accept`, identify the app in the `User-Agent`,
refuse content that is not text, read at most 10 MiB of a page body, decode accepted text by
byte-order mark, declared charset or UTF-8, convert HTML with the runtime's own converter of
C001-T-005 in `spawn_blocking`, cache the converted page for 15 minutes on the tokio clock, cut it
to 100 000 characters, answer the prompt through a secondary request with the `haiku` alias, and
report failed fetches and failed secondary requests as error results.

- **Interfaces:** C001-IF-012 §10 "Body cap" and "Character encoding" (recorded by C001-T-100); C001-IF-013 (WebFetch input); C001-IF-014 §3; `errors.md` §2 (`too_large`).
- **ADRs:** C001-ADR-012 (own converter on the `html5ever` tokenizer; supersedes C001-ADR-005); C001-ADR-009 (encoding_rs).
- **Converter (C001-REQ-0608 as revised; C001-T-005 outcome, `docs/dependencies.md` "C001-ADR-005 robustness gate"):** htmd failed the gate; the converter is the runtime's own `html_to_markdown` on the `html5ever` tokenizer, without a document tree or recursion, already in `crates/oxigent-tools/src/web_fetch/markdown.rs` with its fixtures and gate tests (C001-TC-006). This task integrates it and keeps the gate green; it does not replace it.
- **Body cap (C001-REQ-0630, C001-REQ-0631; Q-webfetchbody-01, 20-plan Round 4):** a body larger than 10 485 760 bytes gives an error result of kind `too_large` naming the cap and no secondary request, on the direct and the proxy path; a body of exactly 10 485 760 bytes is processed. Reading stops at the cap, and before the body when `Content-Length` announces more; the connection is closed.
- **Decoding (C001-REQ-0632, C001-REQ-0633, C001-REQ-0618 as revised; Q-webfetchcharset-01, 20-plan Round 4; O-2 decided by P-01 in Q-webfetchcharset-02, 10-spec Round 11, "UTF-8, BOM wins, no meta"):** a UTF-8, UTF-16LE or UTF-16BE byte-order mark wins; otherwise the `charset` label of `Content-Type` per the WHATWG label table (`encoding_rs::Encoding::for_label`, so `iso-8859-1` decodes as `windows-1252`); otherwise UTF-8, also for an unknown label. An HTML `<meta charset>` is not read. Invalid sequences become U+FFFD and the call does not fail. Decoding runs after the cap and before the conversion.
- **Content coding (C001-REQ-0635, critic CR-30; C001-IF-012 §10 "Content coding"):** page requests send no `Accept-Encoding` header on the direct and the proxy path (C001-TS-0686), and a response whose `Content-Encoding`, compared without regard to letter case and surrounding white space, is non-empty and other than `identity` gives an error result of kind `unsupported_media_type` (ERR-TOOL-022) naming the coding, before the body is read and without a secondary request (C001-TS-0684, C001-TS-0685). The coding is checked with the media type, after the HTTP status and before `Content-Length`, so the cap counts the bytes received (C001-TS-0675). Parity: the reference decodes gzip, deflate and brotli (C001-REQ-0635), recorded for C001-T-099.
- **Redirect of the secondary request (C001-REQ-0241; Q-apiredirect-01, 10-spec Round 14):** the secondary request goes through the model client, which follows no redirect (C001-T-011, C001-T-013); a 3xx answer is ERR-API-009, not retried, and the call reports the failed secondary request (C001-TS-02094).
- **Oracle:** C001-TS-0637 runs in C001-T-096.
- **DoD:** C001-DOD-006.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/web_fetch/mod.rs` › WebFetch tool | Definition, description, flow |
| add | `crates/oxigent-tools/src/web_fetch/headers.rs` › response header checks | Order status, media type with content coding, `Content-Length` (C001-IF-012 §10); a coded body refused as `unsupported_media_type` naming the coding (C001-REQ-0635) |
| add | `crates/oxigent-tools/src/web_fetch/body.rs` › bounded body reader and decoder | 10 MiB cap with the `too_large` error result on the direct and the proxy path; decode order byte-order mark, header label, UTF-8 with `encoding_rs` (C001-IF-012 §10) |
| modify | `crates/oxigent-tools/src/web_fetch/markdown.rs` › `page_text` | Called with the decoded text; no change to the converter rules of C001-T-005 |
| add | `crates/oxigent-tools/src/web_fetch/cache.rs` › 15-minute cache | Process memory, tokio clock (`@test-clock` cases) |
| add | `crates/oxigent-tools/src/web_fetch/secondary.rs` › secondary request | Through the model client with retry; usage reported |
| add | `crates/oxigent-tools/tests/web_fetch_tool.rs` › tests | Every scenario |

## Preconditions

- C001-T-005, C001-T-015, C001-T-044 and C001-T-063 done.
- C001-T-100 done: C001-IF-012 §10, C001-REQ-0630 to C001-REQ-0633, C001-REQ-0608, C001-REQ-0618 and `errors.md` §2 record the body cap, the decoding rule with the O-2 outcome and the converter.

## Step outline (no production code)

1. Send the headers of C001-REQ-0610 and C001-REQ-0611 and no `Accept-Encoding` header, on the direct and the proxy path (C001-TS-0686).
2. Check the response headers before reading the body, in the order of C001-IF-012 §10: the HTTP status, then the media type (C001-REQ-0618) together with the content coding (C001-REQ-0635: a non-empty value other than `identity`, case and surrounding white space ignored, gives `unsupported_media_type` naming the coding), then `Content-Length`.
3. Refuse before reading when `Content-Length` announces more than 10 485 760 bytes; otherwise read up to the cap and stop when the streamed body passes it; close the connection and return the `too_large` error result naming the cap (C001-REQ-0630, C001-REQ-0631). Apply the same reader on the proxy path of C001-T-063 (C001-TS-0673).
4. Decode per C001-REQ-0632 and C001-REQ-0633; convert HTML through `page_text` (C001-REQ-0608), cache (C001-REQ-0619), cut to 100 000 scalar values (C001-REQ-0609).
5. Ask the secondary request with the `haiku` alias (C001-REQ-0606, C001-REQ-0607).
6. Map fetch and secondary failures to the error results of C001-REQ-0617, `too_large` included.
7. Tests: C001-TS-0672 to C001-TS-0676 (cap: exactly 10 485 760 bytes, one byte more, with and without `Content-Length`, chunked, 1 GiB body, proxy path, check order), C001-TS-0677 to C001-TS-0681 (declared charsets, no or unknown label, byte-order mark against the label, `<meta charset>` not read, U+FFFD), the added rows of C001-TS-0636, C001-TS-0684 to C001-TS-0686 (content codings refused, `identity` and empty or absent values accepted, no `Accept-Encoding` sent) and C001-TS-02094 (`mock-api` answers the secondary request with HTTP 302 to a second recording server: not followed, error result reported).

## Verification

- `cargo test -p oxigent-tools --test web_fetch_tool --features oxigent-model/test-connector`
- `cargo test --release -p oxigent-tools --test markdown_gate`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] The converter gate result of C001-T-005 still holds in the integrated tool
- [ ] A body over 10 485 760 bytes yields the `too_large` error result without converting, and no more than the cap is read
- [ ] Decoding follows byte-order mark, header label, UTF-8; `<meta charset>` is ignored
- [ ] A content-coded body is refused as `unsupported_media_type` naming the coding before the body is read, and no page request carries `Accept-Encoding`
- [ ] Progress reported
