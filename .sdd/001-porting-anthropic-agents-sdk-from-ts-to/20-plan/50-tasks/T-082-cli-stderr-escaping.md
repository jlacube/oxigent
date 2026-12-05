---
id: "C001-T-082"
title: "Escape untrusted text written to standard error"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-06"
status: done
depends_on: [C001-T-078]
implements: [C001-REQ-1242]
satisfies_ac: []
verified_by: [C001-TC-084]
components: [C001-COMP-015]
risk_refs: []
estimate: S
report: { commit: 6a9379a, completed_at: 2026-12-05, notes: "src/escape.rs escape() over the IF-004 classes as \\u{hex} and StderrText (fixed &'static texts and escaped values only); main.rs write_err(&StderrText) is the only stderr writer; usage errors and SDK errors switched; tests/escape.rs 8 unit/property tests and cli_escape.rs usage-error case pass on 3 platforms (CI 47507427879); red: escape tests could not build without src/escape.rs, cli_escape saw a raw ESC on stderr" }
---

# C001-T-082 — Escape untrusted text written to standard error

## Intent

Escape control and bidirectional characters as visible `\u{<hex>}` sequences in every value the app
writes to standard error (tool input, paths, key names, rule texts, error values), only the app's
fixed texts excepted, keeping line feeds only at layout breaks.

- **Interfaces:** C001-IF-004 "Escaping of untrusted text".
- **Verification split:** this task owns the module-level part of C001-TC-084 (unit and property tests of the escape function and the wrapper type in `crates/oxigent-cli/tests/escape.rs`). The binary-level scenarios of C001-REQ-1242 need prompts and reporting built later; their tasks write them in `crates/oxigent-it/tests/cli_escape.rs`: C001-TS-1301, C001-TS-1302 and C001-TS-1304 in C001-T-106, C001-TS-1303 in C001-T-086, C001-TS-1320 and C001-TS-1321 in C001-T-087.
- **DoD:** C001-DOD-012 (feeds).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-cli/src/escape.rs` › escape function and a typed "escaped value" wrapper | All stderr writes take escaped values or fixed texts |
| add | `crates/oxigent-cli/tests/escape.rs` › unit and property tests | Character classes of C001-IF-004 |
| add | `crates/oxigent-it/tests/cli_escape.rs` › test file with the usage-error case | Later tasks add the scenarios named above |

## Preconditions

- C001-T-078 done.

## Step outline (no production code)

1. Implement the escape function over the character classes of C001-IF-004.
2. Introduce a wrapper type so the stderr writer accepts only fixed texts or escaped values; switch the usage-error messages of C001-T-078 to it.
3. Property-test that no output contains a raw control or bidirectional character and that the characters next to the escaped ranges (U+00A0, non-ASCII letters, arrows) pass unchanged.
4. Add one binary test: a usage error naming an argument that holds U+001B shows the escape sequence on standard error.

## Verification

- `cargo test -p oxigent-cli escape`
- `cargo test -p oxigent-it --test cli_escape`

## Done when

- [ ] The unit and property tests of the escape function pass on Linux, macOS and Windows
- [ ] The stderr writer accepts only fixed texts or escaped values (compile-time check through the wrapper type)
- [ ] The usage-error binary test passes on the three platforms
- [ ] Progress reported
