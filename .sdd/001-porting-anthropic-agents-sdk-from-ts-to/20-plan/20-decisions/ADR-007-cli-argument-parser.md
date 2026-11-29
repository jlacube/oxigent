---
id: "C001-ADR-007"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-007 — CLI argument parser

## Context and problem
The `oxigent` binary (C001-COMP-015) parses the flag set of C001-IF-004, which C001-DEC-010
fixed: the optional `PROMPT` and 13 options. The contract requires:

- value rules: case-sensitive values, `--max-turns` of at least 1, and rule values parsed with
  `PermissionRule::from_str`;
- exclusions: `--continue` with `--resume`, and `bypassPermissions` without
  `--allow-bypass-permissions`;
- usage errors with exit code 2 and the texts of ERR-CLI-001, ERR-CLI-002 and ERR-CLI-005, raised
  before any SDK call (C001-REQ-1235, C001-REQ-1223);
- exit 0 for `-h` and `-V`;
- every value written to standard error escaped, with line feeds kept only at layout breaks
  (C001-REQ-1242).

Without a decision, a parser that prints its own error text would write the user's raw argument
values to standard error, against C001-REQ-1242, and would choose the exit codes itself.

## Considered options
Options analysis: [OA-013](OA-013-cli-argument-parser.md) (C001-OA-013), five candidates.

- **C. `lexopt`** (4.20, recommended): exact contract fit and no dependencies; help text,
  validation and messages are own code; weaker for many later flags.
- **A. `clap` 4 with derive** (3.95): the standard, very well maintained and ready for RC-44
  growth; the heaviest build; its error text must be rebuilt to escape values.
- Rejected: `bpaf` (3.65), `argh` (3.40; Fuchsia conventions) and an own parser on
  `std::env::args_os` (3.90; owns lexing edge cases that `lexopt` already handles).

## Decision outcome
- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-cliparser-01, Round 3 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "lexopt (Recommended)"

Chosen: **C. `lexopt`**. With it, every usage message, exit code and escape in C001-IF-004 is the
app's own code, so C001-REQ-1242 and errors.md are met exactly, and the cli crate gains one small
crate with no dependencies. The decision is reversible (Principle 6): the parse step is one module
that returns an own `CliArgs` value, so the later CLI-app change can move to `clap` without
touching the rest of the app or its contract tests.

Rules fixed by this decision:

1. **Placement.** A dependency of the cli crate only (C001-NFR-013 unaffected).
2. **Parse step.** A pure function from the `OsString` arguments to `Result<CliArgs, UsageError>`:
   - no I/O and no SDK call;
   - `UsageError` holds the ERR-CLI code and the offending values as data;
   - rule values are parsed with `PermissionRule::from_str` inside this step;
   - the checks on standard input that also give exit code 2 (ERR-CLI-005: `-i`, or a missing or
     blank prompt, while standard input is not a terminal) run right after this step and before
     any SDK call.
3. **Messages.**
   - ERR-CLI-001 uses clap's layout: `error: <what>`, then the usage line, then
     `For more information, try '--help'.`;
   - the user's values are inserted through the C001-IF-004 escape function, and the fixed texts
     are written as they are;
   - exit code 2 for every usage error, 0 for `-h` and `-V`;
   - help goes to standard output, and `-V` prints `oxigent <version>`.
4. **Help text.** Written by hand from C001-IF-004 "Synopsis". A test compares the `--help`
   output with the synopsis lines, so the two cannot drift apart.

## Consequences
- **Good:** the usage-error output is exact and escaped per value, the build gains one small
  crate with no dependencies, and argument handling is a pure function that is easy to
  property-test (C001-NFR-009 style).
- **Bad:** the help text and the validation are own code, about 200 to 300 lines with tests.
  Adding subcommands or many flags in the later CLI-app change costs more than with `clap`; that
  change should reconsider this ADR, which then becomes `superseded` if it moves.
- **Components:** C001-COMP-015.
- **Constraints:** C001-CON-16 (no `unsafe` in the cli crate; check that `lexopt` itself contains
  none), C001-CON-13 (dependency direction unchanged).
- **Follow-up actions, to verify before the CLI task closes** (no web access in this session):
  - `cargo deny check licenses advisories` (MIT, no RustSec advisory, C001-NFR-005);
  - `rust-version` at or below the C001-NFR-010 toolchain;
  - grouped short flags, `-Cdir`, `--flag=value` and `--` in the pinned version;
  - a Windows test with an argument that is not valid UTF-8 (C001-NFR-015).
