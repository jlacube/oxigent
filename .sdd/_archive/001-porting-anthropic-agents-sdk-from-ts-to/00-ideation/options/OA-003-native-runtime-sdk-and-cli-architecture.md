---
id: "C001-OA-003"
artifact: ideation/option-analysis
change: "CHG-001"
phase: 00-ideation
status: draft
---
# OA-003 — Architecture of the native Rust runtime, the SDK and the CLI app

## Problem

In Round 6, P-01 answered Q-native-01 with "SDK plus a Rust CLI app". The project now delivers
two things: a Rust SDK with a native Rust agent runtime, and a Rust terminal agent built on that
runtime. It no longer only drives the Claude Code CLI. This reopens C001-DEC-001 (transport trait,
Claude Code CLI subprocess first). It may also change C001-DEC-002 (layered workspace with
protocol, transport and facade crates), because DEC-002's transport crate exists to carry the
DEC-001 seam.

The question to decide: **how are the native runtime, the SDK and the CLI app structured, and
what role, if any, does the Claude Code CLI transport keep?** It must be decided now. The crate
list, the public seams and the content of the foundation slice all depend on it, and the spec
cannot start until it is settled.

Binding constraints:

- **Q-native-01:** a native runtime and a Rust CLI app are both in the project.
- **Q-latitude-01 and Principle 1:** parity of capability with the TypeScript Claude Agent SDK
  0.3.332 and Claude Code 2.1.332 (C001-R-001). This covers the same protocol messages, options and
  observable behaviour, with an idiomatic Rust API.
- **Foundation slice:** Q-scope-01 (query with streaming messages, options, custom tools,
  permissions, errors) plus the four borderline items added by Q-scope-02 (F-15 interrupt and
  permission mode, F-24 settings sources, F-20 continue/resume/persist, F-32 thinking/effort).
  C001-R-002 §G says these live in the Claude Code runtime, not in the TS SDK. A native runtime
  must therefore implement them itself, and the slice is larger than it was under C001-DEC-001.
- **Principles 2 to 7:** safe Rust, a small stable API, async on tokio, typed errors, reversible
  decisions, minimal dependencies.
- **NFR-D-02:** SDK overhead ≤ 5 ms p95 per agent step. Its method ("with a mocked transport")
  becomes "with a mocked model client" under any native-only candidate.
- **NFR-D-04:** rustls only. The native runtime makes its own HTTPS calls to the Messages API.
- **NFR-D-07:** the project builds and tests on Linux, macOS and Windows.
- **Forbidden technologies:** no telemetry and no network call that the user did not initiate.
- **Terms:** Anthropic's API-key authentication and branding rules (C001-R-002 §A). The app must
  not be named or styled as "Claude Code".

Out of scope here:

- the crate name prefix (the glossary; C001-R-002 notes that `claude-agent-sdk` is taken);
- the choice of HTTP and SSE libraries for the Messages API client (C001-R-002 §D lists community
  crates; the spec chooses);
- the TUI library and the app's UX;
- the exact public type names;
- how later features are sliced into changes. The slicing question goes with this analysis as a
  separate question (see Recommendation, slicing note).

**Q-cli-01 becomes moot** under the candidates that drop the Claude Code CLI (A, C, D). It stays
open under B and E.

Evidence: C001-R-001 (feature inventory, Claude Code-side capabilities), C001-R-002 (protocol,
prior art, native-path feasibility §G, Rust Messages API clients §D, `rmcp` §E), C001-OA-001 and
C001-OA-002 (prior criteria and scores). No web source was opened for this analysis. The parallel
research note on Claude Code runtime capabilities did not exist when this file was written, so it
is not cited.

## Criteria

| Criterion | Weight (%) |
|---|---|
| Fit with P-01's goal | 25 |
| Capability parity | 20 |
| Small first slice | 15 |
| Low maintenance cost | 15 |
| Testability | 10 |
| Constitution fit and reversibility | 15 |

