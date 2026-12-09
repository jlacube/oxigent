---
id: "C001-OA-006"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-006 — Bash command parser for permission analysis

## Problem

The permission engine (C001-COMP-005) must parse every Bash command with a Bash-syntax parser on
every platform, Windows included, because the Bash tool runs Git Bash there (C001-IF-011 §4.1,
Q-winshell-01). It needs four things from the parser:

- the constructs listed in C001-IF-011 §4.1: pipelines, lists, subshells, groups, `$( … )` and
  backquotes, process substitution, `if`, `while`, `until`, `for`, `case`, function definitions,
  redirections and here-documents;
- every simple command at any nesting depth, substitutions and loop bodies included
  (C001-REQ-0727, C001-REQ-0728);
- the words, assignments and redirections of each simple command as written, quotes kept, so that
  the matching text of §4.4, the safe-assignment test of §4.3 (C001-REQ-0731, C001-REQ-0732) and
  the redirection checks of §4.6 (C001-REQ-0736) can be computed;
- a clean failure on any syntax error, which the engine maps to the ask outcome (C001-REQ-0729).

The same analysis also serves the Bash tool's exit-code rule (C001-REQ-0506, first subcommand) and
the single-file read rule of the Edit tool (C001-REQ-0431).

**Parser differential.** If the parser reads a command differently from bash, a crafted command
can hide a subcommand from a deny or ask rule. Bash rules are not a security boundary (RK-6;
architecture.md §6.1), but deny rules must still hold for the commands they name, so fidelity to
bash comes first.

**Binding constraints.**

- No `unsafe` in workspace crates (C001-CON-16, constitution Principle 2).
- Each dependency justified (Principle 7); no copyleft licence; no crate flagged unmaintained by
  RustSec (constitution, Forbidden technologies); `cargo deny` clean (C001-NFR-005).
- MSRV = latest stable minus 2, and not below 1.89 (C001-NFR-010, C001-CON-17).
- No third-party type in a public signature (C001-CON-12).
- Builds on Linux, macOS and Windows (C001-NFR-015).

**Out of scope.** The rule grammar (C001-IF-011 §2, §3), the wrapper and safe-variable lists
(§4.3, §4.5) and the read-only command set (§5) are fixed by the spec. This analysis chooses only
the parser that produces the syntax tree.

**Evidence.** C001-R-003 §C (RC-25) and §G (registry data for `brush-parser` 0.5.0 and `shlex`
2.0.1, read on 2026-11-28). Facts marked "to verify" come from the analyst's general knowledge: no
web source, `cargo tree` or RustSec lookup was available for this analysis.

## Criteria
| Criterion | Weight (%) |
|---|---|
| Bash fidelity: covers the §4.1 constructs and reads them as bash does (low parser-differential risk) | 30 |
| Fit to the analysis: simple commands at every depth, words as written, redirection kinds, clean syntax errors | 20 |
| Low build and maintenance effort for the project | 15 |
| Light, permissive, pure-Rust dependency (Principle 7, forbidden list, no C toolchain) | 20 |
| Maturity and upstream stability | 15 |

## Candidates
- **A. `brush-parser`** — the tokenizer and parser of the bash-compatible shell `brush` (MIT,
  0.5.0, updated 2026-11-26, about 0.5 M recent downloads, pre-1.0; C001-R-003 §G), used behind
  an internal adapter that maps its syntax tree to the engine's own command model.
- **B. Own recursive-descent parser** — written in `oxigent-core` for exactly the §4.1 subset,
  with no dependency.
- **C. `tree-sitter` with the `tree-sitter-bash` grammar** — an incremental parser with a C
  runtime and a generated C grammar (both MIT, to verify), used through the Rust bindings; any
  ERROR or MISSING node counts as unparseable.
- **D. Word splitter plus operator splitter ("do less")** — `shlex` (MIT OR Apache-2.0) or an own
  splitter for quoting, splitting on `&&`, `||`, `;`, `|`, `|&`, `&` and newline; every other
  construct (subshell, substitution, control flow, here-document) is treated as unparseable.
- **E. `yash-syntax`** — the POSIX shell parser of the `yash-rs` shell (licence GPL-3.0-or-later,
  to verify).

Also searched and not scored: `conch-parser`, a POSIX parser with no release in several years
(maintenance; to verify), which belongs to the same family as E.

## Scores
| Candidate | Bash fidelity | Analysis fit | Low effort | Light permissive dependency | Maturity | Weighted |
|---|---|---|---|---|---|---|
| A. `brush-parser` | 4 | 4 | 4 | 4 | 3 | 3.85 |
| B. Own parser | 2 | 5 | 1 | 5 | 2 | 3.05 |
| C. `tree-sitter-bash` | 3 | 4 | 4 | 2 | 4 | 3.30 |
| D. Splitters only | 1 | 2 | 5 | 5 | 4 | 3.05 |
| E. `yash-syntax` | 2 | 3 | 3 | 1 | 3 | 2.30 |

