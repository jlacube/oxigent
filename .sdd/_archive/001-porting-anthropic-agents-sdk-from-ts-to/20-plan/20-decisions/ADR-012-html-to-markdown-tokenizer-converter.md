---
id: "C001-ADR-012"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-012 — HTML-to-Markdown converter on the html5ever tokenizer (supersedes C001-ADR-005)

## Context and problem

[C001-ADR-005](ADR-005-html-to-markdown.md) chose `htmd` for the HTML-to-Markdown conversion of
WebFetch (C001-COMP-013, C001-REQ-0608), behind a robustness gate. It also fixed the fallback: if
`htmd` fails the gate, candidate B of C001-OA-011 (an own converter on `html5ever`) is used and
C001-ADR-005 is superseded. The `10-strategy.md` §5 row "C001-ADR-005: htmd fails the robustness
gate" states the same rule.

The gate ran in C001-T-005 (commit 8b3ddec; C001-TC-006; results in `docs/dependencies.md`,
section "C001-ADR-005 robustness gate"), each input on a thread with the default 2 MiB stack, the
size of a `spawn_blocking` thread:

- 100 000 nested `div` and 100 000 nested `ul`/`li`: `htmd` 0.7.0 did not finish within 10 s, in
  debug or in release builds;
- a 10 MiB page: the release build finished, the debug build did not finish within 10 s;
- C001-T-003 had already found that the `htmd` walker recurses once per nesting level and
  overflows a 2 MiB stack at about 2 000 levels in release builds. A stack overflow aborts the host
  process, which C001-CON-18 cannot contain (Principle 5).

The requirements are unchanged by this decision: C001-REQ-0608 with C001-AC-0608.1
(C001-TS-0618), C001-REQ-0609, C001-REQ-0619 and C001-TS-0619. The spec revision of C001-T-100
added the 10 MiB body cap before conversion (C001-REQ-0630, C001-REQ-0631) and the charset
decoding of the body (C001-REQ-0632, C001-REQ-0633). The rationale of C001-REQ-0608 now names the
converter as the runtime's own, built on the html5ever tokenizer without a document tree or
recursion.

## Considered options

Options analysis: [OA-011](OA-011-html-to-markdown.md) (C001-OA-011). Its Sensitivity section
named the gate as the deciding item: with a robustness score of 2 for a failing `htmd`, A scores
3.70 and falls behind B (3.80).

- **A. `htmd`**: failed the gate. An abort on deep nesting breaks Principle 5, so A is no longer
  presentable.
- **B. Own converter on `html5ever`**: chosen, in the tokenizer variant described below.
- **C. `html2text`** (3.60): renders Markdown-like terminal text rather than the C001-AC-0608.1
  forms, and it also builds the html5ever tree, whose depth behaviour is unverified.
- D. `fast_html2md` and E. `html2md`: still rejected for the reasons of C001-OA-011 (unclear
  licence provenance and MPL-2.0 dependencies; GPL-3.0-or-later).