- **Fit with P-01's goal:** the SDK has a native, in-process Rust runtime with no dependency on
  the Claude Code CLI, and the Rust CLI app is part of the project and built on that runtime
  (Q-native-01, and the Round 5 instruction "we would need a Rust equivalent too").
- **Capability parity:** how many TS SDK and Claude Code capabilities the user can reach with the
  same observable behaviour, and how well drift from that behaviour can be detected
  (Q-latitude-01, Principle 1, DOD-G-07). The prior criterion from C001-OA-001 is reused here, now
  read for a native runtime.
- **Small first slice:** the amount of work before the first usable release of the SDK and the
  app.
- **Low maintenance cost:** the effort to follow upstream changes (Messages API, Claude Code
  behaviour, the stream-JSON protocol) and to keep the runtimes and artefacts in step.
- **Testability:** unit, integration and benchmark tests without a live model. This covers a mock
  model client, recorded Messages API fixtures (SSE), golden transcripts, and a reference oracle
  for behaviour.
- **Constitution fit and reversibility:** Principles 2 to 7 (the public surface under semver,
  dependency count, reversibility), the NFR-D-02 margin, rustls only and no telemetry. Principle 6
  (reversibility) is folded in here to keep six criteria.

Weights sum to 100 %. "Fit with P-01's goal" carries the most weight because Q-native-01 is a
recorded answer. The Sensitivity section shows the ranking without that criterion.

## Candidates

Every candidate shares the runtime layers that a native agent needs, in some form:

- a Messages API client (HTTPS through rustls, SSE streaming, retries) behind a `ModelClient` seam;
- an agent loop;
- a tool trait used by both built-in tools and custom tools;
- the permission engine, with the six-step evaluation order of F-12 in C001-R-001;
- sessions;
- settings loading.

The candidates differ in where the runtime lives, which protocols it speaks, and whether the
Claude Code CLI keeps a product role.

- **A. Native runtime only, in-process.** The crates are:
  - `<sdk>-protocol`: the TS-shaped message and option types as serde types, with no I/O;
  - `<sdk>-model`: the Messages API client;
  - `<sdk>-core`: the agent loop, tool trait, permissions, sessions and settings;
  - `<sdk>-tools`: the built-in tools;
  - `<sdk>`: the facade, with `query()` and `Client`;
  - `<sdk>-cli`: the app binary, built on the facade.

  There is no Claude Code transport and no stdio protocol server. Custom tools are plain
  in-process trait objects, so no `mcp_message` bridge is needed.
  - DEC-001: **superseded** (no transport trait, no CLI subprocess).
  - DEC-002: **amended**. The protocol and facade crates are kept. The transport crate is replaced
    by `-model` and `-core`. `-tools` and `-cli` are added.
- **B. Dual backend behind DEC-001's trait.** The facade talks to a backend trait that has two
  implementations:
  - the native runtime (crates as in A), which is the primary backend;
  - the Claude Code CLI subprocess transport from C001-DEC-001, kept as a bridge for capabilities
    the native runtime does not have yet and as an in-SDK reference oracle (the same inputs are
    run on both backends and compared).

  The app uses the native backend.
  - DEC-001: **kept and amended**. The trait stays. The native backend becomes required, and the
    CLI transport becomes secondary.
  - DEC-002: **amended**. The `-model`, `-core`, `-tools` and `-cli` crates are added.
- **C. Native runtime with a stream-JSON compatibility layer.** The crates are as in A. In
  addition, the runtime's contract with its clients *is* the protocol of C001-R-002 §A (messages
  and control requests). In-process, the facade exchanges these types with `-core` over memory.
  The `-cli` app has a `--input-format stream-json --output-format stream-json` mode that serves
  that protocol over stdio, including `can_use_tool`, `hook_callback` and `mcp_message` control
  requests to the client. This lets the official TS and Python SDKs, or a later Rust subprocess
  transport, drive the Rust binary.
  - DEC-001: **superseded** as a client-side design (the SDK does not consume Claude Code). Its
    commitment to the stream-JSON and control protocol is kept, in the server role.
  - DEC-002: **amended**. The protocol crate becomes the contract between `-core`, the facade and
    the app's stdio mode. The transport crate is replaced by `-model`, `-core` and a stdio server
    module.
