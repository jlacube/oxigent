---
id: "C001-ADR-002"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-002 — Bash command parser for permission analysis

## Context and problem

The permission engine (C001-COMP-005) decides Bash calls on the subcommands of the command text
(C001-IF-011 §4; C001-REQ-0726 to C001-REQ-0736). It needs a Bash-syntax parser on every platform,
because the Bash tool uses Git Bash on Windows (Q-winshell-01). The parser must cover the
constructs of C001-IF-011 §4.1, expose every simple command at any depth (C001-REQ-0727,
C001-REQ-0728), keep words, assignments and redirections as written (§4.3, §4.4, §4.6) and fail
cleanly on syntax errors, which become the ask outcome (C001-REQ-0729). The Bash tool reuses the
analysis for its exit-code rule (C001-REQ-0506) and the single-file read rule (C001-REQ-0431).

Without a decision, the implementer would choose between a library and an own parser alone.
That choice sets the parser-differential risk: a command that the parser reads differently from
bash can hide a subcommand from a deny rule. RK-6 already records that Bash rules are not a
security boundary, but deny rules must hold for the commands they name. The spec left this
build-or-reuse choice to 20-plan (architecture.md §6.2 item 2, C001-R-003 §G).

## Considered options

Analysis: [OA-006](OA-006-bash-parser.md) (C001-OA-006), five candidates. Presented:

1. **`brush-parser` behind an internal adapter** (3.85) — the parser of the bash-compatible shell
   `brush`; pure Rust, MIT, pre-1.0.
2. **`tree-sitter-bash`** (3.30) — byte ranges on every node, but a C runtime built through `cc`
   and error-recovering trees that the adapter must reject.
3. **Own recursive-descent parser** (3.05) — no dependency, the largest effort and the highest
   initial differential risk.

Rejected in OA-006: splitters only (breaks C001-REQ-0728) and `yash-syntax` (GPL, POSIX grammar).

## Decision outcome

- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-bashparser-01, Round 1 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "brush-parser + adapter (Recommended)"

Chosen: **`brush-parser`, used only inside an adapter module of `oxigent-core`**. The adapter turns
its syntax tree into the engine's own command model: simple commands with leading assignments,
words as written, redirections with operator and target, and the nesting context. Any parse error
becomes "unparseable". The parser of a shell built for bash compatibility gives the lowest
differential risk for one pure-Rust, permissive dependency, and the adapter makes the choice cheap
to reverse (Principle 6). The margin to `tree-sitter-bash` is 0.55, so there is no near tie.

**`unsafe`:** none in the project's code. The adapter uses only the crate's safe API. Whether the
crate itself contains `unsafe` is informational (C001-CON-16 binds workspace crates only) and is
recorded with `cargo geiger` during verification.

## Consequences

- **Good:** bash-only forms (`|&`, `[[ ]]`, `(( ))`, process substitution, `&>`) are in the
  grammar, so common commands parse instead of falling to the ask outcome. The analysis is pure
  Rust and identical on Linux, macOS and Windows (C001-NFR-015). There is no C toolchain
  requirement.
- **Bad:** a pre-1.0 dependency whose API can change between minor versions. Mitigation: pin the
  minor version and keep every `brush-parser` type inside the adapter. No such type appears in any
  signature outside the module, let alone a public one (C001-CON-12).
- **Components:** C001-COMP-005 (owner of the adapter and the command model); C001-COMP-012 and
  C001-COMP-011 consume the command model through `oxigent-core` (C001-CON-13 direction holds).
- **Constraints:** C001-CON-16 (no `unsafe`), C001-CON-12 (no third-party type in the public API),
  C001-CON-13 (dependency direction), C001-CON-17 (MSRV floor 1.89).
- **Proposed constraint for a later spec revision** (reported, not written into the approved
  spec): "Third-party parser types stay inside the Bash-analysis adapter of C001-COMP-005; the
  engine and the tools work on the adapter's command model."
- **Follow-up tasks:**
  1. Spike, first task of the permission-engine work: parse every construct of C001-IF-011 §4.1 in
     bash mode, including here-documents with quoted and unquoted delimiters, nested `$( … )`
     inside double quotes, backquotes, `case` patterns, `|&`, `<( … )` and `>( … )`. Confirm that a
     trailing `&&` and an unterminated quote are errors. Check whether nodes carry source
     positions or whether the §4.4 matching text is rebuilt from the words. Run the CAP-07
     Bash acceptance cases through the adapter. If the spike fails on fidelity, OA-006's
     sensitivity applies and the next candidate is `tree-sitter-bash`.
  2. Differential and property tests: generated commands parsed by the adapter, with each
     simple command's words compared to bash's own word splitting (`bash -c 'printf "%s\n" …'`
     on the CI runners); no panic on any input (C001-NFR-009).
- **Follow-up actions, to verify** (no web access during this decision): the current
  `brush-parser` version, licence and `rust-version` against the project MSRV (C001-NFR-010); its
  dependency tree with `cargo tree -p brush-parser`; `cargo deny check` (licences, advisories,
  duplicates); the RustSec status; the parser options that select bash mode rather than POSIX or
  `sh` mode.
- **Risk:** RK-6 stays open as accepted. A command whose parse matches bash still bypasses
  command-text rules through `sh -c`, absolute paths or interpreters (architecture.md §6.1).
