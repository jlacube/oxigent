---
id: "C001-ADR-006"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-006 — Glob and grep libraries

## Context and problem
Three features walk the file system or match path patterns:

- the Glob tool (C001-IF-012 §7);
- the Grep tool (C001-IF-012 §8): ripgrep syntax, type table and ignore sources, in-process
  with no `rg` executable (C001-REQ-0451);
- the gitignore-style Read and Edit rule patterns of the permission engine (C001-IF-011 §3), with
  the prefixes, directory patterns and the case rule of C001-IF-011 §6.

Without a decision, an implementer could match permission patterns with different semantics from
the Grep `glob` filter, or pick a search crate whose results differ from ripgrep in edge cases.
Both would break parity (C001-CON-03) and the security reading of the rules (architecture.md §6.1,
asset "User files outside the project").

## Considered options
Options analysis: [OA-012](OA-012-glob-and-grep.md) (C001-OA-012), five candidates.

- **A. ripgrep library family, permission patterns translated onto `globset`** (4.45,
  recommended).
- **B. ripgrep library family, permission patterns through `ignore::gitignore`** (4.30):
  gitignore semantics wholesale in the permission engine, including negation and directory-only
  rules that C001-IF-011 §2 does not define; root assertions need guards.
- **C. Lean search on `ignore` + `globset` + `regex` with an own search loop** (3.25): fewer
  crates, own search code, edge-case differences from ripgrep.
- Rejected: `wax` with ripgrep for Grep (3.10; two glob dialects) and running the `rg` executable
  (2.55; violates C001-REQ-0451 and C001-CON-01).

## Decision outcome
- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-search-01, Round 3 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "ripgrep crates + globset rules (Recommended)"

Chosen: **A**. The crates are `ignore`, `globset`, `grep-regex`, `grep-searcher` and
`grep-matcher`. They give ripgrep's exact semantics in-process, which C001-IF-012 §8 names. The
permission engine uses the same `globset` crate through a small translator, so Read and Edit
rules keep exactly the grammar that C001-IF-011 defines.

Configuration fixed by this decision:

1. **Placement.** `ignore`, `globset` and the `grep-*` crates are dependencies of `oxigent-tools`
   (C001-COMP-011). `globset` is also a dependency of `oxigent-core` (C001-COMP-005). This follows
   the dependency direction of C001-CON-13, and no type of these crates appears in a public
   signature (C001-CON-12). `grep-printer` is not used.
2. **Glob tool.**
   - The walker is built with the standard filters off (no ignore files, hidden entries
     included) and link following off.
   - The pattern is compiled with `literal_separator(true)` and `backslash_escape(true)`, set
     explicitly on every OS. It is matched against the path relative to the search root, written
     with `/` separators.
   - Results are sorted by modification time, then by path, and capped at 100.
3. **Grep tool.**
   - **Ignore sources.** Exactly the three sources of C001-IF-012 §8: `.gitignore` files
     (parents included), `.git/info/exclude` and the global git excludes. `.ignore` and
     `.rgignore` files are not read. Hidden entries are searched, and `.git` directories are
     skipped by an entry filter. Links are not followed.
   - **Outside a repository.** `require_git(false)`, so `.gitignore` rules apply outside a git
     repository too, as C001-REQ-0449 states. ripgrep's default applies them only inside a
     repository; the parity notes record this difference.
   - **Filters.** The `type` filter comes from the default type table: an unknown name fails
     when the types are built, and gives ERR-TOOL-002 before any search (C001-REQ-0454). The
     `glob` filter uses ripgrep's override semantics.
   - **Matcher.** Case-insensitive mode follows `-i`. Multi-line mode sets both multi-line
     matching and `.` matching a newline (C001-REQ-0446). Otherwise the line terminator is `\n`,
     as in ripgrep.
   - **Searcher.** Line numbers, before and after context, ripgrep's binary detection (stop at a
     NUL byte), and memory maps never (`MmapChoice::auto` is an `unsafe fn`, which C001-CON-16
     excludes).
   - **Output.** An own `Sink` writes the three output modes of C001-IF-012 §8.
4. **Execution.** Both tools run the walk and the search in `tokio::task::spawn_blocking`.
   Between files, and in the `Sink`, they check the call's cancellation, so an interrupt ends the
   search promptly (C001-REQ-0311). The walk is sequential in CHG-001. A parallel walk can come
   later, behind the C001-NFR-001 benchmark.
5. **Read-deny filtering.** The deny rules of the call's permission context are compiled once
   per call and tested against each result path before it is written (C001-REQ-0747).
6. **Permission patterns (C001-COMP-005).** An own translator turns each C001-IF-011 §3 pattern
   into one `globset` glob:
   - `//p` becomes `/p`, or a drive path on Windows;
   - `/p` and other relative patterns containing `/` are joined to the primary working directory;
   - `~/p` is joined to the home directory;
   - a pattern whose only `/` is trailing, or that has none, becomes `<primary working
     directory>/**/p`.

   The glob options are those of item 2. Candidate paths are written with `/` separators. Under
   the case rule, the pattern text and the path are lower-cased with `str::to_lowercase` before
   compiling and matching; `globset`'s own case-insensitive flag is not used. A path matches when
   it, or one of its ancestors, matches in either form of C001-IF-011 §8. The rules of each layer
   and behavior are compiled into one `GlobSet`, and rebuilt at the reload at turn start
   (C001-REQ-0834).

## Consequences
- **Good:** Grep behaves as ripgrep does, the type table and ignore handling come from the
  reference implementation, and the permission engine and the Grep `glob` filter share one glob
  engine. The search crates come from one repository and one maintainer, with a long track
  record.
- **Bad:** about 20 transitive crates. `encoding_rs` adds build time, and its licence expression
  includes BSD-3-Clause, which the `cargo deny` allow list must name; BSD-3-Clause is permissive
  and not forbidden. The translator and the `Sink` are own code and need property tests and
  golden tests. Parity difference: `.gitignore` is honoured outside git repositories (item 3).
- **Components:** C001-COMP-011 (Glob, Grep), C001-COMP-005 (rule patterns).
- **Constraints:** C001-CON-01 (in-process, kept), C001-CON-12 and C001-CON-13 (kept),
  C001-CON-16 (no `unsafe`; memory maps excluded).
- **Tests the test plan needs:**
  - a property test that `Read(//home/u/.ssh/**)` matches the paths below the directory and not
    the directory itself (C001-IF-011 §3);
  - a property test that the translator never panics on any rule or path;
  - golden outputs of the three modes against `rg` on a fixture tree, run in the opt-in oracle
    job;
  - the unknown-type scenarios C001-TS-04508 and C001-TS-04509 (C001-REQ-0454).
- **Follow-up actions, to verify before the first search task closes** (no web access in this
  session; facts from C001-R-003 §G):
  - `cargo deny check licenses advisories bans` for the five crates and their subtree, with
    BSD-3-Clause allowed for `encoding_rs` (C001-NFR-005);
  - `rust-version` at or below the C001-NFR-010 toolchain. `ignore` 0.4.35 states 1.88, below
    the 1.89 floor of C001-CON-17;
  - a count of `unsafe` in the subtree with a geiger-style tool, for the dependency review;
  - in the pinned versions, the behaviour of `TypesBuilder` for an unknown type and of
    `require_git(false)`.
