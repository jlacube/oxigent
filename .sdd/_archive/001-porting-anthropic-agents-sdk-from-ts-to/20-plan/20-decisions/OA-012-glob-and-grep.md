---
id: "C001-OA-012"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-012 — Glob and grep libraries

## Problem

Three features need file-walking and pattern-matching code. They are decided together because
they share crates.

1. **Glob tool** (C001-COMP-011, C001-IF-012 §7):
   - patterns with `*`, `?`, `[…]`, `**` and `{a,b}`, relative to the search root
     (C001-REQ-0432);
   - no `.gitignore` filtering (C001-REQ-0435), and symbolic links are not followed;
   - results sorted by modification time and capped at 100 (C001-REQ-0433, C001-REQ-0434);
   - files that match a Read deny rule are omitted (C001-REQ-0747).
2. **Grep tool** (C001-COMP-011, C001-IF-012 §8):
   - ripgrep's regex syntax, searched in-process "with the ripgrep libraries", with no `rg`
     executable (C001-REQ-0438, C001-REQ-0451), and the engine's diagnostic for an invalid
     pattern (C001-REQ-0450);
   - multi-line mode, case-insensitive mode, context lines, three output modes and paging
     (C001-REQ-0439 to C001-REQ-0448);
   - `glob` and `type` filters with ripgrep's semantics and its default type table, and an
     unknown type refused before the search (C001-REQ-0443, C001-REQ-0444, C001-REQ-0454);
   - `.gitignore` files, `.git/info/exclude` and the global git excludes file honoured
     (C001-REQ-0449), the `.git` directory skipped, other hidden files searched;
   - Read-deny filtering (C001-REQ-0747).