- **D. SDK library only ("do less").** The native runtime and SDK are as in A. The Rust CLI app is
  left out of this project and lives in a separate repository built on the published crates.
  - DEC-001: **superseded**.
  - DEC-002: **amended** as in A, without `-cli`.
- **E. Runtime in the binary, SDK as a thin protocol client.** This copies the official
  architecture with Rust on both sides. The `-cli` binary *is* the agent runtime: it owns the
  loop, the tools, the permissions and the sessions, and it speaks stream-JSON over stdio. The SDK
  stays exactly as C001-DEC-001 and C001-DEC-002 define it: protocol, transport (subprocess) and
  facade crates. It spawns the Rust binary by default, and Claude Code optionally, since both
  speak the same protocol. SDK users must install the binary (`cargo install`, found by
  discovery; no download).
  - DEC-001: **kept**. The transport trait and the subprocess transport stay, with the Rust binary
    as the default target.
  - DEC-002: **kept**. The runtime crates are added behind the binary.

## Scores

| Candidate | Fit with P-01's goal | Capability parity | Small first slice | Low maintenance cost | Testability | Constitution fit and reversibility | Weighted |
|---|---|---|---|---|---|---|---|
| A. Native runtime only, in-process | 5 | 2 | 3 | 3 | 4 | 4 | 3.55 |
| B. Dual backend behind DEC-001's trait | 3 | 4 | 2 | 1 | 5 | 3 | 2.95 |
| C. Native runtime with a stream-JSON compatibility layer | 5 | 3 | 2 | 2 | 5 | 3 | 3.40 |
| D. SDK library only | 2 | 2 | 4 | 4 | 4 | 4 | 3.10 |
| E. Runtime in the binary, SDK as a thin protocol client | 3 | 4 | 2 | 3 | 4 | 3 | 3.15 |

Weighted = Σ score × weight, with the weights as fractions 0.25, 0.20, 0.15, 0.15, 0.10 and 0.15:

- A = 1.25 + 0.40 + 0.45 + 0.45 + 0.40 + 0.60 = 3.55
- B = 0.75 + 0.80 + 0.30 + 0.15 + 0.50 + 0.45 = 2.95
- C = 1.25 + 0.60 + 0.30 + 0.30 + 0.50 + 0.45 = 3.40
- D = 0.50 + 0.40 + 0.60 + 0.60 + 0.40 + 0.60 = 3.10
- E = 0.75 + 0.80 + 0.30 + 0.45 + 0.40 + 0.45 = 3.15

Justifications:

- **A.**
  - Fit 5: this is exactly what Q-native-01 asked for. The runtime is in-process, there is no
    Claude Code dependency, and the app is built on the SDK.
  - Parity 2: every Claude Code capability in the slice must be re-implemented: built-in tools,
    the permission flow, sessions, settings sources, the system prompt (C001-R-002 §G; F-10, F-12,
    F-13, F-20 and F-24 in C001-R-001). The message types keep the TS shape (Principle 1), but no
    shipped component compares behaviour with Claude Code, so drift is found late.
  - Slice 3: one runtime with no protocol server. It is still large, because the four Q-scope-02
    items become runtime work.
  - Maintenance 3: there is one runtime and no foreign protocol to track. Parity with Claude Code
    behaviour is still followed by hand, and the release rate is about 330 patch releases in the
    0.3 line (C001-R-001).
  - Testability 4: a mock `ModelClient` and recorded SSE fixtures give unit tests, integration
    tests and the NFR-D-02 benchmark in-process. Built-in tools run in temporary directories.
    There is no built-in oracle.
  - Constitution 4: the best NFR-D-02 margin (no IPC), the dependencies are an HTTP client with
    rustls plus what DEC-002 already has, and there is no child process that could send telemetry
    (C001-R-002 §B). Reversibility: because `-protocol` keeps wire-shaped serde types, a stdio
    mode (C) or a subprocess transport (B, E) can be added later without breaking changes.
