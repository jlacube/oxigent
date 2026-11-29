---
id: "C001-ADR-004"
artifact: plan/adr
change: "CHG-001"
phase: 20-plan
status: accepted
---
# C001-ADR-004 — JSON Schema validator

## Context and problem
C001-COMP-004 compiles each custom tool's input schema when the options are validated
(C001-REQ-0303, ERR-CFG-009). It validates each call input, and each input that the permission
callback changed, before the handler runs (C001-REQ-0304, C001-REQ-0751, ERR-TOOL-002). The
dialect rules are C001-IF-012 §2: 2020-12 by default, draft-07 accepted, any other `$schema`
rejected, unknown keywords ignored, `format` as an annotation only. Tests need the same
capability for C001-NFR-011: the schemas of C001-IF-005 and C001-IF-006 reference
`message.schema.json` through relative `$ref` values.

Without a decision, an implementer could pick a validator whose default features resolve remote
`$ref` values over HTTP. A developer's schema could then make the SDK open a network connection
that no user approved (C001-NFR-006, C001-CON-05), possibly through a TLS stack outside rustls
(C001-NFR-004). A validator without 2020-12 would break C001-REQ-0303.

## Considered options
Options analysis: [OA-010](OA-010-json-schema-validator.md) (C001-OA-010), five candidates.

- **A. `jsonschema`** (4.05, recommended): full 2020-12 and draft-07, the best diagnostics, very
  active; the heaviest dependency tree; safe only without default features.
- **B. `boon`** (3.80): full 2020-12 and draft-07, a small tree; one maintainer.
- Rejected: own subset validator (3.10; violates C001-REQ-0303 and C001-REQ-0304), `valico`
  (2.20; no 2020-12), relying on the Messages API's strict tool mode (3.00; violates
  C001-REQ-0751).

## Decision outcome
- **Status:** accepted
- **Date:** 2026-11-28
- **Decider:** P-01
- **Question:** Q-jsonschema-01, Round 2 of the [20-plan questions log](../questions-log.md)
- **P-01's answer (verbatim):** "jsonschema, no net (Recommended)"

Chosen: **A. `jsonschema`**, configured as below. It meets both dialects of C001-IF-012 §2 and
gives per-error instance paths for ERR-TOOL-002 and ERR-CFG-009. It has the healthiest
maintenance of the candidates, which matters for a crate in the input path of every tool call.
Its weakness, dependency weight, costs build time only. Its other risk, network resolution
through default features, is removed by configuration and checked in CI.

Configuration fixed by this decision:

1. **Placement.** A normal dependency of `oxigent-core` only, used inside C001-COMP-004. No
   validator type appears in a public signature: `Error::InvalidInputSchema { tool, reason }`
   and the error tool result carry the validator's message as a `String` (C001-CON-12,
   C001-IF-001 §13).
2. **Features.** `default-features = false`. Neither `resolve-http` nor `resolve-file` is
   enabled, and no feature that enables `serde_json/arbitrary_precision` is enabled, because
   that feature would change number handling across the workspace.
3. **Dialect.** The SDK reads `$schema` itself by the rule of C001-IF-012 §2 and builds the
   validator with the matching draft explicitly; it never auto-detects. A schema whose top-level
   `type` is not `"object"` is rejected before building. The meta-schema check stays on, so
   "does not compile under its dialect" is the builder's error.
4. **Format.** Format assertions are off for both dialects (draft-07 validators assert formats
   by default in this crate, as last known).
5. **References.** A retriever that knows only the resources registered in memory and refuses
   every other URI. A custom schema with an external `$ref` therefore fails with ERR-CFG-009,
   and no fetch or file read takes place.
6. **Pattern engine.** The `regex`-crate engine for `pattern` and `patternProperties`, so that
   matching runs in linear time on model-produced input. A schema that needs look-around or
   backreferences fails with ERR-CFG-009, and the reason names the pattern.
7. **When it runs.** Custom schemas are compiled once, when the options are validated
   (`query()` or `Client::connect`). The built-in schemas of C001-IF-013 are compiled once per
   process. Every tool input, built-in or custom, goes through the same validation before it is
   deserialised or handed to the handler, so C001-REQ-0304 has a single meaning for every tool.
   Validation is pure CPU work with no I/O and runs inline on the session task.
