---
id: "C001-T-064"
title: "WebFetch tool: conversion, secondary request, cache and errors"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: todo
depends_on: [C001-T-005, C001-T-015, C001-T-044, C001-T-063, C001-T-100]
implements: [C001-REQ-0606, C001-REQ-0607, C001-REQ-0608, C001-REQ-0609, C001-REQ-0610, C001-REQ-0611, C001-REQ-0617, C001-REQ-0618, C001-REQ-0619]
satisfies_ac: []
verified_by: [C001-TS-0616, C001-TS-0617, C001-TS-0618, C001-TS-0619, C001-TS-0620, C001-TS-0621, C001-TS-0622, C001-TS-0632, C001-TS-0633, C001-TS-0634, C001-TS-0635, C001-TS-0636, C001-TS-0638, C001-TS-0639, C001-TS-0640, C001-TS-0657, C001-TS-0658, C001-TS-0659, C001-TS-0660]
components: [C001-COMP-013]
risk_refs: [C001-RISK-013, C001-RISK-024]
estimate: L
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-064 — WebFetch tool: conversion, secondary request, cache and errors

## Intent

Complete the WebFetch tool: prefer Markdown in `Accept`, identify the app in the `User-Agent`,
refuse content that is not text, convert HTML with the gated converter of C001-T-005 in
`spawn_blocking`, cache the converted page for 15 minutes on the tokio clock, cut it to 100 000
characters, answer the prompt through a secondary request with the `haiku` alias, and report
failed fetches and failed secondary requests as error results.

- **Interfaces:** C001-IF-012 §10 as revised by C001-T-100; C001-IF-013 (WebFetch input); C001-IF-014 §3.
- **ADRs:** C001-ADR-005 items 2 to 5; C001-ADR-009.
- **Body cap (Q-webfetchbody-01, questions-log Round 4):** a page body larger than 10 MiB is not converted; the call returns an error result of kind `too_large`. The cap matches the 10 MiB page of the C001-T-005 robustness gate.
- **Charset (Q-webfetchcharset-01, Round 4):** the body is decoded from the `charset` declared in `Content-Type` with `encoding_rs` (already in the graph through the ripgrep crates, C001-ADR-006); invalid sequences become U+FFFD. No label, an unknown label, a byte-order mark against the label and `<meta charset>` are open sub-case O-2, decided by P-01 in C001-T-100; this task implements the outcome C001-IF-012 §10 then records and decides none of them.
- **Oracle:** C001-TS-0637 runs in C001-T-096.
- **DoD:** C001-DOD-006.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/web_fetch/mod.rs` › WebFetch tool | Definition, description, flow |
| add | `crates/oxigent-tools/src/web_fetch/body.rs` › bounded body reader and decoder | 10 MiB cap with the `too_large` error result; `encoding_rs` decoding of the declared charset |
| add | `crates/oxigent-tools/src/web_fetch/cache.rs` › 15-minute cache | Process memory, tokio clock (`@test-clock` cases) |
| add | `crates/oxigent-tools/src/web_fetch/secondary.rs` › secondary request | Through the model client with retry; usage reported |
| add | `crates/oxigent-tools/tests/web_fetch_tool.rs` › tests | Every scenario |

## Preconditions

- C001-T-005, C001-T-015, C001-T-044 and C001-T-063 done.
- C001-T-100 done: C001-IF-012 §10, CAP-06 and `errors.md` record the body cap, the charset rule and the O-2 outcomes.

## Step outline (no production code)

1. Send the headers of C001-REQ-0610 and C001-REQ-0611.
2. Check the media type before reading the body (C001-REQ-0618).
3. Read the body up to 10 MiB; when `Content-Length` exceeds the cap, or the streamed body passes it, stop reading and return the `too_large` error result (Q-webfetchbody-01).
4. Decode with `encoding_rs` from the declared charset (Q-webfetchcharset-01; no or unknown label per the revised C001-IF-012 §10); convert HTML (C001-REQ-0608), cache (C001-REQ-0619), cut to 100 000 scalar values (C001-REQ-0609).
5. Ask the secondary request with the `haiku` alias (C001-REQ-0606, C001-REQ-0607).
6. Map fetch and secondary failures to the error results of C001-REQ-0617, `too_large` included.
7. Tests: the new body-cap and charset scenarios of the revised CAP-06 acceptance file (added to `verified_by` by the planner after C001-T-100), at least a body of exactly 10 MiB, of 10 MiB plus one byte with and without `Content-Length`, a `windows-1252` and a `Shift_JIS` page, and each O-2 case as recorded.

## Verification

- `cargo test -p oxigent-tools --test web_fetch_tool --features oxigent-model/test-connector`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] The converter gate result of C001-T-005 still holds in the integrated tool
- [ ] A body over 10 MiB yields the `too_large` error result without converting; declared charsets decode through `encoding_rs`
- [ ] Progress reported
