---
id: "CHG-001"
artifact: ideation
change: "CHG-001"
phase: 00-ideation
status: draft
version: 0.1.0
created: "2026-11-28"
---
# Porting Anthropic Agents SDK from TS to Rust - keeping spirit but can be designed and implemented differently — ideation

## 1. Document control
| Version | Date | Author | Change |
|---|---|---|---|
| 0.1.0 | 2026-11-28 | sdd-conductor (with sdd-researcher, sdd-options-analyst) | First draft |

- **Change:** CHG-001 · profile full · kind greenfield
- **Status:** draft · **Approver:** P-01 (gate G1)
- **Constitution:** `.sdd/_constitution/constitution.md` version 2 (approved 2026-11-28)

## 2. Problem statement
Rust developers who want to build agents on Claude have no first-party Rust SDK. Anthropic's
Claude Agent SDK exists for TypeScript and Python only, and it is a thin host around the
closed-source Claude Code binary, which it drives over stdio (C001-R-001, C001-R-002); there is
no in-process agent runtime a Rust program can embed, and no Rust terminal agent built on one.
Community Rust ports exist but all wrap the same CLI and are single-maintainer (C001-R-002).
This project builds a Rust SDK with a native, in-process agent runtime over the Anthropic Messages
API, plus a Rust CLI app on top of it, keeping the spirit and capabilities of the TypeScript SDK.
The project is non-commercial and experimental (Q-legal-01).

## 3. Q&A decision record
Full rounds, options and verbatim answers: [questions-log.md](questions-log.md).

| ID | Question | Answer (verbatim) |
|---|---|---|
| Q-profile-01 | Profile of the change | full (Recommended) |
| Q-kind-01 | Kind of the change | greenfield (Recommended) |
| Q-source-01 | Which TypeScript package is ported | Claude Agent SDK (Recommended) |
| Q-latitude-01 | How far the port may depart from the TS SDK | Parity of capability (Recommended) |
| Q-scope-01 | Whole surface or first slice | 1 + document all features that will need to be implemented later, and their details |
| Q-runtime-01 | How the SDK runs the agent (superseded by Q-native-02) | Transport trait, CLI first (Recommended) |
| Q-api-01 | Public API shape and crate layout | Layered workspace (Recommended) |
| Q-cli-01 | How to provision the Claude Code CLI (moot after Q-native-02) | 1. Why would we need Claude Code CLI ? we would need a Rust equivalent too. |
| Q-scope-02 | Borderline features in the foundation slice | 2. all four listed. |
| Q-licence-01 | Crate licence | 3. MIT or suggest better |
| Q-native-01 | What "a Rust equivalent" delivers | SDK plus a Rust CLI app |
| Q-licence-02 | Crate licence (confirmation) | MIT OR Apache-2.0 (Recommended) |
| Q-native-02 | Structure of native runtime, SDK and CLI app | Native runtime only (Recommended) |
| Q-slice-01 | Which change delivers the CLI app | Thin app in CHG-001 (Recommended) |
| Q-rcslice-01 | Runtime capabilities in the foundation slice | Same + compaction and web tools |
| Q-legal-01 | Commercial Terms D.4 risk | 1 + it's non commercial and experiment |
| Q-web-01 | When web-tool calls count as user-initiated | On by default, permission-gated |
| Q-amend-01 | How to update the constitution | Amend now, re-approve G0 (Recommended) |

## 4. Goals and non-goals
### 4.1 Goals
1. G-1 — A Rust SDK whose public API (`query()` and a builder-made `Client`) offers the
   capabilities of the foundation-slice features of the TypeScript Claude Agent SDK 0.3.332
   (C001-DEC-005), with idiomatic Rust types (constitution Principle 1).
2. G-2 — A native, in-process agent runtime over the Anthropic Messages API with no dependency on
   the Claude Code CLI at run time (C001-DEC-003).
3. G-3 — The foundation-slice built-in tools (Read, Write, Edit, Glob, Grep, Bash, WebFetch,
   WebSearch), permission engine, settings, sessions, context compaction and CLAUDE.md loading of
   C001-DEC-005.
4. G-4 — A thin, non-TUI Rust CLI app that runs one-shot and line-based multi-turn sessions with
   text and JSON output and a terminal permission prompt (C001-DEC-004).
5. G-5 — Every feature and runtime capability not in the slice is documented with its details for
   later changes (C001-R-001 F-nn, C001-R-003 RC-nn; Q-scope-01).
6. G-6 — The constitution's NFR defaults hold, in particular SDK overhead ≤ 5 ms p95 per agent
   step measured with a mocked model client (NFR-D-02) and builds on Linux, macOS and Windows
   (NFR-D-07).

### 4.2 Non-goals
1. NG-1 — Driving or bundling the Claude Code CLI as a product dependency (C001-DEC-003).
2. NG-2 — Wire compatibility with Claude Code's stream-JSON protocol in CHG-001 (C001-OA-003
   candidate C, not chosen; may come later as an additive change).
