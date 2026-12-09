---
id: "C001-OA-013"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-013 — CLI argument parser

## Problem

The CLI app (C001-COMP-015) parses the command line of C001-IF-004 "Synopsis": the optional
`PROMPT` and 13 options. Each option has a long form, and most have a short form (`-o`, `-m`,
`-C`, `-c`, `-r`, `-i`, `-h`, `-V`). The contract adds these rules:

- two repeatable rule flags, each value parsed with `PermissionRule::from_str`;
- case-sensitive values;
- `--max-turns` of at least 1;
- `--continue` and `--resume` exclude each other;
- `bypassPermissions` needs `--allow-bypass-permissions`;
- every usage check runs before any SDK call (C001-REQ-1235, C001-REQ-1223).

Exit code 2 and the messages ERR-CLI-001 ("clap-style usage message"), ERR-CLI-002 and
ERR-CLI-005 apply to usage errors. `-h` and `-V` exit 0, and `-V` prints `oxigent <version>`.
Every value written to standard error is escaped: control and bidirectional characters become
`\u{…}`, and a line feed is kept only where the layout starts a line (C001-REQ-1242). A usage
error that names the user's argument is therefore escaped value by value.

The parser is a dependency of the cli crate only. SDK users never build it (C001-NFR-013), so
Principle 7 weighs on the app's build and audit surface, not on the libraries. C001-DEC-010 keeps
the flag set small now, and every other RC-44 flag is planned for a later CLI-app change.

Binding constraints: C001-NFR-005, the forbidden licences, C001-NFR-010 (MSRV), C001-NFR-015
(Windows arguments that are not valid UTF-8 arrive as `OsString`), C001-CON-16 (no `unsafe` in
the cli crate).

Out of scope: terminal input, signals, prompts and the reading of piped input (C001-IF-004
"Terminal input", "Signals").

No web access in this session. Versions, licences and RustSec states are as last known and are
listed for verification in C001-ADR-007.

## Criteria

| Criterion | Weight (%) |
|---|---|
| C001-IF-004 contract fit | 30 |
| Low dependency weight and compile time | 20 |
| Maintenance and supply-chain health | 20 |
| Low implementation and test effort | 15 |
| Extensibility for later RC-44 flags | 15 |

- **C001-IF-004 contract fit:** how directly the parser expresses the flag set, the value rules,
  the exclusions and the exit codes. Usage messages must follow errors.md, with the user's values
  escaped one by one (C001-REQ-1242), and no parser text may reach standard error unescaped.
- **Low dependency weight and compile time:** crates and build time added to the cli crate,
  proc-macro crates included (Principle 7).
- **Maintenance and supply-chain health:** maintainers, adoption, release activity, RustSec,
  licence, `unsafe` in the crate.
- **Low implementation and test effort:** own code for the flag table, validation, help text and
  messages.
- **Extensibility for later RC-44 flags:** the cost of adding many flags, subcommands,
  environment fallbacks or shell completions in the later CLI-app change.

Weights sum to 100 %.

## Candidates

- **A. `clap` 4 with derive**: the de facto standard (MIT OR Apache-2.0). Default features are
  trimmed (no colour, no suggestions). `try_parse` is used, and usage errors are re-rendered from
  the error kind and its context, so that values can be escaped.
- **B. `bpaf`**: a combinator parser (MIT OR Apache-2.0) with an optional derive, used here
  without the derive.
- **C. `lexopt`**: a minimal argument lexer (MIT) with no dependencies. The app writes the flag
  table, validation, help text and messages itself.
- **D. `argh`**: Google's small derive-based parser (BSD-3-Clause), which follows the Fuchsia
  command-line conventions.
- **E. Own parser on `std::env::args_os` ("do less")**: no crate at all.

## Scores

| Candidate | C001-IF-004 contract fit | Low dependency weight and compile time | Maintenance and supply-chain health | Low implementation and test effort | Extensibility for later RC-44 flags | Weighted |
|---|---|---|---|---|---|---|
| A. `clap` 4 with derive | 4 | 2 | 5 | 4 | 5 | 3.95 |
| B. `bpaf` | 4 | 4 | 3 | 3 | 4 | 3.65 |
| C. `lexopt` | 5 | 5 | 4 | 3 | 3 | 4.20 |
| D. `argh` | 3 | 4 | 4 | 4 | 2 | 3.40 |
| E. Own parser on `std::env::args_os` | 5 | 5 | 4 | 2 | 2 | 3.90 |

Weighted = Σ score × weight (weights as fractions 0.30, 0.20, 0.20, 0.15, 0.15):

- A = 1.20 + 0.40 + 1.00 + 0.60 + 0.75 = 3.95
- B = 1.20 + 0.80 + 0.60 + 0.45 + 0.60 = 3.65
- C = 1.50 + 1.00 + 0.80 + 0.45 + 0.45 = 4.20
- D = 0.90 + 0.80 + 0.80 + 0.60 + 0.30 = 3.40
- E = 1.50 + 1.00 + 0.80 + 0.30 + 0.30 = 3.90

