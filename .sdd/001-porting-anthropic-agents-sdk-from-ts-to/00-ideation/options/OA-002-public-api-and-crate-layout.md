---
id: "C001-OA-002"
artifact: ideation/option-analysis
change: "CHG-001"
phase: 00-ideation
status: draft
---
# OA-002 — Public API shape and crate layout

## Problem

CHG-001 ports the TypeScript Claude Agent SDK (Q-source-01) with parity of capability and a
Rust-native API (Q-latitude-01, constitution Principle 1). Before the spec starts, we must decide
two linked things: the shape of the public API and how the code is split into crates. The API
shape covers the entry points, how callbacks for custom tools, permissions (`canUseTool`) and
hooks are written, how custom tools declare their input schema, and how a running query is
cancelled. It must be decided now because every requirement, interface and later change (MCP,
hooks, sessions, subagents; Q-scope-01) is written against this surface.

Binding constraints:

- Principle 1: idiomatic Rust types (builders, enums, `Result`, `Stream`).
- Principle 3: a small, stable public API under strict semver.
- Principle 4: async-first on tokio, runtime-agnostic where that costs little.
- Principle 5: typed errors with `thiserror`.
- Principle 6: prefer reversible decisions.
- Principle 7: minimal dependencies.
- §Language & conventions: a Cargo workspace whose crate names share the SDK name as a prefix.
  A single published crate is still allowed, as one member of a workspace.
- NFR-D-01 (MSRV), NFR-D-02 (benchmark with a mocked transport), NFR-D-06 (coverage of core
  crates) and the quality bar (doctests on every public item).

Dependency on C001-OA-001 (runtime architecture, draft, undecided). This analysis assumes the
runtime exposes a protocol-level transport seam, as OA-001's recommended candidate C does. If
OA-001 ends with a runtime that has no public seam (its candidate A), candidate C below loses
part of its extensibility and testability lead (see Sensitivity). The layering itself does not
depend on whether the transport is a CLI subprocess or a native HTTP loop.

Out of scope here:

- the runtime choice (OA-001);
- the crate name prefix and the exact public type names (glossary, spec);
- the list of features in the first slice (Q-scope-01);
- the choice of an MCP library for the later MCP change.

Evidence opened in this session (all accessed 2026-11-28):

- S1 — TypeScript SDK reference, <https://code.claude.com/docs/en/agent-sdk/typescript>.
  `query({prompt, options})` returns a `Query` that extends `AsyncGenerator<SDKMessage>` and
  carries about 30 control methods (`interrupt`, `setPermissionMode`, `setModel`, `streamInput`,
  MCP management, `close`, …). `prompt` is a string or an `AsyncIterable` of user messages for
  multi-turn use. `tool(name, description, zodShape, handler, extras)` and
  `createSdkMcpServer({name, tools})` define in-process tools. `Options` has `abortController`,
  `canUseTool`, `hooks: Record<HookEvent, HookCallbackMatcher[]>` and many other fields. There
  are also `startup()`/`WarmQuery` and free session-management functions (`listSessions`,
  `forkSession`, …).
- S2 — Python SDK reference, <https://code.claude.com/docs/en/agent-sdk/python>. The official
  second port splits the entry points into `query()` for one-shot tasks and `ClaudeSDKClient`
  for multi-turn sessions (`connect`, `query`, `receive_response`, `interrupt`,
  `set_permission_mode`, `disconnect`). Tools use a `@tool` decorator with a type mapping, a JSON
  Schema or a `TypedDict`. `can_use_tool` is an async callable returning Allow or Deny.
- S3 — Rust prior art, `claude-agent-sdk-rs` 0.6.4 (docs.rs, released 2026-02-09). One crate
  with four internal layers (public API, control protocol, transport, CLI). Entry points are
  `query`/`query_stream` plus `ClaudeClient`. A `tool!` macro takes a hand-written
  `serde_json::json!` schema and a handler on `serde_json::Value`. Hooks are async functions
  wrapped in `Hook::new` inside a `HookMatcher`. The crate has 17 normal dependencies.
- S4 — `rmcp` 3.12.0 (docs.rs, listed 2026-11-26), the official Rust MCP SDK. Tools are declared
  with `#[tool]` macros from a separate `rmcp-macros` crate behind a `macros` feature, and an
  optional `schemars` feature generates the JSON Schema for tool inputs.

Research notes C001-R-001 and C001-R-002 did not exist when this analysis was written.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Idiomatic Rust fit | 20 |
| Parity coverage | 20 |
| Small, stable semver surface | 20 |
| Low compile time and dependency count | 10 |
| Extensibility for deferred features | 15 |
| Testability | 15 |

