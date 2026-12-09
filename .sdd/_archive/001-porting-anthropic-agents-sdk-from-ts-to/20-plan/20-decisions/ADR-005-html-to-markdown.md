---
id: "C001-ADR-005"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: superseded
---
# C001-ADR-005 — HTML-to-Markdown converter

> **Superseded by [C001-ADR-012](ADR-012-html-to-markdown-tokenizer-converter.md) on
> 2026-11-29.** `htmd` failed the robustness gate below in C001-T-005, and the fallback this ADR
> names (candidate B, an own converter on `html5ever`) applies. The text below is kept unchanged
> as the record of the original decision.

## Context and problem
WebFetch (C001-COMP-013) converts `text/html` content to Markdown before the secondary request
(C001-REQ-0608). It then caps the result at 100 000 characters (C001-REQ-0609) and caches it
(C001-REQ-0619). C001-AC-0608.1 fixes ATX headings, backtick code and the absence of raw tags.

The input comes from any web host the user approved, so it can be malformed, very large or deeply
nested. A converter that recurses once per nesting level can overflow the stack and abort the
host application, which C001-CON-18 cannot contain (Principle 5, C001-NFR-009). Without a
decision, an implementer could also pick the most familiar crate, `html2md`, whose licence
(GPL-3.0-or-later) is forbidden by the constitution.

## Considered options
Options analysis: [OA-011](OA-011-html-to-markdown.md) (C001-OA-011), five candidates.

- **A. `htmd`** (3.90, recommended): the best Markdown fidelity at the lowest effort; one
  maintainer, and robustness on deep nesting not verified.
- **B. Own converter on `html5ever`** (3.80): an iterative walk with depth and output caps under
  the project's control; about 400 to 700 lines to write and maintain.
- **C. `html2text`** (3.60): mature, but it renders terminal text in a Markdown-like style rather
  than Markdown.
- Rejected: `fast_html2md` (3.45; unclear licence provenance, MPL-2.0 transitive dependencies,
  heaviest tree) and `html2md` (3.10; GPL-3.0-or-later is forbidden).

## Decision outcome
- **Status:** superseded by [C001-ADR-012](ADR-012-html-to-markdown-tokenizer-converter.md)
  (2026-11-29); accepted 2026-11-28
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-htmlmd-01, Round 2 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "htmd with a robustness gate (Recommended)"

Chosen: **A. `htmd`**, behind a robustness gate. A and B are a near tie (gap 0.10). The
tie-breaker is Principle 6: the converter sits behind one internal function, and the fixtures
define its behaviour, so moving from `htmd` to B later costs one function body. B, built first,
would commit the full converter code before we know whether it is needed.

**Gate.** Before the WebFetch task closes, a test converts a page of 100 000 nested elements and a
10 MiB page. Both must finish without an abort, within a time bound that the test plan sets. If
`htmd` fails, the implementation uses candidate B and this ADR is superseded.

Rules fixed by this decision:

1. **Placement.** A normal dependency of `oxigent-tools` only, behind one internal function that
   takes the decoded page text and returns Markdown (C001-CON-12: no semver exposure).
2. **Configuration.** ATX headings, fenced code blocks, inline links. `script`, `style`,
   `noscript`, `template`, `iframe` and `head` content are dropped. The options are set
   explicitly, never left at their defaults, so a crate upgrade cannot change the output style
   without a fixture failing.
3. **Order.** Decode the body, convert it, cache the result (C001-REQ-0619), then cut it to
   100 000 characters, counted in Unicode scalar values, for the secondary request
   (C001-REQ-0609). Content that is not HTML is never passed to the converter (C001-TS-0619).
4. **Execution.** The conversion runs in `tokio::task::spawn_blocking`, because it is CPU work on
   input of unbounded size (architecture.md §6 "Performance"). A converter error yields the
   WebFetch error result for a failed fetch, never a panic.
5. **Fixtures.** C001-TS-0618 plus fixtures for lists, tables, links, nested code, entity
   decoding and dropped elements. They are the behaviour contract that any replacement must meet.

## Consequences
- **Good:** C001-REQ-0608 is met with very little code, and the output style is pinned by
  configuration and fixtures. Replacing the converter is a local change.
- **Bad:** a single-maintainer, pre-1.0 crate enters the dependency graph, together with the
  `html5ever` stack. That stack's `tendril` crate holds a large amount of `unsafe` code, which is
  supply-chain risk rather than workspace code (C001-CON-16 is kept). The build gains the
  `string_cache` and `phf` code generation.
- **Components:** C001-COMP-013.
- **Constraints:** C001-CON-12 (internal only), C001-CON-16 (no `unsafe` in workspace code),
  C001-CON-18 (does not cover a stack overflow, hence the gate).
- **Open points for the conductor** (spec questions, not settled by this ADR):
  - C001-IF-012 §10 sets no maximum body size for a page request. Conversion memory grows with
    the body, so a cap (for example 10 MiB, ending with a `too_large`-style error) would bound
    it.
  - The decoding of HTML bodies whose `charset` is not UTF-8 (for example `windows-1252`) is not
    specified. Decoding them would need `encoding_rs` or an equivalent. Until this is settled,
    invalid sequences become U+FFFD, as for Read (C001-REQ-0412).
- **Follow-up actions, to verify before the WebFetch task closes** (no web access in this
  session):
  - `cargo deny check licenses advisories` for `htmd`, `html5ever`, `markup5ever`,
    `markup5ever_rcdom`, `tendril` and `string_cache`: Apache-2.0 for `htmd`, MIT OR Apache-2.0
    for the rest, and no RustSec advisory (C001-NFR-005);
  - `rust-version` at or below the C001-NFR-010 toolchain;
  - the option names for item 2 in the pinned version;
  - the robustness gate above;
  - `htmd` release activity. If it has no release for more than a year, or RustSec flags it as
    unmaintained, B replaces it under the same fixtures.