8. **Tests.** A dev-dependency, with the same features, of the cli crate (C001-NFR-011) and of
   the crates that test their documents against the 50-interfaces schemas. Those schema files are
   registered in memory under their `$id`.

## Consequences
- **Good:** one validation path for built-in and custom tools; precise error text for the model
  and the developer; no network or file access from schemas; the same crate serves C001-NFR-011.
- **Bad:** about a dozen transitive crates are added to `oxigent-core`, and build time grows
  (Principle 7). The cost is partly shared with `regex`, `url` and `idna`, which the workspace
  already needs. Schemas that rely on ECMA-262-only regex features are rejected. This is a parity
  note against the reference, which drops a schema it cannot convert (C001-REQ-0303).
- **Components:** C001-COMP-004 (validation), C001-COMP-014 (maps the build error to
  `Error::InvalidInputSchema`), C001-COMP-015 (C001-NFR-011 tests).
- **Constraints:** C001-CON-12 (kept: the validator stays internal), C001-CON-13 (the dependency
  sits in `oxigent-core`), C001-CON-05 and C001-NFR-006 (kept by item 5).
- **Proposed constraint for a spec revision** (not written here, because the spec is approved):
  "JSON Schema `$ref` resolution is in memory only. No validator performs network or file access."
  The constraint's source is this ADR; it affects C001-COMP-004. C001-IF-012 §2 could also state
  that an external `$ref` fails ERR-CFG-009.
- **Follow-up actions, to verify before the first task closes** (no web access in this session):
  - `cargo deny check licenses advisories bans` with the chosen version: MIT licence, no RustSec
    advisory, and no `openssl`, `openssl-sys` or `native-tls` in the graph (C001-NFR-004,
    C001-NFR-005);
  - `cargo tree -e features -i jsonschema`: neither `reqwest` nor `resolve-file` is reachable
    from `oxigent-core`;
  - the crate's `rust-version` is at or below the C001-NFR-010 toolchain (not below 1.89,
    C001-CON-17);
  - the builder API names for items 3 to 6 in the pinned version (they changed between
    releases);
  - a conformance smoke test over a sample of the JSON-Schema-Test-Suite cases for both
    dialects;
  - the `boon` maintenance state. If it proves active with several maintainers, OA-010 becomes a
    near tie (see its Sensitivity), and a superseding ADR is worth considering.
- **Risk:** feature drift (a later dependency enables a default feature again). Mitigation: the
  `cargo tree` check above runs in CI next to the C001-NFR-004 check.

## Verification outcome (C001-T-003)

Source: C001-T-003 (commits 6f4bc33 and fd159ed), `docs/dependencies.md`, section
"C001-ADR-004". Pinned: `jsonschema` 0.63.2 (MIT, `rust-version` 1.85, no RustSec advisory) with
default features off. Neither `reqwest` nor a resolver feature is reachable, and the meta-schema
check is always on. A 65-case smoke sample from the JSON-Schema-Test-Suite passed under draft-07
and 2020-12. No fallback was applied, so the decision stands.

- **Pinned builder names for items 3 to 6** (`10-strategy.md` §5, row "API or feature names
  differ"; no decision change): `jsonschema::options()` with
  `.with_draft(Draft::Draft7 | Draft::Draft202012)`, `.should_validate_formats(false)`,
  `.with_retriever(<in-memory Retrieve>)` and `.with_pattern_options(PatternOptions::regex())`,
  plus `.with_registry(&registry)` for the resources registered in memory. A pattern with
  look-around or backreferences fails at build time with a message that names the pattern, so the
  §5 pre-check fallback is not needed.
- **`serde_json/float_roundtrip`.** `jsonschema` enables this feature unconditionally, and Cargo
  feature unification turns it on for every `serde_json` user in the workspace. It is not
  `arbitrary_precision`, so item 2 holds. It makes floats survive a JSON text round trip exactly,
  at some cost in parsing speed. `oxigent-protocol` enables it itself for C001-REQ-0118
  (C001-T-006).
- **Licence.** `borrow-or-share` 0.2.4, reached through `referencing` and `fluent-uri`, is licensed
  MIT-0. P-01 allowed MIT-0 on 2026-11-29 (decision 1 of `docs/dependencies.md`; `deny.toml` allow
  list). The §5 licence row, which would have superseded this ADR with `boon`, therefore did not
  apply.
- **`boon`.** One maintainer, last release on 2025-01-07: the near-tie condition of C001-OA-010 is
  not met.