- **Idiomatic Rust fit** — the API follows the Rust API Guidelines and Principle 1: builders,
  enums, `Result`, `Stream`, typed tool inputs and ownership-based cancellation.
- **Parity coverage** — how directly every TS concept maps to a Rust item: query, message stream,
  control methods, options, tools, `canUseTool`, hooks and abort. A direct mapping keeps the
  parity notes (DOD-G-07) short.
- **Small, stable semver surface** — few public items, few public dependencies (types from
  third-party crates that appear in the API), and changes that are additive without a major bump
  (Principle 3).
- **Low compile time and dependency count** — fewer external crates (especially proc-macro
  crates such as `syn`) and less build time for users (Principle 7).
- **Extensibility for deferred features** — the cost of adding MCP, hooks, sessions, subagents
  and other transports later without breaking changes (Q-scope-01).
- **Testability** — seams for unit tests, protocol fixtures and the mocked-transport benchmark
  (NFR-D-02), and coverage per core crate (NFR-D-06).

Weights sum to 100 %.

## Candidates

- **A. TS mirror, single crate** — one crate. The only entry point is a free function
  `query(prompt, Options) -> Query`. `Query` implements `Stream<Item = Result<Message>>` and
  carries the TS control methods; multi-turn works by passing a stream of user messages as the
  prompt, as in TS. `Options` is a plain struct with public fields and `Default`. Callbacks are
  type aliases over `Arc<dyn Fn(..) -> BoxFuture<..>>`. Tools are built with
  `tool(name, description, serde_json::Value schema, handler)` on untyped JSON. Cancellation
  uses a token in `Options` (the `abortController` analogue) and drop.
- **B. Single crate, `query()` plus `Client`, builders** — one library crate with private
  internal modules for protocol, transport and API. `query()` covers one-shot use and a
  stateful `Client` (builder, `connect`, `send`, response stream, `interrupt`,
  `set_permission_mode`, `close`) covers multi-turn use, following the S2 split. Options use a
  builder with private fields and `#[non_exhaustive]` enums. Callbacks are generic closures
  (`F: Fn(Args) -> Fut, Fut: Future + Send`), boxed internally. Tools use a typed builder with
  input `T: DeserializeOwned + JsonSchema` (schemars behind a default feature) and a raw JSON
  Schema fallback. There is no own proc-macro crate.
- **C. Layered workspace with a facade crate** — the public API is the same as B, split into
  crates with one-way dependencies:
  - `<sdk>-protocol`: serde wire types and control messages only; no tokio, no I/O.
  - `<sdk>-transport`: the transport trait and the first transport, per OA-001.
  - `<sdk>`: the facade, with `query`, `Client`, options builders, tools, callbacks and
    re-exports.
  - `<sdk>-macros`: an optional `#[tool]` attribute macro behind a `macros` feature. It is
    created only when a later change needs it, as in S4.

  Callbacks are small traits (`ToolHandler`, `PermissionHandler`, `HookHandler`) with blanket
  implementations for async closures. Users pass a closure, or implement the trait for a handler
  that holds state. Only the facade carries the full semver promise. The sub-crates are versioned
  in lockstep with it, and the docs mark them as implementation crates (except `-protocol`, which
  others may build on).
- **D. Trait-centric agent** — users implement one `AgentHandler` trait with defaulted async
  methods (`can_use_tool`, `pre_tool_use`, `post_tool_use`, …). Tools are types with
  `#[derive(Tool)]` that implement a `Tool` trait with an associated input type. The entry point
  is `Agent::new(config, handler).run(prompt) -> impl Stream`. The layout is a core crate plus a
  required derive crate.
- **E. Protocol-first, defer the high-level API ("do less")** — CHG-001 publishes only
  `<sdk>-protocol` and `<sdk>-transport`. These are typed messages and raw
  send/receive/control-request plumbing, and users write their own loop. `query`, tools,
  permissions and hooks come in a later change.

Points shared by candidates B and C. These are not separate candidates; the spec fixes the
details:

- **Cancellation.** Dropping the stream or the `Client` ends the session and stops the transport
  (RAII). `interrupt()` sends the protocol interrupt (TS parity, S1), and an async `close()`
  shuts down cleanly. An optional cancel signal in the options plays the role of
  `abortController`. The spec chooses between `tokio_util::sync::CancellationToken` (one more
  dependency) and any `Future<Output = ()>` (no dependency, runtime-agnostic).