- **B.**
  - Fit 3: the goal is met, but the product keeps the Claude Code dependency that P-01 questioned
    in Q-cli-01. P-01 did not pick the "Native goal, CLI as a bridge" option in Q-native-01.
  - Parity 4: SDK users reach the full Claude Code surface through the CLI backend from day one.
    The native backend stays partial.
  - Slice 2: two backends must meet one trait contract. The CLI transport is well understood
    (C001-R-002 §A), but the trait has to fit an in-process loop and a remote process.
  - Maintenance 1: two runtimes to keep in step, plus drift in the CLI flags and the protocol,
    which has no stability promise and had two breaking changes inside 0.3.x (C001-R-002 §A).
  - Testability 5: running native and CLI backends side by side on identical inputs is the
    strongest parity check.
  - Constitution 3: a leaky abstraction risk on a public trait (Principle 3), the most
    dependencies (process management plus HTTP), and the CLI telemetry caveat (C001-R-002 §B).
    Dropping a backend later is easy.
- **C.**
  - Fit 5: as A, plus the app can be used by others as a runtime.
  - Parity 3: the user reaches the same capabilities as in A. The wire formats also match
    (Principle 1), and the same stream-JSON input script can be replayed against `claude` and the
    Rust binary to find behaviour drift.
  - Slice 2: as A, plus the server side of an undocumented control protocol. The runtime must
    issue `can_use_tool`, `hook_callback` and `mcp_message` requests and handle `initialize`,
    `interrupt` and `set_*`. The frame schemas must first be captured (C001-R-002 §Confidence,
    item 3).
  - Maintenance 2: the official SDKs change what they send with each Claude Code release, and the
    protocol has no stability promise (C001-R-002 §A).
  - Testability 5: golden transcripts work on both sides, the official SDKs can serve as
    conformance clients, and differential runs against `claude` are possible.
  - Constitution 3: compatibility with third-party clients becomes a public wire contract. It is
    owned upstream and is hard to retract (Principles 3 and 6). It adds no dependencies (serde is
    already present).
- **D.**
  - Fit 2: it contradicts Q-native-01, which puts the app in the project.
  - Parity 2: as A.
  - Slice 4: no app.
  - Maintenance 4: no app to maintain.
  - Testability 4: as A.
  - Constitution 4: as A. The app can be added later.
- **E.**
  - Fit 3: the native runtime exists, but SDK users get a subprocess client that needs an
    installed binary. This is the dependency P-01 questioned, only now on our own binary. The
    relation is also inverted: the app is the runtime, rather than "a terminal agent built on the
    SDK's native runtime" (the wording of Q-native-01, option 3).
  - Parity 4: the official process architecture and protocol are mirrored, and the SDK can drive
    Claude Code with no extra work.
  - Slice 2: the runtime, the stdio protocol server and the SDK client are all needed before the
    first release.
  - Maintenance 3: we own both ends of the protocol, but two artefacts must be versioned and
    installed together (risk of SDK and binary version skew).
  - Testability 4: the mock transport seam is natural (C001-OA-001), but end-to-end tests and the
    NFR-D-02 benchmark cross a process boundary.
  - Constitution 3: IPC serialisation on every step (well within NFR-D-02, but a smaller margin)
    and a binary to install. Moving the runtime in-process later needs a new public API
    (Principle 6).

## Sensitivity

