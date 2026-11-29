---
id: "C001-OA-010"
artifact: plan/option-analysis
change: "CHG-001"
phase: 20-plan
status: draft
---
# OA-010 — JSON Schema validator

## Problem

The tool framework (C001-COMP-004) must compile the input schema of every custom tool when the
options are validated, and reject a schema that does not compile under its dialect with
ERR-CFG-009 (C001-REQ-0303). It must also validate the input of every tool call, and every input
that the permission callback changed, before the handler runs (C001-REQ-0304, C001-REQ-0751).
The dialect rules are fixed in C001-IF-012 §2: 2020-12 when `$schema` is absent or names
2020-12, draft-07 when it names draft-07, any other `$schema` rejected, unknown keywords
ignored, `format` read as an annotation only. C001-REQ-0304 covers built-in tools too; their input
schemas are C001-IF-013. The same capability is needed in tests: C001-NFR-011 validates every CLI
output record against C001-IF-005 and C001-IF-006, whose schema files reference
`message.schema.json` through relative `$ref` values under the `$id` base
`https://schemas.oxigent.invalid/v1/`.

Binding constraints:

- C001-NFR-006 and C001-CON-05: no network call that the user did not initiate, so a `$ref` in a
  developer's schema must never trigger a fetch.
- C001-NFR-004: no OpenSSL or native-tls crate in the graph, for any feature.
- C001-NFR-009 and Principle 5: a malformed, model-produced input gives an error tool result
  (ERR-TOOL-002), never a panic.
- C001-NFR-001: at most 5 ms p95 of SDK overhead per agent step, so schemas are compiled once and
  validation stays cheap.
- C001-CON-12: no validator type in a public signature. `Error::InvalidInputSchema` carries the
  reason as a `String` (C001-IF-001 §13).
- C001-NFR-005, the forbidden licences of the constitution, and Principle 7.

Out of scope: generating schemas from Rust types, the typed deserialisation of built-in tool
inputs after validation, and the Messages API's own tool-input checks (candidate E shows why
these cannot replace local validation).

No web access in this session. Versions, licences and RustSec states below are as last known and
are listed for verification in C001-ADR-004.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Dialect conformance | 30 |
| Offline and bounded by construction | 20 |
| Diagnostic quality | 15 |
| Maintenance and supply-chain health | 20 |
| Low dependency weight and compile time | 15 |

- **Dialect conformance:** compiles and validates 2020-12 and draft-07 as C001-IF-012 §2 states:
  meta-schema check at compile time, explicit choice of dialect, unknown keywords ignored,
  `format` assertions switched off, and `$ref` resolution inside a document and across
  documents registered in memory (needed for the C001-NFR-011 schemas).
- **Offline and bounded by construction:** `$ref` resolution reads no network and no file unless
  the code installs a loader (C001-NFR-006); the crate pulls in no TLS stack (C001-NFR-004);
  `pattern` matching runs in linear time, so model-produced input cannot stall a session
  (C001-NFR-001, C001-NFR-009).
- **Diagnostic quality:** each failure carries an instance path and a message that fit
  `Invalid input for <tool>: <validation error>` (ERR-TOOL-002) and the `<reason>` of
  ERR-CFG-009.
- **Maintenance and supply-chain health:** release activity, number of maintainers, adoption,
  RustSec state, licence against the forbidden list, `unsafe` in the crate.
- **Low dependency weight and compile time:** transitive crates and build time added to
  `oxigent-core` (Principle 7), net of crates that the workspace pulls in anyway (`regex`,
  `url` and `idna`, `serde_json`).

Weights sum to 100 %.

## Candidates

- **A. `jsonschema`**: the most widely used Rust validator (MIT), drafts 4 to 2020-12. Used with
  `default-features = false` (no `resolve-http`, no `resolve-file`), the draft chosen explicitly
  by the C001-IF-012 §2 rule, format validation off, the `regex`-crate engine for `pattern`, and
  a retriever that refuses every URI not registered in memory.
- **B. `boon`**: a compact validator (MIT OR Apache-2.0, to verify), drafts 4 to 2020-12.
  Resources are added to its compiler explicitly, `pattern` uses the `regex` crate, and the
  default loader is replaced by an in-memory one.
- **C. Own subset validator ("do less")**: a validator inside `oxigent-core` for the keywords
  that tool schemas use most (`type`, `properties`, `required`, `additionalProperties`, `items`,
  `enum`, `const`, numeric and length bounds, local `$ref`). Every other keyword is treated as
  unknown.
- **D. `valico`**: an older validator (MIT) that supports draft-07 and earlier drafts only, as
  last known.
- **E. Rely on the Messages API ("defer")**: send tool definitions with the API's strict tool
  mode and skip client-side validation.

## Scores

| Candidate | Dialect conformance | Offline and bounded by construction | Diagnostic quality | Maintenance and supply-chain health | Low dependency weight and compile time | Weighted |
|---|---|---|---|---|---|---|
| A. `jsonschema` | 4 | 4 | 5 | 5 | 2 | 4.05 |
| B. `boon` | 4 | 4 | 4 | 3 | 4 | 3.80 |
| C. Own subset validator | 1 | 5 | 3 | 3 | 5 | 3.10 |
| D. `valico` | 1 | 3 | 3 | 2 | 3 | 2.20 |
| E. Rely on the Messages API | 1 | 5 | 1 | 4 | 5 | 3.00 |

Weighted = Σ score × weight (weights as fractions 0.30, 0.20, 0.15, 0.20, 0.15):

