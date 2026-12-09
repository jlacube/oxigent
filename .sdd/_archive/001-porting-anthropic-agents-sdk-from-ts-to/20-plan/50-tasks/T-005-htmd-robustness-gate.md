---
id: "C001-T-005"
title: "Gate: htmd robustness on 100 000 nested elements and a 10 MiB page"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-01"
status: done
depends_on: [C001-T-001]
implements: [C001-REQ-0608]
satisfies_ac: []
verified_by: [C001-TC-006]
components: [C001-COMP-013]
risk_refs: [C001-RISK-013]
estimate: S
report: { commit: 8b3ddec, completed_at: 2026-11-29, notes: "htmd failed the gate (deep inputs >10 s); §5 fallback applied: own html5ever-tokenizer converter passes all fixtures and the gate (release 0.07/0.16/0.62 s); architect to supersede ADR-005." }
---

# C001-T-005 — Gate: htmd robustness on 100 000 nested elements and a 10 MiB page

## Intent

Run the robustness gate of C001-ADR-005 early, so that the WebFetch task (C001-T-064) starts with
a settled converter. `htmd` is adopted only if both hostile inputs convert without an abort within
the time bound; otherwise the own converter on `html5ever` (candidate B) is used under the same
fixtures and the architect supersedes the ADR.

- **ADRs:** C001-ADR-005 (fallback: own iterative converter on `html5ever`); superseded by C001-ADR-012 (own converter on the `html5ever` tokenizer), written by the architect under C001-T-100.
- **Outcome (recorded in `docs/dependencies.md` "C001-ADR-005 robustness gate"):** htmd failed the gate (deep inputs not finished within 10 s); the `10-strategy.md` §5 fallback was applied. The converter is the runtime's own, built on the `html5ever` tokenizer (not its tree builder): no document tree, no recursion, nesting indentation capped at 32 levels, output capped at 32 MiB. It passes the fixtures and the gate (release 0.07 s, 0.16 s, 0.62 s). C001-REQ-0608 as revised by C001-T-100 names no converter and records this outcome; C001-T-064 integrates it.
- **DoD:** C001-DOD-006 (feeds), C001-DOD-024 (no abort on hostile input).
- **Record correction (plan re-review, critic CR-12; `60-test-plan.md` §8 and §11 item 10):** this task owns the module-level part of C001-TC-006 (gate and golden fixtures). C001-TS-0618 and C001-TS-0619 observe the WebFetch secondary request, so they run in the C001-T-064 extension of C001-TC-006 (`web_fetch_tool.rs`). The task stays done; its module-level tests exist.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/web_fetch/markdown.rs` › internal conversion function | One function from decoded page text to Markdown, options set explicitly (ATX headings, fenced code, inline links, dropped `script`, `style`, `noscript`, `template`, `iframe`, `head`) |
| add | `crates/oxigent-tools/tests/markdown_gate.rs` › gate tests | 100 000 nested `div` elements; a 10 MiB page; run on a thread with the default stack size |
| add | `crates/oxigent-tools/tests/fixtures/markdown/` › fixtures | C001-TS-0618 cases plus lists, tables, links, nested code, entities, dropped elements |
| add | `.github/workflows/ci.yml` › job `test`, step "Converter gate in a release build" | `cargo test --release -p oxigent-tools --test markdown_gate` on the three platforms: holds the 10 s bound of the gate in a release build (C001-ADR-012 rule 7, C001-TC-006). Record correction (`60-test-plan.md` §7, §11 item 49): the step was added with this task; C001-T-064 keeps it green |

## Preconditions

- C001-T-001 done; `htmd` version pinned by C001-T-003 (ordered before this task in the hand-off).

## Step outline (no production code)

1. Implement the internal function with every converter option set explicitly.
2. Generate the two hostile inputs in the test; run each conversion inside `spawn_blocking` with a time bound of 10 s on the CI runners (the test plan may tighten it).
3. Assert completion without abort and that output is valid UTF-8 without raw tags for the fixture pages.
4. Decide: pass keeps `htmd`; failure switches the function body to an `html5ever`-based converter without recursion, with depth and output caps, and the architect is informed to supersede C001-ADR-005 (applied: tokenizer-based converter, see Outcome).
5. Record the outcome in `docs/dependencies.md`.

## Verification

- `cargo test -p oxigent-tools --test markdown_gate`
- `cargo test -p oxigent-tools web_fetch::markdown`

## Done when

- [ ] Both hostile inputs convert without abort within the bound on Linux, macOS and Windows
- [ ] Fixture outputs match the golden Markdown files
- [ ] The converter decision is recorded
- [ ] Progress reported
