---
id: "C001-OA-011"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-011 — HTML-to-Markdown converter

## Problem

WebFetch (C001-COMP-013) converts content of media type `text/html` to Markdown before the
secondary request (C001-REQ-0608, C001-IF-012 §10). The first 100 000 characters of the result
are then sent on (C001-REQ-0609), and the converted content is cached for 15 minutes
(C001-REQ-0619). C001-AC-0608.1 (C001-TS-0618) fixes the observable forms: an `<h1>` becomes the
ATX heading `# Install`, `<code>` becomes inline code in backticks, and no `<h1>` tag remains.
Markdown and other text types pass through unchanged (C001-TS-0619).

The input is hostile by nature. It comes from any web host that the user approved, so it can be
malformed, very large or deeply nested. A tree walk that recurses once per nesting level can
overflow the thread stack. That aborts the whole host process, which is worse than a panic
because no task boundary contains it (C001-CON-18 does not help).

Binding constraints:

- Principle 5 and C001-NFR-009: no panic, and no abort, on malformed input.
- C001-NFR-001 and architecture.md §6 "Performance": CPU-heavy work stays off the session task.
- C001-CON-16: no `unsafe` in workspace crates. The `unsafe` code of dependencies is weighed as
  supply-chain risk.
- C001-CON-12: the converter is internal and has no semver exposure.
- Principle 7, C001-NFR-005 and the constitution's forbidden licences.

Out of scope:

- the fetch, redirects, address checks and proxy handling (C001-IF-012 §10, a separate 20-plan
  ADR candidate);
- decoding a body whose charset is not UTF-8, which C001-IF-012 §10 does not specify (an open
  point reported with C001-ADR-005);
- extracting the main content of a page (readability heuristics), which C001-REQ-0608 does not
  ask for.

No web access in this session. Versions, licences and RustSec states are as last known and are
listed for verification in C001-ADR-005.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Markdown output fit | 30 |
| Robustness on hostile HTML | 20 |
| Licence and supply-chain health | 25 |
| Low dependency weight and compile time | 10 |
| Low implementation and upkeep effort | 15 |

- **Markdown output fit:** produces the C001-AC-0608.1 forms (ATX headings, backtick code,
  fenced blocks for `<pre>`), keeps links, lists and tables readable, drops `script`, `style` and
  similar content, and gives deterministic output for the same input.
- **Robustness on hostile HTML:** parses like an HTML5 browser, never panics, and stays bounded
  in stack depth, memory and time on deeply nested or very large pages (Principle 5,
  C001-NFR-009).
- **Licence and supply-chain health:** licence against the forbidden list, maintainers, release
  activity, RustSec state, `unsafe` in the dependency path.
- **Low dependency weight and compile time:** transitive crates and build time added to
  `oxigent-tools` (Principle 7).
- **Low implementation and upkeep effort:** code and fixtures the project writes and maintains.

Weights sum to 100 %.

## Candidates

- **A. `htmd`**: a converter modelled on turndown.js, built on `html5ever` (Apache-2.0).
  Options cover the heading style (ATX), the code-block style (fenced) and skipped tags, with
  custom handlers per element.
- **B. Own converter on `html5ever`**: parse with `html5ever` into its reference DOM
  (`markup5ever_rcdom`) or a small arena tree. Walk the tree with an explicit stack and a depth
  cap, and map a fixed tag set to Markdown:
  - `h1` to `h6` as ATX headings, `p`, `br`, `hr`;
  - `a` as inline links, `em` and `strong`, `code`, and `pre` as fenced blocks;
  - `ul`, `ol` and `li` as lists, `blockquote`, `table` as pipe rows, `img` as its alt text;
  - `script`, `style`, `noscript`, `template` and `head` dropped.
- **C. `html2text`**: an HTML-to-text renderer on `html5ever` (MIT) with Markdown-like
  decorations, built for terminal display: lines wrap at a width, and links become numbered
  references.
- **D. `fast_html2md`**: a streaming converter on Cloudflare's `lol_html` (stated licence MIT, to
  verify).
- **E. `html2md`**: the long-standing converter on `html5ever`, licensed GPL-3.0-or-later as last
  known (to verify).

Also known and not scored: `mdka` and `html-to-markdown-rs`. Their facts could not be checked
in this session, and they add no trade-off that A to D do not already cover.

## Scores

| Candidate | Markdown output fit | Robustness on hostile HTML | Licence and supply-chain health | Low dependency weight and compile time | Low implementation and upkeep effort | Weighted |
|---|---|---|---|---|---|---|
| A. `htmd` | 5 | 3 | 3 | 3 | 5 | 3.90 |
| B. Own converter on `html5ever` | 4 | 5 | 4 | 3 | 2 | 3.80 |
| C. `html2text` | 3 | 4 | 4 | 3 | 4 | 3.60 |
| D. `fast_html2md` | 4 | 4 | 2 | 2 | 5 | 3.45 |
| E. `html2md` | 4 | 3 | 1 | 3 | 5 | 3.10 |

Weighted = Σ score × weight (weights as fractions 0.30, 0.20, 0.25, 0.10, 0.15):