Justifications:

- **A.**
  - Fit 4: every rule of C001-IF-004 can be expressed: short forms, `ArgAction::Append`, a
    ranged integer parser, `conflicts_with`, `requires_if`, case-sensitive possible values, and
    a version text of `oxigent <version>`. Its exit code 2 for usage errors matches. Minus 1: its
    rendered error text mixes fixed text with the user's values, so a line feed inside a value
    cannot be told from a layout line feed. C001-REQ-1242 therefore needs the message rebuilt
    from the error kind and context.
  - Weight 2: `clap_builder`, `clap_lex`, `anstyle` and the proc-macro `clap_derive`. `syn` is in
    the graph already through `serde` and `thiserror` derives. This is the largest build cost of
    the candidates.
  - Maintenance 5: very active, several maintainers, ubiquitous. `unsafe` to check.
  - Effort 4: a derive struct, plus the error re-rendering.
  - Extensibility 5: subcommands, environment fallbacks and completions are ready for RC-44.
- **B.**
  - Fit 4: failures are returned rather than printed, so messages and exit codes stay with the
    app (to verify in the pinned version).
  - Weight 4: no dependencies without the derive (to verify).
  - Maintenance 3: one main maintainer and smaller adoption.
  - Effort 3: the combinator API is less familiar, and its documentation is dense.
  - Extensibility 4: subcommands and environment fallbacks are supported.
- **C.**
  - Fit 5: the app produces every message and exit code itself, so the ERR-CLI texts, the
    clap-style layout of ERR-CLI-001 and per-value escaping are exact. The lexer handles
    `OsString` values, `-Cdir`, `--flag=value`, grouped short flags and `--`.
  - Weight 5: one small crate with no dependencies.
  - Maintenance 4: one maintainer, but a small, stable surface with few releases by design
    (RustSec to verify).
  - Effort 3: an own flag table, validation and help text, about 200 to 300 lines with tests.
  - Extensibility 3: subcommands and long flag lists remain manual work.
- **D.**
  - Fit 3: under the Fuchsia conventions there is no `--flag=value` form and no grouping of
    short flags (to verify). The version flag is manual, and its early-exit output must be
    re-rendered for escaping.
  - Weight 4: small, with a proc-macro.
  - Maintenance 4: maintained by Google; BSD-3-Clause is permissive.
  - Effort 4: a derive struct.
  - Extensibility 2: the conventions restrict later flag styles.
- **E.**
  - Fit 5: full control, as C.
  - Weight 5: no crate.
  - Maintenance 4: no supply chain, but every lexing edge case is the project's: `--`, grouped
    short flags, `-Cdir`, `--x=y`, and arguments that are not valid UTF-8.
  - Effort 2: the lexer as well as everything C needs.
  - Extensibility 2: as C, with more own code.

## Sensitivity

- **C vs A (top two, gap 0.25).** C leads on fit (+1 × 0.30) and dependency weight (+3 × 0.20).
  A leads on maintenance (+1 × 0.20), effort (+1 × 0.15) and extensibility (+2 × 0.15). Moving x
  points of weight from dependency weight to extensibility changes the gap by −0.05 per point, so
  A overtakes C above x = 5 (dependency weight 15 %, extensibility 20 %).

  This is plausible in two cases. The later CLI-app change may be expected soon and large (many
  RC-44 flags, subcommands). Or P-01 may weigh a cli-only dependency lightly, because SDK users
  never build it. For example, with dependency weight at 10 % and extensibility at 25 %,
  A = 4.25 and C = 4.00.
- **C vs E (gap 0.30).** E trails only on effort and extensibility. A tested lexer of one small
  file is worth more than owning the edge cases.
- No weights were changed after scoring.

## Presented

1. **C. `lexopt`**: 4.20 (recommended)
2. **A. `clap` 4 with derive**: 3.95

## Recommendation

**C. `lexopt`** (4.20): it fits C001-IF-004 exactly, because every usage message, exit code and
escape is the app's own code, and it adds the least to the build. It is also reversible
(Principle 6): the parse step returns an own `CliArgs` value, so moving to `clap` when RC-44
grows replaces one module and keeps the contract tests. The lead (0.25) is above the near-tie
threshold, but it depends on how P-01 weighs a cli-only dependency against later growth (see
Sensitivity).

## Rejected

- **B. `bpaf`**: no gain in fit over C, a smaller community than A, and an unfamiliar API.
- **D. `argh`**: the Fuchsia conventions drop forms users expect (`--flag=value`), and it is the
  weakest for later flags.
- **E. Own parser on `std::env::args_os`**: the same control as C, but with lexing edge cases
  that `lexopt` already handles and tests.
