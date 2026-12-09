---
id: "C001-T-123"
title: "WebFetch page body: size cap, character decoding and content coding"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-064]
implements: [C001-REQ-0618, C001-REQ-0630, C001-REQ-0631, C001-REQ-0632, C001-REQ-0633, C001-REQ-0635]
satisfies_ac: []
verified_by: [C001-TS-0636, C001-TS-0672, C001-TS-0673, C001-TS-0674, C001-TS-0675, C001-TS-0676, C001-TS-0677, C001-TS-0678, C001-TS-0679, C001-TS-0680, C001-TS-0681, C001-TS-0684, C001-TS-0685, C001-TS-0686]
components: [C001-COMP-013]
risk_refs: [C001-RISK-013, C001-RISK-024]
estimate: L
report: { commit: 073ddd3, completed_at: 2026-12-01, notes: "Body cap on direct and proxy paths, content-coding refusal, charset decoding; CI green on 5a871a5" }
---

# C001-T-123 — WebFetch page body: size cap, character decoding and content coding

## Intent

Replace the body reader of C001-T-064 with the bounded reader and decoder of the spec revision: read
at most 10 MiB of a page body on the direct and the proxy path, refuse a coded body before reading
it, and decode accepted text by byte-order mark, declared charset or UTF-8. Split from C001-T-064 by
the plan re-review (critic CR-14): the scenarios observe the WebFetch tool's result and the absence
of a secondary request, so this task follows the tool.

- **Interfaces:** C001-IF-012 §10 "Body cap", "Character encoding" and "Content coding" (recorded by C001-T-100); `errors.md` §2 (`too_large`, `unsupported_media_type`, ERR-TOOL-022).
- **ADRs:** C001-ADR-009 (`encoding_rs`).
- **Body cap (C001-REQ-0630, C001-REQ-0631; Q-webfetchbody-01, 20-plan Round 4):** a body larger than 10 485 760 bytes gives an error result of kind `too_large` naming the cap and no secondary request, on the direct and the proxy path; a body of exactly 10 485 760 bytes is processed. Reading stops at the cap, and before the body when `Content-Length` announces more; the connection is closed.
- **Decoding (C001-REQ-0632, C001-REQ-0633, C001-REQ-0618 as revised; Q-webfetchcharset-01, 20-plan Round 4; O-2 decided by P-01 in Q-webfetchcharset-02, 10-spec Round 11, "UTF-8, BOM wins, no meta"):** a UTF-8, UTF-16LE or UTF-16BE byte-order mark wins; otherwise the `charset` label of `Content-Type` per the WHATWG label table (`encoding_rs::Encoding::for_label`, so `iso-8859-1` decodes as `windows-1252`); otherwise UTF-8, also for an unknown label or a `replacement` label (critic CR-24). An HTML `<meta charset>` is not read. Invalid sequences become U+FFFD and the call does not fail. Decoding runs after the cap and before the conversion.
- **Content coding (C001-REQ-0635, critic CR-30; C001-IF-012 §10 "Content coding"):** page requests send no `Accept-Encoding` header on the direct and the proxy path (C001-TS-0686), and a response whose `Content-Encoding`, compared without regard to letter case and surrounding white space, is non-empty and other than `identity` gives an error result of kind `unsupported_media_type` (ERR-TOOL-022) naming the coding, before the body is read and without a secondary request (C001-TS-0684, C001-TS-0685). The coding is checked with the media type, after the HTTP status and before `Content-Length`, so the cap counts the bytes received (C001-TS-0675). Parity: the reference decodes gzip, deflate and brotli (C001-REQ-0635), recorded for C001-T-099.
- **Header-check order (`10-spec/90-critic-report.md` CR-42, open spec minor; plan critic CR-17):** the order status, then media type together with content coding, then `Content-Length` follows C001-IF-012 §10. For a response refused for both its media type and its coding (for example `image/png` with `Content-Encoding: gzip`) the spec names no winning error text; this task does not decide it: its tests assert only `unsupported_media_type` before the body and no secondary request, and the conductor schedules the spec edit.
- **DoD:** C001-DOD-006.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-tools/src/web_fetch/headers.rs` › response header checks (created by C001-T-064) | Order status, media type with content coding, `Content-Length` (C001-IF-012 §10); a coded body refused as `unsupported_media_type` naming the coding (C001-REQ-0635) |
| modify | `crates/oxigent-tools/src/web_fetch/body.rs` › bounded body reader and decoder (created by C001-T-064) | 10 MiB cap with the `too_large` error result on the direct and the proxy path; decode order byte-order mark, header label, UTF-8 with `encoding_rs` (C001-IF-012 §10) |
| modify | `crates/oxigent-tools/src/web_fetch/direct.rs`, `crates/oxigent-tools/src/web_fetch/proxy.rs` › page request headers | No `Accept-Encoding` on either path |
| modify | `crates/oxigent-tools/tests/web_fetch_tool.rs` › tests (created by C001-T-064) | The scenarios of C001-TC-065 in `verified_by`, except the proxy rows below |
| modify | `crates/oxigent-it/tests/web_fetch_proxy_paths.rs` › tests (created by C001-T-064) | The proxy rows C001-TS-0673 and C001-TS-0686, through `query()` with the forwarding proxy (C001-TC-108; hand-off §5, as built) |

## Preconditions

- C001-T-064 done (tool flow with one body reader function; through it C001-T-062 and C001-T-063 for the direct and the proxy path).

## Step outline (no production code)

1. Send no `Accept-Encoding` header on the direct and the proxy path (C001-TS-0686).
2. Check the response headers before reading the body, in the order of C001-IF-012 §10: the HTTP status, then the media type (C001-REQ-0618) together with the content coding (C001-REQ-0635: a non-empty value other than `identity`, case and surrounding white space ignored, gives `unsupported_media_type` naming the coding), then `Content-Length`.
3. Refuse before reading when `Content-Length` announces more than 10 485 760 bytes; otherwise read up to the cap and stop when the streamed body passes it; close the connection and return the `too_large` error result naming the cap (C001-REQ-0630, C001-REQ-0631). Apply the same reader on the proxy path (C001-TS-0673).
4. Decode per C001-REQ-0632 and C001-REQ-0633 before the conversion of C001-T-064.
5. Tests: C001-TS-0672 to C001-TS-0676 (cap: exactly 10 485 760 bytes, one byte more, with and without `Content-Length`, chunked, 1 GiB body, proxy path, check order), C001-TS-0636 with its added rows, C001-TS-0677 to C001-TS-0681 (declared charsets, no, unknown or `replacement` label, byte-order mark against the label, `<meta charset>` not read, U+FFFD), C001-TS-0684 to C001-TS-0686 (content codings refused, `identity` and empty or absent values accepted, no `Accept-Encoding` sent).

## Verification

- `cargo test -p oxigent-tools --test web_fetch_tool --features oxigent-model/test-connector`
- `cargo test -p oxigent-it --test web_fetch_proxy_paths`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] A body over 10 485 760 bytes yields the `too_large` error result without converting, and no more than the cap is read
- [ ] Decoding follows byte-order mark, header label, UTF-8; `<meta charset>` is ignored
- [ ] A content-coded body is refused as `unsupported_media_type` naming the coding before the body is read, and no page request carries `Accept-Encoding`
- [ ] The scenarios of C001-T-064 in `web_fetch_tool.rs` still pass
- [ ] Progress reported