- A = 1.20 + 0.80 + 0.75 + 1.00 + 0.30 = 4.05
- B = 1.20 + 0.80 + 0.60 + 0.60 + 0.60 = 3.80
- C = 0.30 + 1.00 + 0.45 + 0.60 + 0.75 = 3.10
- D = 0.30 + 0.60 + 0.45 + 0.40 + 0.45 = 2.20
- E = 0.30 + 1.00 + 0.15 + 0.80 + 0.75 = 3.00

Justifications:

- **A.**
  - Conformance 4: both dialects, meta-schema validation when the validator is built, explicit
    draft builders, unknown keywords ignored, and in-memory resources for the cross-file `$ref`
    of C001-NFR-011. Minus 1 because the `regex` engine chosen for the next criterion rejects
    ECMA-262 look-around and backreferences in `pattern`, so such a schema fails with
    ERR-CFG-009.
  - Offline 4: safe once configured. The default features would add HTTP resolution through
    `reqwest`, so a `$ref` could trigger a fetch (C001-NFR-006) and its TLS backend must be
    checked (C001-NFR-004). They would also add file resolution. A CI check on the resolved
    features keeps the configuration in place.
  - Diagnostics 5: every error carries an instance path, a schema path and a message, and all
    errors can be iterated.
  - Maintenance 5: frequent releases, wide adoption, permissive licence. RustSec state not
    checked in this session.
  - Weight 2: the largest dependency tree of the library candidates, even without default
    features (URI, number, regex, e-mail and IDNA support crates). Part of it is shared with
    crates the workspace needs anyway.
- **B.**
  - Conformance 4: both dialects; it states full results on the JSON-Schema-Test-Suite (to
    verify). Same `regex` limitation as A.
  - Offline 4: no HTTP loader built in. The default loader for `file:` URLs (to verify) must
    be replaced by an in-memory one.
  - Diagnostics 4: the standard output formats with keyword and instance locations. Messages
    are terser than A's (a judgement, to check on samples).
  - Maintenance 3: one maintainer, lower adoption and a slower release cadence. This
    bus-factor risk sits in the input path of every tool call.
  - Weight 4: a small tree (`regex`, `url`, `serde_json` and a few helpers).
- **C.**
  - Conformance 1: it cannot compile a schema "under its dialect" (C001-REQ-0303). Keywords it
    does not know, such as `oneOf`, `if`/`then` or `$dynamicRef`, would be ignored, so an input
    that fails its schema would reach the handler (C001-REQ-0304, a Must).
  - Offline 5: nothing is resolved beyond local `$ref`.
  - Diagnostics 3: own messages, tailored but not checked against a test suite.
  - Maintenance 3: no supply-chain risk, but every conformance bug belongs to the project.
  - Weight 5: no dependency.
- **D.**
  - Conformance 1: no 2020-12 (C001-REQ-0303, a Must).
  - Offline 3: remote-resolution behaviour not verified.
  - Diagnostics 3: messages with paths, but fewer details than A.
  - Maintenance 2: low release activity as last known (to verify).
  - Weight 3: a medium tree.
- **E.**
  - Conformance 1: strict tool mode accepts a subset of JSON Schema and constrains only what the
    model generates. Inputs changed by the permission callback (C001-REQ-0751) are never seen by
    the API, and C001-REQ-0303 needs local compilation when the options are validated.
  - Offline 5: nothing runs locally.
  - Diagnostics 1: no client-side diagnostic; an invalid changed input would reach the handler.
  - Maintenance 4: no crate, but the behaviour depends on an API feature and on model support.
  - Weight 5: no dependency.

## Sensitivity

- **A vs B (top two, gap 0.25).** A leads on diagnostics (+1 × 0.15) and maintenance
  (+2 × 0.20) and trails on dependency weight (−2 × 0.15). Moving x points of weight from
  maintenance to dependency weight changes the gap by −0.04 per point, so B overtakes A above
  x ≈ 6.3 (maintenance about 13 %, dependency weight about 21 %). That is plausible only if P-01
  ranks Principle 7 above supply-chain health. I judge it less plausible because the validator
  runs on every tool call and the constitution forbids crates that RustSec flags as unmaintained.
- **Score risk.** The ranking rests on B's maintenance score. If the check shows B with active
  releases and more than one maintainer (4), B reaches 4.00, within 0.10 of A (a near tie). With
  5, B leads at 4.20. The maintenance check of `boon` is therefore the deciding verification
  item.
- **Pattern engine.** If A keeps its default backtracking engine for `pattern` (conformance 5,
  offline 3), A = 1.50 + 0.60 + 0.75 + 1.00 + 0.30 = 4.15. The ranking does not change, and the
  linear-time engine is kept for C001-NFR-001.
- No weights were changed after scoring.

## Presented

1. **A. `jsonschema`**: 4.05 (recommended)
2. **B. `boon`**: 3.80

## Recommendation

**A. `jsonschema`** (4.05): full 2020-12 and draft-07 support, the best diagnostics for
ERR-TOOL-002 and ERR-CFG-009, and the healthiest maintenance, provided that it is built without
default features and with an in-memory-only retriever, so that no `$ref` can reach the network or
the file system. The lead over B (0.25) is above the near-tie threshold, but it depends on the
maintenance check of `boon` (see Sensitivity).

## Rejected

- **C. Own subset validator**: violates C001-REQ-0303 and C001-REQ-0304 (Musts). Unknown keywords
  would let inputs that fail their schema through.
- **D. `valico`**: no JSON Schema 2020-12 (C001-REQ-0303, a Must), and low release activity.
- **E. Rely on the Messages API**: violates C001-REQ-0751 (changed inputs are never seen by the
  API) and C001-REQ-0303 (no local compilation).