- **Async closures.** Callbacks use the classic `Fn(Args) -> Fut` bound rather than the `AsyncFn`
  traits, because tokio's multi-threaded runtime needs the returned future to be `Send`
  [ASSUMPTION: `AsyncFn` closures cannot bound their future as `Send` on stable Rust within the
  NFR-D-01 MSRV window; to be confirmed in the spec].

## Scores

| Candidate | Idiomatic Rust fit | Parity coverage | Small, stable semver surface | Low compile time and dependency count | Extensibility for deferred features | Testability | Weighted |
|---|---|---|---|---|---|---|---|
| A. TS mirror, single crate | 2 | 5 | 2 | 5 | 3 | 2 | 3.05 |
| B. Single crate, `query()` plus `Client`, builders | 4 | 4 | 4 | 4 | 3 | 4 | 3.85 |
| C. Layered workspace with a facade crate | 4 | 4 | 3 | 4 | 5 | 5 | 4.10 |
| D. Trait-centric agent | 3 | 2 | 3 | 2 | 4 | 4 | 3.00 |
| E. Protocol-first, defer the high-level API | 3 | 1 | 4 | 5 | 4 | 4 | 3.30 |

Weighted = Σ score × weight (weights as fractions 0.20, 0.20, 0.20, 0.10, 0.15, 0.15):

- A = 0.40 + 1.00 + 0.40 + 0.50 + 0.45 + 0.30 = 3.05
- B = 0.80 + 0.80 + 0.80 + 0.40 + 0.45 + 0.60 = 3.85
- C = 0.80 + 0.80 + 0.60 + 0.40 + 0.75 + 0.75 = 4.10
- D = 0.60 + 0.40 + 0.60 + 0.20 + 0.60 + 0.60 = 3.00
- E = 0.60 + 0.20 + 0.80 + 0.50 + 0.60 + 0.60 = 3.30

Justifications:

- **A.**
  - Idiomatic 2: public-field options, untyped `Value` tool inputs and a `dyn Fn` alias per
    callback go against the Rust API Guidelines.
  - Parity 5: one-to-one with S1 (`query`, `Query` control methods, `tool`, `abortController`).
  - Stability 2: every public `Options` field is surface. Adding a field breaks struct-literal
    users, and `#[non_exhaustive]` would forbid struct literals, which forces a builder anyway.
    The callback aliases freeze their signatures.
  - Compile 5: one crate, no schemars, no proc macros.
  - Extensibility 3: new features become more `Options` fields and `Query` methods. Sessions
    and multi-turn use are packed into one type.
  - Testability 2: there is no public seam; a mock needs hidden test-only hooks.
- **B.**
  - Idiomatic 4: builders, typed tool inputs, `Stream`, RAII cancellation. Generic closures give
    weaker compiler errors than traits.
  - Parity 4: every TS concept has a home. The TS `Query` is split into `query()` and `Client`,
    following the official Python port (S2) and prior art (S3), so the parity notes must explain
    the split.
  - Stability 4: private fields, `#[non_exhaustive]`, one crate and one version.
    `schemars::JsonSchema` and the `Stream` trait become public dependencies.
  - Compile 4: adds `schemars` and its derive macro (optional feature) and no own macros. The
    dependency footprint is comparable to the 17 normal dependencies of S3.
  - Extensibility 3: MCP, hooks and sessions are added as modules and feature flags in one crate.
    The flag matrix grows, every heavy optional dependency (for example an MCP library) lives in
    the same crate, and protocol types cannot be reused without the whole API.
  - Testability 4: a public transport seam (OA-001) and closures that are plain functions in
    tests. Module boundaries are not enforced.
- **C.**
  - Idiomatic 4: as B. The blanket-impl handler traits are a familiar Rust pattern, but their
    compiler errors for wrong closures can be hard to read.
  - Parity 4: as B. The protocol crate is the single place where wire-format parity with the TS
    SDK is tracked.
  - Stability 3: up to four published crates. Protocol types re-exported by the facade tie a
    protocol major bump to a facade major bump. Lockstep versioning and a facade-only promise
    reduce this but do not remove it. Public dependencies are as in B.
  - Compile 4: the same external dependencies as B. Crates build in parallel, and users who only
    need message types depend on `-protocol` alone. `syn` arrives only if `macros` is enabled
    later.
  - Extensibility 5: later features land as new modules or crates on a stable protocol layer.
    Heavy optional dependencies (MCP library, macros) stay in their own crates. Custom
    transports (OA-001: containers, remote hosts, a native backend) depend only on
    `-protocol` and `-transport`.
  - Testability 5: protocol fixtures and golden tests run without tokio or I/O. The mock
    transport is a crate-level seam for NFR-D-02, and coverage is measurable per core crate
    (NFR-D-06).