- **A vs C (top two, gap 0.15).**
  - C leads on parity (+1 × 0.20) and testability (+1 × 0.10). A leads on first slice, maintenance
    and constitution fit (+1 × 0.15 each).
  - Moving x points of weight from "Low maintenance cost" to "Capability parity" closes the gap by
    0.02 per point. The candidates tie at x = 7.5 (parity 27.5 %, maintenance 7.5 %). This is
    plausible if P-01 treats wire-format parity as the core of Principle 1.
  - **Score risk.** If the stdio mode ships as experimental, outside the semver promise, C's
    constitution score rises to 4 and C ties A at 3.55. If C is also limited to `stream-json`
    output, without serving the control protocol, its first-slice score rises to 3, and C leads at
    3.70. The lead therefore depends on how much compatibility is promised, not on the
    architecture itself.
- **A vs E (gap 0.40).** E leads on parity by 2, and A leads on fit by 2. Moving x points from fit
  to parity closes the gap by 0.04 per point. The candidates tie at fit 15 % and parity 30 %. This
  is not plausible after Q-native-01.
- **A vs B (gap 0.60).** Moving weight from maintenance to parity closes the gap by 0.04 per
  point. The candidates tie only at maintenance 0 % and parity 35 %. This is not plausible, given
  that the protocol has no stability promise (C001-R-002 §A).
- **Without "Fit with P-01's goal".** With the other five weights rescaled to 100 %, the ranking
  becomes D 3.47, E 3.20, A 3.07, B 2.93, C 2.87. The top of the ranking therefore depends on the
  goal recorded in Q-native-01, by design. Taken alone, the other criteria favour doing less (D)
  or reusing the official architecture (E).
- No weights were changed after scoring.

## Presented

1. **A. Native runtime only, in-process**: 3.55 (recommended)
2. **C. Native runtime with a stream-JSON compatibility layer**: 3.40
3. **E. Runtime in the binary, SDK as a thin protocol client**: 3.15

## Recommendation

**A. Native runtime only, in-process** (3.55). It delivers exactly what Q-native-01 asks for: an
in-process Rust runtime in the SDK and a Rust CLI app on top. It has the smallest native slice and
the best NFR-D-02 margin. It also keeps C001-DEC-002's protocol and facade crates, so the stream-JSON
server of C, or a subprocess transport as in B and E, can be added later as an additive change.

The lead over C (0.15) is above the 0.10 near-tie threshold, but it is fragile (see Sensitivity).
**Tie-breaker: reversibility (Principle 6).** Going from A to C later is additive. Going from C to
A means retracting a public wire contract that external clients rely on.

Points shared by A and C, for the spec:

- **The Claude Code oracle is kept as test tooling, not as product.** An `#[ignore]`d
  differential suite runs `claude -p --output-format stream-json` on recorded scenarios and
  compares the observable messages with the Rust runtime. This keeps B's oracle benefit without a
  public transport or a runtime dependency (C001-R-002 §Confidence, item 3).
- **The NFR-D-02 method changes** from "mocked transport" to "mocked model client". This is a
  wording change to the NFR at spec time.
- **Network calls from built-in tools.** Web tools such as `WebFetch` and `WebSearch` make network
  calls when the model asks for them. The spec must say whether a tool the user enabled counts as
  "initiated by the user" under the forbidden-technologies rule.

**Slicing note.** Under A, the native runtime makes the Q-scope-02 slice runtime work: sessions,
settings sources, thinking and effort, interrupt. Adding the app increases the slice further.
Which change delivers the app (CHG-001 or a later change), and in what form, is a separate
question for P-01. It is returned with this analysis.

## Rejected

- **B. Dual backend behind DEC-001's trait**: 2.95. It has the highest maintenance cost (two
  runtimes plus an unstable protocol), and it keeps the Claude Code product dependency that P-01
  set aside in Q-native-01. Its oracle benefit is kept as test tooling under A.
- **D. SDK library only**: 3.10. It contradicts Q-native-01, which puts the Rust CLI app in the
  project. A later change for the app is a slicing question, not this candidate.