- A = 1.50 + 0.60 + 0.75 + 0.30 + 0.75 = 3.90
- B = 1.20 + 1.00 + 1.00 + 0.30 + 0.30 = 3.80
- C = 0.90 + 0.80 + 1.00 + 0.30 + 0.60 = 3.60
- D = 1.20 + 0.80 + 0.50 + 0.20 + 0.75 = 3.45
- E = 1.20 + 0.60 + 0.25 + 0.30 + 0.75 = 3.10

Justifications:

- **A.**
  - Fit 5: ATX headings and fenced code are options, and links and lists follow turndown's
    conventions. Table output is to check on fixtures.
  - Robustness 3: `html5ever` parses as the HTML5 specification says. Not verified: whether the
    traversal is iterative or recursive on deeply nested markup, and how memory behaves on very
    large pages. A recursive walk would overflow the stack, which aborts the process.
  - Supply chain 3: permissive licence, but one maintainer and pre-1.0. It builds on
    `markup5ever_rcdom`, which the html5ever project presents as a reference DOM rather than a
    supported one (to verify). The `tendril` crate in the `html5ever` stack holds a large amount
    of `unsafe` code.
  - Weight 3: the `html5ever` stack (`markup5ever`, `tendril`, `string_cache`, `phf` with
    build-time code generation).
  - Effort 5: one call with options.
- **B.**
  - Fit 4: the fixed tag set covers C001-AC-0608.1 and common pages. Edge cases (lists inside
    tables, inline white space) need own fixtures and tuning.
  - Robustness 5: an iterative walk with explicit depth and output caps, and property tests
    (C001-NFR-009), all under the project's control.
  - Supply chain 4: only the `html5ever` stack, maintained by the Servo project (MIT OR
    Apache-2.0). Same `tendril` exposure as A, but no single-maintainer converter in the path.
  - Weight 3: the same parser stack as A, without the converter crate.
  - Effort 2: about 400 to 700 lines plus fixtures, and the upkeep is the project's.
- **C.**
  - Fit 3: Markdown-like rather than Markdown. Lines wrap at a configured width, links become
    references, and tables use box-drawing characters. Whether it produces the C001-AC-0608.1
    forms is to check.
  - Robustness 4: mature, with a long history of fixes (depth handling to verify).
  - Supply chain 4: MIT, maintained for years, mainly by one maintainer.
  - Weight 3: the `html5ever` stack.
  - Effort 4: choose and configure a decorator and a width.
- **D.**
  - Fit 4: Markdown output with ATX headings (to verify).
  - Robustness 4: a streaming rewriter with no tree, so memory stays bounded.
  - Supply chain 2: the licence history of code derived from `html2md` (GPL) needs clarifying
    before use. `lol_html` pulls in Servo's `selectors` and `cssparser`, which are licensed
    MPL-2.0, a file-level copyleft licence that the constitution's forbidden list does not name.
    Whether MPL-2.0 is acceptable is P-01's reading.
  - Weight 2: `lol_html`, `cssparser`, `selectors`, `encoding_rs` and more.
  - Effort 5: one call.
- **E.**
  - Fit 4: ATX headings and backtick code.
  - Robustness 3: as A.
  - Supply chain 1: GPL-3.0-or-later is on the constitution's forbidden list.
  - Weight 3: the `html5ever` stack.
  - Effort 5: one call.

## Sensitivity

- **A vs B (top two, gap 0.10, a near tie).** A leads on fit (+1 × 0.30) and effort
  (+3 × 0.15). B leads on robustness (+2 × 0.20) and supply chain (+1 × 0.25). Moving x points of
  weight from effort to robustness changes the gap by −0.05 per point, so B overtakes A above
  x = 2. The ranking is therefore fragile.
- **Score risk.** A's robustness score is unverified. If `htmd` passes a test with 100 000 nested
  elements and a 10 MiB page without aborting, A's robustness becomes 4 and A = 4.10, a clear
  lead. If it recurses without bound, its robustness becomes 2 and A = 3.70, behind B. This test
  is the deciding verification item.
- **C** trails A by 0.30. Each point of weight moved from fit to robustness or supply chain
  narrows the gap by 0.03, so C leads only below about 20 % for fit. C001-AC-0608.1 makes
  Markdown fidelity the core of the requirement, so that weight is not plausible.
- No weights were changed after scoring.

## Presented

1. **A. `htmd`**: 3.90 (recommended)
2. **B. Own converter on `html5ever`**: 3.80
3. **C. `html2text`**: 3.60

## Recommendation

**A. `htmd`** (3.90): it produces the C001-AC-0608.1 forms with the least code. The adoption is
conditional on a robustness gate.

**Near-tie disclosure.** B is within 0.10 of A. The tie-breaker is Principle 6 (prefer the
decision that is cheaper to undo). The converter sits behind one internal function in
`oxigent-tools`, and the fixtures define its behaviour. Starting with `htmd` and moving to B
later costs one function body. Starting with B commits about 400 to 700 lines first.

The condition: before adoption, `htmd` must pass the deep-nesting and large-page test of the
Sensitivity section. If it fails, B is taken and C001-ADR-005 is superseded.

If P-01 weighs Principle 5 and Principle 7 above effort, B is the choice.

## Rejected

- **D. `fast_html2md`**: the licence provenance of its derived code is unclear, and its MPL-2.0
  transitive dependencies need a licence reading. It is also the heaviest tree.
- **E. `html2md`**: GPL-3.0-or-later is a forbidden licence (constitution, Forbidden
  technologies).