Justifications:

- **A.** Fidelity 4: the parser is written for a shell that aims at bash compatibility, so bash-only
  forms (`|&`, `[[ ]]`, `(( ))`, process substitution, `&>`) are in its grammar; not 5 because it is
  pre-1.0 and its handling of each §4.1 construct is to verify in a spike. Fit 4: words keep their
  quotes (expansion happens later in the shell), and a separate word parser exposes `$( … )` and
  backquotes inside words. Whether nodes carry source positions is to verify; the §4.4 matching
  text can also be rebuilt from the words joined by single spaces. Effort 4: an adapter plus
  tests. Dependency 4: pure Rust, MIT; its own dependencies (from memory: a PEG parser generator and
  a few small crates) are to verify with `cargo tree`. Maturity 3: active upstream but pre-1.0, so
  API changes between minor versions are expected.
- **B.** Fidelity 2: bash's grammar is irregular (here-documents, nested quoting inside `$( … )`
  inside double quotes, `case` patterns, backquote escaping), and a new parser carries a high
  differential risk until fuzzed against bash. Fit 5: designed for the engine's needs. Effort 1:
  the largest build and the longest maintenance. Dependency 5: none. Maturity 2: unproven code.
- **C.** Fidelity 3: a widely used grammar with known gaps in edge cases (here-documents, some
  `case` forms; to verify), and error recovery that always yields a tree, so the adapter must reject
  every tree with an ERROR or MISSING node. Fit 4: byte ranges on every node make §4.4 simple; the
  concrete tree is walked by node kind. Effort 4. Dependency 2: compiles C code through `cc` on all
  three CI platforms, links an FFI runtime (its `unsafe` lives in the dependency), and the
  grammar crate must match the runtime's ABI version. Maturity 4: tree-sitter is broadly used
  (OpenAI's Codex CLI uses it for its shell-command safety analysis, per the analyst's knowledge;
  C001-R-003 left reading that code as a follow-up).
- **D.** Fidelity 1: it recognises none of the nested constructs, so a deny rule that matches a
  subcommand inside a subshell or substitution yields the ask outcome instead of a denial, which
  breaks C001-REQ-0728 (Must). Fit 2. Effort 5. Dependency 5. Maturity 4.
- **E.** Fidelity 2: a POSIX parser rejects bash-only forms that §4.1 requires, such as process
  substitution `<( … )` and `|&`. Fit 3: its lexer API is built for an interactive shell and is
  asynchronous (to verify). Effort 3. Dependency 1: a GPL licence is on the forbidden list. Maturity 3.

Arithmetic (weights 0.30, 0.20, 0.15, 0.20, 0.15): A = 1.20 + 0.80 + 0.60 + 0.80 + 0.45 = 3.85;
B = 0.60 + 1.00 + 0.15 + 1.00 + 0.30 = 3.05; C = 0.90 + 0.80 + 0.60 + 0.40 + 0.60 = 3.30;
D = 0.30 + 0.40 + 0.75 + 1.00 + 0.60 = 3.05; E = 0.60 + 0.60 + 0.45 + 0.20 + 0.45 = 2.30.

## Sensitivity

A leads C by 0.55: one point of fidelity (0.30) and two points of dependency weight (0.40), less one
point of maturity (0.15). The ranking flips only if the spike shows `brush-parser` misreading
§4.1 constructs: with fidelity 2, A falls to 3.25, below C (3.30). That is plausible but not
likely, given the crate's purpose; the spike on the §4.1 list and on the acceptance cases of
CAP-07 is therefore the first task of the permission-engine work. B (own parser) leads only if both
libraries fail the spike. No plausible weight change puts D or E first: D fails a Must
requirement and E a forbidden licence.

## Presented
1. A. `brush-parser` behind an internal adapter (recommended) — 3.85
2. C. `tree-sitter-bash` — 3.30
3. B. Own recursive-descent parser — 3.05

## Recommendation

**A. `brush-parser` behind an internal adapter**: the parser of a bash-compatible shell gives the
lowest parser-differential risk at the cost of one pure-Rust, permissive, pre-1.0 dependency. The
adapter keeps the choice reversible (Principle 6): the engine works on its own command model
(simple commands with assignments, words as written, redirections, nesting), so switching to C or B
changes one module. No near tie: the margin to C is 0.55.

## Rejected
- D. Splitters only — breaks C001-REQ-0728 (Must): deny rules would not match subcommands inside
  subshells, substitutions or loop bodies.
- E. `yash-syntax` — GPL licence (forbidden list, to verify) and a POSIX grammar that rejects
  constructs required by C001-IF-011 §4.1.