- **D.**
  - Idiomatic 3: traits are idiomatic, but async trait methods are not object-safe without
    boxing or the `async-trait` crate, and a derive is required to define any tool.
  - Parity 2: TS hooks are lists of matchers per event, each with its own callback (S1). One
    method per event loses that composition, and options and tools no longer resemble S1 or S2,
    so the parity notes grow.
  - Stability 3: adding defaulted methods is additive, but changing a method signature breaks
    every implementor, and the derive output is public API too.
  - Compile 2: a required proc-macro crate (`syn`, `quote`) and possibly `async-trait`.
  - Extensibility 4: new hook events become new defaulted methods.
  - Testability 4: one handler that is easy to mock.
- **E.**
  - Idiomatic 3: typed messages but no ergonomic layer.
  - Parity 1: no custom tools, permission callback or query loop in CHG-001.
  - Stability 4: the smallest surface.
  - Compile 5: few dependencies.
  - Extensibility 4: a sound base for later layers.
  - Testability 4: pure protocol code, but it tests no user-facing behaviour.

## Sensitivity

- **C vs B (top two, gap 0.25).** C trails B on stability (−1 × 0.20) and leads on
  extensibility (+2 × 0.15) and testability (+1 × 0.15). The gap is 0.25 − 3x when x points of
  weight move from extensibility to stability, so B overtakes C above x ≈ 8.3 points (stability
  at about 29 %, extensibility at about 7 %). That is plausible only if P-01 expects the
  deferred features to stay out of this SDK, which Q-scope-01 rules out: it records them for
  later changes.
- **Score risk.** The lead rests on judging crate boundaries better than modules plus feature
  flags. If B's extensibility were 4 instead of 3, B would reach 4.00, within 0.10 of C (a near
  tie). If C's testability also dropped to 4, B would lead, 4.00 to 3.95. This becomes likely if
  OA-001 picks a runtime with no public transport seam (its candidate A): `-transport` would
  then become an internal crate with no outside users.
- **Reversibility (Principle 6) cuts against C.** Going from B to C later is cheap. The single
  crate can be split behind the same facade paths without breaking users, because the facade
  re-exports the moved items. Going from C to B is costly, because published sub-crates that
  users depend on directly (especially `-protocol`) stay on crates.io and break when they are
  merged. A staged C reduces this: CHG-001 creates only the crates it needs, and the docs mark
  every sub-crate except `-protocol` as an implementation crate. The facade gives no stability
  promise for those implementation crates.
- **A vs B (gap 0.80).** A gains 3 × x per x points moved to parity coverage from semver
  surface or testability (A trails B by 2 on each of those and leads by 1 on parity). A
  overtakes B only with the semver weight at 0 %, parity at about 47 % and testability at about
  8 %. That contradicts Principle 3 and is not plausible.
- No weights were changed after scoring.

## Presented

1. **C. Layered workspace with a facade crate** — 4.10 (recommended)
2. **B. Single crate, `query()` plus `Client`, builders** — 3.85
3. **A. TS mirror, single crate** — 3.05

## Recommendation

**C. Layered workspace with a facade crate** (4.10). It gives the idiomatic `query()` plus
`Client` API of B. It also keeps wire-format parity in one protocol crate that needs no runtime,
gives custom transports and the NFR-D-02 mock a crate-level seam, and isolates the heavy
dependencies of the deferred features (MCP, macros) from the core.

The lead over B (0.25) is above the 0.10 near-tie threshold, but it depends on the score
judgement and on OA-001 (see Sensitivity). If OA-001 drops the public transport seam, or P-01
gives reversibility the most weight, B is the safer choice. In that case the module boundaries of
C should be kept inside B so that a later split stays additive.

Under C, tools use the typed builder with schemars in CHG-001, and the `#[tool]` macro waits for
a later change. Callbacks use closures accepted through handler traits.

## Rejected

- **D. Trait-centric agent** — lowest total (3.00). One handler trait cannot express the TS
  matcher lists per hook event (S1), and the required derive and `async-trait` dependency add
  compile cost against Principle 7.
- **E. Protocol-first, defer the high-level API** — 3.30. It leaves custom tools and the
  permission callback out of CHG-001, which the foundation slice requires (Q-scope-01).