**Variant of B.** C001-OA-011 described B as a document tree walked with an explicit stack. The
implementation uses the html5ever **tokenizer** without its tree builder. At 100 000 levels, the
html5ever tree builder under `htmd` also did not finish within the bound (`docs/dependencies.md`),
and a token stream needs neither a tree nor a stack entry per nesting level.

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-29
- **Decider:** P-01, through the conditional decision recorded in C001-ADR-005 (Q-htmlmd-01, Round
  2 of the [20-plan questions log](../questions-log.md), answer "htmd with a robustness gate
  (Recommended)") and the `10-strategy.md` §5 outcome rule approved with the plan at G3. The
  implementer applied the rule in C001-T-005; this ADR records it for the G3 re-approval of
  C001-T-100.
- **Supersedes:** [C001-ADR-005](ADR-005-html-to-markdown.md).

Chosen: **B, an own converter on the `html5ever` tokenizer.** It is the fallback named by the
accepted decision, and the only presented candidate that passed the gate: in release builds,
0.07 s for 100 000 nested `div`, 0.16 s for 100 000 nested `ul`/`li` and 0.62 s for the 10 MiB
page (0.9 s, 1.5 s and 5.0 s in debug builds). No near-tie argument applies: A fails a Must
quality (no abort), and C does not produce the Markdown forms of C001-AC-0608.1.

Rules fixed by this decision. Rules 3 and 5 of C001-ADR-005 carry over unchanged; rules 1, 2 and 4
are restated for the own converter.

1. **Placement.** `html5ever` 0.40.1 replaces the `htmd` pin in `[workspace.dependencies]` and is
   a normal dependency of `oxigent-tools` only. The converter is the module
   `crates/oxigent-tools/src/web_fetch/markdown.rs`, with `page_text(media_type, decoded)` and
   `html_to_markdown(html)`. Their signatures use only `&str` and `String`; no html5ever type
   leaves the module (C001-CON-12).
2. **Mechanism.** The html5ever tokenizer streams tokens into a sink that keeps small state stacks.
   There is no document tree and no recursion, so the cost is linear in the input size and does
   not depend on the nesting depth.
3. **Bounds.** List and quote nesting adds indentation or a quote marker up to 32 levels. Deeper
   levels are written at level 32, and their end tags still balance. The output is capped at
   32 MiB: conversion stops at the cap and returns the text written so far. The input is at most
   10 MiB (C001-REQ-0630).
4. **Output style** (C001-ADR-005 rule 2):
   - ATX headings; fenced code blocks, with the language taken from `class="language-…"`; inline
     links and images; GFM pipe tables; `**` and `*` emphasis; `---` rules; `>` quotes;
   - empty list items write nothing;
   - the content of `script`, `style`, `noscript`, `template`, `iframe`, `head` and `title` is
     dropped (`title` is added to the list of C001-ADR-005).

   The converter code and its golden fixtures define the style. No crate default is involved, so
   an upgrade cannot change the output without a fixture failing.
5. **Order and media type** (C001-ADR-005 rule 3): decode the body (C001-REQ-0632,
   C001-REQ-0633), convert it, cache the result (C001-REQ-0619), then cut it to 100 000 Unicode
   scalar values for the secondary request (C001-REQ-0609). `page_text` converts only content
   whose media-type essence is `text/html` (any parameters, any letter case). Other content passes
   unchanged (C001-TS-0619).
6. **Execution** (C001-ADR-005 rule 4): the conversion runs in `tokio::task::spawn_blocking`.
   `html_to_markdown` returns a `String` and has no error path; it converts malformed HTML on a
   best-effort basis. If the blocking task fails anyway (a panic there is a defect), WebFetch
   returns the error result of C001-REQ-0617 for a failed fetch, and the session task does not
   panic.
7. **Gate and fixtures** (C001-ADR-005 rule 5 and its gate):
   - C001-TC-006 (`crates/oxigent-tools/tests/markdown_gate.rs`) keeps the gate as a regression
     test: 100 000 nested `div`, 100 000 nested `ul`/`li` and a 10 MiB page, each on a thread with
     the default 2 MiB stack.
   - The 10 s bound applies to the release build, which the CI `test` job runs on Linux, macOS and
     Windows. Debug and coverage builds run the same inputs with a 60 s watchdog against hangs.
     `html5ever`, `markup5ever` and `tendril` are optimised in debug builds
     (`[profile.dev.package.*]`).
   - The `markdown` fixtures (`crates/oxigent-tools/tests/fixtures/markdown/`) are the behaviour
     contract that any later change must meet: C001-TS-0618, lists, a table, links and images,
     nested code with a language, inline code containing a backtick, entities, dropped elements,
     headings, emphasis, a quote, a rule and a line break.

## Consequences

- **Good:**
  - Stack use and time no longer depend on the nesting depth. The abort path that C001-ADR-005
    left open is closed, and the gate passes with a wide margin.
  - `htmd` and its `ego-tree` dependency leave the graph. No single-maintainer converter crate
    remains in the content path (C001-OA-011, supply-chain criterion).
  - The output style is fixed by own code and fixtures, not by crate defaults.
- **Bad:**
  - The project maintains about 640 lines of converter code (`markdown.rs` without its unit
    tests), within the estimate of 400 to 700 lines in C001-OA-011.
  - No HTML5 tree construction: implied end tags, misnested formatting elements and misplaced
    table content are not repaired as a browser would repair them. The converter's own state
    rules decide, and only the fixtures define the result, so pages with badly nested markup can
    convert less faithfully than with a tree-based converter.
  - `html5ever` is pre-1.0, and its tokenizer API changes between minor releases. The minor
    version stays pinned, and an upgrade passes the fixtures and the gate first.
  - The supply-chain exposure of the html5ever stack noted in C001-ADR-005 remains (`tendril`
    holds `unsafe` code; `string_cache` and `phf` generate code at build time). C001-CON-16 binds
    workspace code only, so it is kept.
- **Components:** C001-COMP-013.
- **Constraints:** C001-CON-12 (internal converter), C001-CON-16 (no `unsafe` in workspace code),
  C001-CON-18 (does not cover an abort, hence the depth-independent mechanism).
- **Risks:** C001-RISK-013 materialised (`htmd` failed the gate) and is resolved by this ADR.
- **Tasks:** C001-T-005 (done; applied the fallback and built the converter and the gate);
  C001-T-064 uses the converter in the WebFetch content pipeline.
- **Dependency checks** (C001-T-003, `docs/dependencies.md`): `html5ever` 0.40.1, `markup5ever`
  0.40.0, `tendril` 0.5.1, `string_cache` 0.11.0, `web_atoms` 0.3.0 and `phf` 0.14.0 have
  permissive licences, no RustSec advisory and a `rust-version` of 1.85 or lower. The follow-up
  actions of C001-ADR-005 that concern `htmd` (option names, release activity, `rust-version`) no
  longer apply.