3. **Read and Edit permission patterns** (C001-COMP-005, C001-IF-011 §3, §6, §8, §9):
   - gitignore-style patterns with the prefixes `//`, `/` and `~/`, where a pattern without `/`
     matches a name at any depth;
   - "Directory patterns": the path or any of its ancestors matches;
   - evaluation on both path forms, under the case rule (`str::to_lowercase` on case-insensitive
     file systems);
   - pattern characters escaped with `\`;
   - no panic (Principle 5), and evaluation of the rules of several layers within the
     C001-NFR-001 budget.

Binding constraints:

- C001-IF-012 §8 names the ripgrep libraries and ripgrep's default type table.
- C001-CON-01: in-process runtime.
- C001-CON-16: no `unsafe` in workspace crates.
- C001-NFR-015: the same behaviour on Linux, macOS and Windows.
- C001-NFR-005, the forbidden licences, and Principle 7.

Out of scope:

- Bash command parsing (architecture.md §6.2, candidate 2);
- how a path is normalised and how the case sensitivity of a path is determined (C001-IF-011
  §6, §8, and architecture.md §6.2, candidate 8);
- the walker's parallelism, which the test plan and benchmark settle.

Crate facts: C001-R-003 §G. These are registry data of 2026-11-28: `ignore` 0.4.35 (MSRV 1.88),
`globset` 0.4.22, `grep-searcher` 0.1.18 and `grep-regex` 0.1.15, all Unlicense OR MIT and
updated 2026-11-22. No `cargo deny` or RustSec run was made; there is no web access in this
session either.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Tool semantics fit | 35 |
| Permission-pattern fit | 15 |
| Maintenance and supply-chain health | 20 |
| Low dependency weight and compile time | 10 |
| Low implementation and test effort | 20 |

- **Tool semantics fit:** how closely C001-IF-012 §7 and §8 are met. This covers ripgrep's
  syntax, diagnostics, type table, `glob` filter and ignore sources, multi-line and context
  output, binary-file handling, and the Glob syntax with braces and no link following.
- **Permission-pattern fit:** how closely C001-IF-011 §3 is met. This covers the prefixes, the
  any-depth rule, directory patterns, the case rule by `str::to_lowercase`, `\` escapes, the same
  semantics on every OS, and no panic on any path.
- **Maintenance and supply-chain health:** maintainers, adoption, release activity, RustSec,
  licences of the whole subtree, `unsafe` in the path.
- **Low dependency weight and compile time:** transitive crates and build time (Principle 7).
- **Low implementation and test effort:** own code for walking, matching, output formatting and
  translation, with its tests.

Weights sum to 100 %.

## Candidates

- **A. ripgrep library family, permission patterns translated onto `globset`.** The crates:
  - `ignore` for walking, the ignore sources, the default type table and the `glob` overrides;
  - `globset` for the Glob tool's matcher, and for Read and Edit rule patterns, which an own
    translator turns into globs;
  - `grep-regex`, `grep-searcher` and `grep-matcher`, with an own `Sink` for the three output
    modes. `grep-printer` is not used.
- **B. ripgrep library family, permission patterns through `ignore::gitignore`.** The tools are
  as in A. Read and Edit rules are compiled into `Gitignore` matchers rooted at `/`, at the home
  directory or at the primary working directory. They inherit gitignore semantics wholesale:
  negation, trailing-slash rules that match directories only, and `matched_path_or_any_parents`.
  B differs from A in the matching semantics of the permission engine, not only in the crate.
- **C. Lean search: `ignore` + `globset` + `regex`, own search loop.** `grep-searcher` and
  `grep-regex` are dropped. Line splitting, context, multi-line matching, binary detection and
  counts are written by the project on `regex::bytes`.
- **D. `wax` for Glob and permission patterns, ripgrep libraries for Grep.** `wax` globs, with
  their own syntax and walker, serve the Glob tool and the rules. Grep works as in A, and its
  `glob` filter still needs ripgrep semantics, so `globset` stays as well.
- **E. Run the `rg` executable.** A system or bundled `rg` serves Grep, `rg --files -g` serves
  Glob, and the output is parsed.

## Scores

| Candidate | Tool semantics fit | Permission-pattern fit | Maintenance and supply-chain health | Low dependency weight and compile time | Low implementation and test effort | Weighted |
|---|---|---|---|---|---|---|
| A. ripgrep family + `globset` translator | 5 | 4 | 5 | 3 | 4 | 4.45 |
| B. ripgrep family + `ignore::gitignore` rules | 5 | 3 | 5 | 3 | 4 | 4.30 |
| C. Lean search, own search loop | 3 | 4 | 4 | 4 | 2 | 3.25 |
| D. `wax` + ripgrep for Grep | 4 | 2 | 3 | 2 | 3 | 3.10 |
| E. `rg` executable | 2 | 1 | 3 | 5 | 3 | 2.55 |

Weighted = Σ score × weight (weights as fractions 0.35, 0.15, 0.20, 0.10, 0.20):

- A = 1.75 + 0.60 + 1.00 + 0.30 + 0.80 = 4.45
- B = 1.75 + 0.45 + 1.00 + 0.30 + 0.80 = 4.30
- C = 1.05 + 0.60 + 0.80 + 0.40 + 0.40 = 3.25
- D = 1.40 + 0.30 + 0.60 + 0.20 + 0.60 = 3.10
- E = 0.70 + 0.15 + 0.60 + 0.50 + 0.60 = 2.55

Justifications:

- **A.**
  - Tool fit 5: the same engine that ripgrep uses. It provides:
    - the type table through `TypesBuilder::add_defaults`, where an unknown name fails when the
      types are built (C001-REQ-0454);
    - ripgrep's `-g` semantics through `OverrideBuilder`;
    - the three ignore sources through the walker's git options;
    - the regex diagnostic through the matcher builder's error (C001-REQ-0450);
    - multi-line search, context lines and ripgrep's binary detection.

    The Glob walker runs with the standard filters off and link following off.
  - Permission fit 4: `globset` with `literal_separator(true)` and `backslash_escape(true)` set
    explicitly, because the defaults differ on Windows. The prefixes, the any-depth rule and the
    ancestor check are own code of about 150 lines, which needs property tests. Lower-casing the
    pattern and the path with `str::to_lowercase` before matching implements the case rule
    exactly.
  - Maintenance 5: one repository, a long-standing maintainer and very wide adoption. The
    licences are Unlicense OR MIT, except `encoding_rs` (pulled in by `grep-searcher`), whose
    `BSD-3-Clause` part must be allowed in `cargo deny`. `unsafe` sits in vetted crates
    (`memchr`, the `crossbeam` parts of the parallel walker). The `memmap2` path is reachable only
    through `MmapChoice::auto`, an `unsafe fn`, which C001-CON-16 already keeps out.
  - Weight 3: about 20 crates, among them `encoding_rs`, which has a noticeable build time.
    `regex-automata` and `memchr` are shared with other crates of the workspace.
  - Effort 4: an own `Sink` for `<path>:<line>:<text>`, the `-` context lines and the `--`
    separators, sorting by modification time, paging, and the translator.
- **B.**
  - Tool fit 5: as A.
  - Permission fit 3, for three reasons:
    - each matcher needs a root, and the API asserts that a path lies under it (to verify), so
      every call needs a guard to avoid a panic;
    - negation (`!`) and directory-only trailing-slash rules come in with the gitignore
      semantics, but the rule grammar of C001-IF-011 §2 does not define them;
    - its case-insensitive flag uses regex case folding, not `str::to_lowercase`, so the path
      must be lower-cased first anyway.
  - Maintenance 5, weight 3 and effort 4: as A. The translation code is smaller, but the root
    handling and the guards take its place.
- **C.**
  - Tool fit 3: the type table and the ignore sources are kept, but matching differs from
    ripgrep in edge cases. Examples: a `\n` in a pattern outside multi-line mode, which ripgrep
    refuses; CRLF line ends; line numbers of multi-line matches; files with a UTF-16 BOM, which
    `grep-searcher` transcodes.
  - Permission fit 4: as A.
  - Maintenance 4: fewer third-party crates, but the search code becomes the project's.
  - Weight 4: no `grep-*`, `encoding_rs` or `memmap2`.
  - Effort 2: context groups, multi-line matching, binary detection and streaming of large files
    are substantial code.
- **D.**
  - Tool fit 4: the syntax is covered, but `wax` accepts more (repetitions, its own flags) and
    reports errors differently.
  - Permission fit 2: no gitignore semantics, so the any-depth rule and directory patterns are
    own code, on a second glob dialect beside `globset`.
  - Maintenance 3: pre-1.0 with one maintainer; release activity to verify.
  - Weight 2: `wax` and its parser crates, on top of the full ripgrep set.
  - Effort 3: two glob engines to test.
- **E.**
  - Tool fit 2: ripgrep's semantics exactly, but out of process. This violates C001-REQ-0451 and
    C001-CON-01 for a system binary, and C001-IF-012 §8 ("in-process") for a bundled one. Output
    must be parsed.
  - Permission fit 1: no help for the permission engine.
  - Maintenance 3: binaries per platform, their versions and their provenance.
  - Weight 5: no crate.
  - Effort 3: process handling, quoting on Windows and output parsing.

## Sensitivity

- **A vs B (top two, gap 0.15).** They differ only on permission fit (+1 × 0.15 for A). B ties A
  only if `ignore::gitignore` fits the rules as well as the translator. That needs three things
  at once: no assertion on paths outside the root, negation and directory-only rules added to the
  rule grammar of C001-IF-011 §2 (a spec change), and pre-lowering of paths, which also applies to
  A. Not plausible without a revision of the spec.
- **A vs C (gap 1.20).** C overtakes A only if dependency weight outweighs tool fit and effort
  together, for example dependency weight at 50 %. That contradicts the Musts of C001-REQ-0438 to
  C001-REQ-0454 and is not plausible.
- **Score risk.** If verification finds an advisory on `grep-searcher` or one of its
  dependencies (maintenance 3), A = 4.05, still ahead of C (3.25). B's maintenance score moves
  with A's, so the A–B gap is unchanged.
- No weights were changed after scoring.

## Presented

1. **A. ripgrep library family, permission patterns translated onto `globset`**: 4.45
   (recommended)
2. **B. ripgrep library family, permission patterns through `ignore::gitignore`**: 4.30
3. **C. Lean search: `ignore` + `globset` + `regex`, own search loop**: 3.25

## Recommendation

**A** (4.45): it is the only candidate that gives ripgrep's exact search semantics in-process
(C001-IF-012 §8). It also keeps the permission engine's pattern semantics to the grammar the spec
defines, through a small translator onto the same `globset` crate. The lead over B (0.15) is
above the near-tie threshold.

## Rejected

- **D. `wax` + ripgrep for Grep**: two glob dialects in one build, no gitignore semantics for
  the rules, and maintenance to verify.
- **E. `rg` executable**: violates C001-REQ-0451 and C001-CON-01, or, for a bundled binary, the
  in-process rule of C001-IF-012 §8.