3. NG-3 — claude.ai / subscription login (not allowed for third-party products, C001-R-003).
4. NG-4 — Reproducing Claude Code's proprietary system prompts or code (C001-R-003).
5. NG-5 — A full interactive TUI and slash commands in CHG-001 (C001-DEC-004).
6. NG-6 — Commercial use or distribution as a product (Q-legal-01).

## 5. Scope boundary
- **In scope (CHG-001):** exactly the foundation slice of C001-DEC-005 — SDK features F-01..F-14,
  F-15, F-20, F-24, F-32 (C001-R-001); runtime capabilities RC-01..RC-16 (RC-08 included), RC-18,
  RC-19, RC-24..RC-26, RC-29..RC-31, RC-34 (C001-R-003; list in C001-DEC-005); the
  thin CLI app with RC-41 and basic RC-44 (C001-DEC-004). Crate layout per C001-DEC-002 as amended
  by C001-DEC-003.
- **Out of scope:** the non-goals of §4.2.
- **Later (documented, separate changes):** every C001-R-001 feature classed `later` other than
  F-15, F-20, F-24, F-32, and every C001-R-003 capability classed `later` other than RC-08, RC-18,
  RC-19, RC-41 and basic RC-44 — among them MCP client (RC-37), hooks (RC-36), subagents (RC-22),
  skills and plugins (RC-38), sandbox (RC-28), background shells (RC-17), cloud providers (RC-35),
  structured output (RC-39), file checkpointing (RC-33), full TUI and slash commands (RC-42,
  RC-43). The details of each live in the research notes; this document does not repeat them.
- **Hand-over:** the spec (10-spec) turns this slice into capabilities, requirements and
  acceptance; implementation starts from the plan's hand-off (20-plan).

## 6. Research index
| Note | Question | Confidence |
|---|---|---|
| [C001-R-001](research/R-001-ts-agent-sdk-feature-inventory.md) | Complete feature inventory of the TS Claude Agent SDK 0.3.332 — 41 features, F-01..F-41 | high (transport details medium) |
| [C001-R-002](research/R-002-rust-prior-art-and-runtime-protocol.md) | SDK↔CLI protocol, Rust prior art, building blocks, native-path feasibility | high (protocol), medium (crate checks) |
| [C001-R-003](research/R-003-claude-code-runtime-for-native-port.md) | Claude Code runtime capabilities for a native port — 44 capabilities, RC-01..RC-44; Rust crates; auth and legal limits | high (runtime), medium (CLI app, legal), low (forbidden-list check) |

## 7. Options and decisions index
| OA / DEC | Decision | Outcome |
|---|---|---|
| [C001-OA-001](options/OA-001-runtime-architecture.md) → [C001-DEC-001](decisions/DEC-001-runtime-architecture.md) | How the SDK runs the agent | Transport trait, CLI first — **superseded** by C001-DEC-003 |
| [C001-OA-002](options/OA-002-public-api-and-crate-layout.md) → [C001-DEC-002](decisions/DEC-002-public-api-and-crate-layout.md) | Public API and crate layout | Layered workspace with facade (`query()` + `Client`) — amended by C001-DEC-003 |
| [C001-OA-003](options/OA-003-native-runtime-sdk-and-cli-architecture.md) → [C001-DEC-003](decisions/DEC-003-native-runtime-architecture.md) | Structure of native runtime, SDK and CLI app | Native runtime only, in-process; Claude Code only as opt-in test oracle |
| C001-OA-003 → [C001-DEC-004](decisions/DEC-004-thin-cli-app-in-chg-001.md) | Which change delivers the CLI app | Thin non-TUI app in CHG-001 |
| Q-scope-02, Q-rcslice-01 → [C001-DEC-005](decisions/DEC-005-foundation-slice.md) | Foundation slice | F- and RC- lists as recorded in C001-DEC-005 |
| Q-web-01 → [C001-DEC-006](decisions/DEC-006-web-tools-network-calls.md) | Web-tool network calls | On by default, every call permission-gated; constitution v2 amended |

## 8. Design direction
A Cargo workspace (C001-DEC-002 as amended by C001-DEC-003) with these layers, crate names to be
fixed in the spec (open question OQ-1):

- **protocol** — serde message and event types (no I/O), shaped after the TS SDK message types
  with an explicit unknown-variant fallback (C001-R-002).
- **model** — Messages API client over reqwest with rustls: streaming, retry, prompt caching,
  usage accounting, API-key auth (RC-01, RC-04, RC-05, RC-34).
- **core** — the agent loop (RC-02, RC-03), cancellation and interrupt (RC-09), system prompt and
  context assembly written from scratch (RC-07), compaction (RC-08), permission engine with bash
  command analysis and path rules (RC-24..RC-26), settings sources (RC-29), sessions (RC-30) and
  CLAUDE.md loading (RC-31); a tool trait for built-in and custom tools (RC-10).
