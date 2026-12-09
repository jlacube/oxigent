---
id: "C001-T-098"
title: "Crate documentation and published schemas"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-081, C001-T-088, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144]
implements: [C001-REQ-0151, C001-REQ-0905, C001-REQ-0411, C001-REQ-0732, C001-NFR-011]
satisfies_ac: []
verified_by: [C001-TS-01097, C001-TS-0908, C001-TS-0423, C001-TS-0742]
components: [C001-COMP-014, C001-COMP-015]
risk_refs: []
estimate: M
report: { commit: d5b60fa, completed_at: 2026-12-08, notes: "commits 8e4b217 d5b60fa; done run ci 48013395557 / 1 on d5b60fa all green: doc job link check ok for the five targets of C001-DOD-034 (DiagnosticSink page; docs/transcript-format.md; cli-json-result and cli-jsonl-record schemas; docs/read-binary-extensions.md; docs/safe-variables.md) and the generated lists match their source tables; shown to fail on a removed link (MISSING) and a renamed docs file (BROKEN); list_sessions and recent_exchanges doctests pass (oxigent doctests 24); CLI README documents --list-sessions (C001-IF-016), resume display, session line; first CI run on 8e4b217 (48010162654) failed doc on the oxigent bin/lib doc filename collision, fixed in d5b60fa" }
---

# C001-T-098 — Crate documentation and published schemas

## Intent

Publish the documentation C001-DOD-034 requires: the diagnostics mechanism, the transcript record
format, the `json` and JSON-lines output schemas, the Read tool's binary-extension list and the
permission engine's safe-variable list, linked from the crate docs; ship `schemas/v1/` with the
documentation; name the `test-connector` feature testing-only, outside the semver promise.

- **Interfaces:** C001-IF-001, C001-IF-003, C001-IF-005, C001-IF-006, C001-IF-009, C001-IF-011 §4.5,
  C001-IF-016.
- **CLI session additions (10-spec questions-log Rounds 48 to 51; C001-T-140 to C001-T-144):** the
  crate docs of `oxigent` document `list_sessions` and `recent_exchanges` (reads only, no lock, no
  credential; C001-IF-001 §10) with a doctest each; `crates/oxigent-cli/README.md` documents
  `--list-sessions` with its text line and its records, linking
  `schemas/v1/cli-session-list.schema.json` (C001-IF-016) beside the `json` and JSON-lines
  schemas, the resume display and the session line. These are documentation additions; the five
  link targets of C001-DOD-034 and the link check stay as they are.
- **Link check over the built HTML (SW-C-18; CR-125; C001-DOD-034 as revised at G2 065fd8e):**
  rustdoc's broken-link lint checks intra-doc links only, not links to `docs/` or `schemas/`. So a
  script reads the HTML that `cargo doc` writes and looks for a link to each of the five targets of
  C001-DOD-034: the diagnostics mechanism, the transcript record format, the `json` and JSON-lines
  output schemas, the binary-extension list and the safe-variable list. A target inside the built
  HTML counts when the linked page and anchor exist there. A target under `docs/` or `schemas/`
  counts when the linked file exists in the repository at the linked path. The check fails when a
  target has no link or a found link is broken, and it prints the link it found for each target.
- **DoD:** C001-DOD-034, DOD-G-03.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent/src/lib.rs` › crate docs | Links to every item of C001-DOD-034 |
| modify | `crates/oxigent/src/sessions.rs` › docs of `list_sessions`, `recent_exchanges` and their types | What each reads, its errors and its guarantees (C001-IF-001 §10), one doctest each |
| add | `docs/` › transcript format, output formats, lists | Generated from the source tables where possible; the output formats page names the session-list records (C001-IF-016) |
| modify | `crates/oxigent-cli/README.md` › output formats and schemas, sessions | Links, `schemas/v1/cli-session-list.schema.json` included; `--list-sessions`, the resume display and the session line (C001-IF-004) |
| add | `scripts/ci/doc_links.py` › link check over the built HTML | Finds a link to each of the five targets of C001-DOD-034 and checks it; prints the link per target (SW-C-18) |
| modify | `.github/workflows/ci.yml` › job `doc` | After `cargo doc --workspace --no-deps`, runs `python3 scripts/ci/doc_links.py` on `target/doc` |

## Preconditions

- C001-T-081 and C001-T-088 done; C001-T-140 to C001-T-144 done (the CLI session additions it
  documents).

## Step outline (no production code)

1. Write the crate-level documentation with the links of C001-DOD-034.
2. Generate the binary-extension and safe-variable lists from their source tables to avoid drift.
3. Run `cargo doc` with broken-link denial for the intra-doc links.
4. Write the link check over the built HTML and add it to the `doc` job; prove it fails when one of the five links is removed and when a linked `docs/` file is renamed.

## Verification

- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `python3 scripts/ci/doc_links.py target/doc`
- `cargo test --workspace --doc`

## Done when

- [ ] The link check of the `doc` job finds a link to each of the five targets of C001-DOD-034 in the built HTML and reports none of them broken (C001-DOD-034)
- [ ] The check fails on a removed link and on a missing `docs/` target
- [ ] `list_sessions` and `recent_exchanges` have crate docs with a passing doctest each, and the CLI README documents `--list-sessions` (linking C001-IF-016), the resume display and the session line
- [ ] Progress reported