- **tools** — the built-in tools of the slice (RC-11..RC-16, RC-18, RC-19).
- **facade** — `query()` returning a `Stream` of messages and a builder-made `Client` for
  multi-turn, interrupt and permission-mode changes; callbacks as async closures (C001-OA-002).
- **cli** — the thin app (C001-DEC-004).

A mock model client is the test seam for unit tests and the NFR-D-02 benchmark; the Claude Code
CLI may serve as an opt-in differential test oracle only.

## 9. Risks
| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| R-1 Commercial Terms D.4 ("competing product") may apply to a native runtime and Claude-Code-like CLI app | medium | high | Project is non-commercial and experimental (Q-legal-01); revisit before any public release (crates.io publish); no "Claude Code" in names; prompts written from scratch |
| R-2 The slice is large (≈ 20 SDK features, 27 runtime capabilities, CLI app) | high | medium | Plan delivers in milestones; later features kept out (§5) |
| R-3 Behaviour drift from Claude Code, whose runtime source and prompts are not public | high | medium | Parity of capability, not of internals; opt-in differential test oracle (C001-DEC-003); parity notes per DOD-G-07 |
| R-4 Upstream TS SDK moves fast (≈ 330 releases in 0.3) | high | low | Pin the ported version (0.3.332) per change (Principle 1) |
| R-5 Bash tool on Windows needs Git Bash or a PowerShell tool (C001-R-003), challenging NFR-D-07 | medium | medium | Spec decides the Windows shell strategy (OQ-3) |
| R-6 Bash permission rules are "not a security boundary" (C001-R-003) | medium | high | Spec states the threat model; sandbox (RC-28) documented as later |
| R-7 No official Rust Messages API client; community clients' TLS backend unconfirmed (C001-R-003) | medium | medium | Thin in-house client on reqwest + rustls is a candidate; decided by an ADR in the plan (OQ-2) |
| R-8 Crate name collision (`claude-agent-sdk` exists) and branding rules (C001-R-002, C001-R-003) | high | low | Names chosen in the spec (OQ-1) |

## 10. Assumptions
| Assumption | If wrong |
|---|---|
| [ASSUMPTION: A-1] Public documentation of the TS SDK and Claude Code is enough to reproduce the slice's observable behaviour (C001-R-001, C001-R-003) | Gaps become spec clarifications or differential tests against the oracle |
| [ASSUMPTION: A-2] Users have an Anthropic API key (no claude.ai login, NG-3) | Cloud providers (RC-35) move forward |
| [ASSUMPTION: A-3] On stable Rust, async-closure callbacks can be made `Send` where needed (C001-OA-002) | Callbacks expressed as traits; spec confirms |
| [ASSUMPTION: A-4] Server-side WebSearch via the Messages API is available to the user's account (C001-R-003) | WebSearch falls back to a client-side provider or moves later |

## 11. Open questions
| Question | Owner | Needed by |
|---|---|---|
| OQ-1 Crate, binary and config-directory names (no "Claude Code"; `claude-agent-sdk` taken) | P-01 | 10-spec |
| OQ-2 Messages API client: in-house on reqwest + rustls or a community crate (genai, claudius) | sdd-architect (ADR) | 20-plan |
| OQ-3 Windows shell strategy for the Bash tool (Git Bash, PowerShell tool) | sdd-architect / P-01 | 10-spec |
| OQ-4 Default permission behaviour of web tools (ask vs allow) under C001-DEC-006 | P-01 | 10-spec |
| OQ-5 Default settings sources (TS loads user/project/local; Rust default to be explicit, F-24) | P-01 | 10-spec |
| OQ-6 Constitution Principle 1 still mentions wire-format parity, which has no peer under C001-DEC-003 | P-01 | before CHG-002 |

## 12. Sources
All retrieved 2026-11-28; the full per-source lists with confidence are in the Method sections of
each research note and in the options analyses.

- Anthropic Agent SDK documentation — code.claude.com / docs.claude.com Agent SDK pages (overview,
  TypeScript and Python references, permissions, hooks, sessions, custom tools, MCP, and others)
  — C001-R-001, C001-R-003, C001-OA-001.
- npm registry and repository changelog of `@anthropic-ai/claude-agent-sdk` (0.3.332) — C001-R-001.
- `anthropics/claude-agent-sdk-python` source and DeepWiki index — C001-R-002.
- Claude Code documentation (settings, tools, permissions, memory, CLI reference) and Anthropic
  Messages API documentation — C001-R-003.
- Anthropic Commercial Terms and branding guidelines — C001-R-002, C001-R-003.
- crates.io / docs.rs pages of `claude-agent-sdk-rs`, `rmcp`, `genai`, `claudius`, `ignore`,
  `globset`, `grep-searcher`, `similar`, `reqwest` and others; `openai/codex` (codex-rs) —
  C001-R-002, C001-R-003, C001-OA-002.
