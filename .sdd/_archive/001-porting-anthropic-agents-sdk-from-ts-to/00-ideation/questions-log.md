---
id: "C001-IDE-QLOG"
artifact: ideation/questions-log
change: "CHG-001"
phase: 00-ideation
status: draft
---
# CHG-001 — Questions log (00-ideation)

## Round 1 — 2026-11-28

**New change round:** answered before `sdd change new` created the change.

### Q-profile-01 — Which profile should the change "Porting Anthropic Agents SDK from TS to Rust" use?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Sets the artifact set (full vs lite) of every phase.
- **Options:**
  1. full (Recommended) — Estimate: ~10+ user stories, 40+ requirements, 3+ crates (core, transport, tools/MCP); exceeds the lite thresholds (≤ 3 stories, ≤ 10 requirements, ≤ 2 modules).
  2. lite — Single-file spec and plan; too thin for a whole-SDK port unless scoped to a first slice.
- **Sources:** phase-ideation §New change; constitution §Profile thresholds
- **Answer:** full (Recommended)
- **Extracted instructions:** none

### Q-kind-01 — Which kind is the change "Porting Anthropic Agents SDK from TS to Rust"?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Decides whether codebase discovery (baseline survey, blast radius) runs.
- **Options:**
  1. greenfield (Recommended) — The repository has no code yet; the TS SDK is a reference, not code changed here.
  2. mixed — For importing existing code into this repository and changing it.
  3. brownfield — Only for changes to code already in this repository, which has none today.
- **Sources:** phase-ideation §New change
- **Answer:** greenfield (Recommended)
- **Extracted instructions:** none

## Round 2 — 2026-11-28

### Q-source-01 — Which TypeScript package is "the Anthropic Agents SDK" being ported?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (inline)
- **Why it matters:** Fixes the reference surface every requirement is measured against.
- **Options:**
  1. Claude Agent SDK (Recommended) — @anthropic-ai/claude-agent-sdk: query(), streaming messages, tools, MCP servers, hooks, permissions, sessions; it drives the Claude Code runtime.
  2. Anthropic API SDK — @anthropic-ai/sdk: the Messages API client (plus its tool runner); smaller, but not an agent framework.
- **Sources:** step 2 restatement
- **Answer:** Claude Agent SDK (Recommended)
- **Extracted instructions:** none

### Q-latitude-01 — How far may the Rust port depart from the TypeScript SDK, given constitution principle 1 (behaviour parity, idiomatic API) and the title's "can be designed and implemented differently"?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (inline)
- **Why it matters:** Reconciles the change title with constitution principle 1.
- **Options:**
  1. Parity of capability (Recommended) — Same capabilities and wire protocol where one exists, with Rust-native API, types and internals; fits principle 1 as approved.
  2. Spirit only — Same concepts, free to drop, merge or redesign features and protocols; needs principle 1 revised or a recorded deviation.
- **Sources:** constitution Principle 1; change title
- **Answer:** Parity of capability (Recommended)
- **Extracted instructions:** none

### Q-scope-01 — What should CHG-001 cover: the whole SDK surface, or a first usable slice with the rest in later changes?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (inline)
- **Why it matters:** Sets the size of the spec and plan and the content of later changes.
- **Options:**
  1. Foundation slice (Recommended) — Core agent loop: query + streaming messages, options, custom tools, permissions, errors; MCP, hooks, sessions and subagents follow as later changes.
  2. Full surface — All TS SDK features in one change.
- **Sources:** step 2 restatement
- **Answer:** 1 + document all features that will need to be implemented later, and their details
- **Extracted instructions:**
  - "document all features that will need to be implemented later, and their details" → the ideation records a complete feature inventory of the TS Claude Agent SDK, with details per feature (purpose, API surface, behaviour, dependencies), marking each as in the foundation slice or deferred to a later change; produced by the researcher as a research note (R-*) and indexed in ideation.md §Scope boundary ("later").

## Round 3 — 2026-11-28

### Q-runtime-01 — How should the Rust SDK run the agent?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-OA-001)
- **Why it matters:** Sets the crate layout, the public transport seam, the runtime dependency on the Claude Code CLI and how the NFR-D-02 benchmark is built; every later spec artifact depends on it.
- **Options:**
  1. Transport trait, CLI first (Recommended) — 4.25: full parity over the TS SDK's control protocol with a mockable transport seam and room for a bundled or native backend later; costs a public trait to keep stable and a CLI the user must install.
  2. Direct CLI subprocess — 3.50: same protocol and capabilities with a slightly smaller API, but no seam for custom spawning or mock transports, and harder to change later.
  3. Bundled CLI — 3.45: no separate CLI install and a pinned CLI version, but high upkeep per CLI release and a download the user did not start, which conflicts with the constitution.
- **Rejected:** Native Rust agent loop — 2.40: contradicts Q-latitude-01 and Principle 1, highest maintenance; Headless one-shot CLI — 3.00: no custom tools or permission callbacks, required by Q-scope-01.
- **Sources:** C001-OA-001, Q-latitude-01, Q-scope-01, NFR-D-02
- **Answer:** Transport trait, CLI first (Recommended)
- **Extracted instructions:** none

## Round 4 — 2026-11-28

### Q-api-01 — Which shape should the Rust public API and crate layout take for CHG-001?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-OA-002)
- **Why it matters:** Fixes the crates, entry points, callback style and tool declaration that every requirement and later change (MCP, hooks, sessions) is written against; interacts with C001-DEC-001.
- **Options:**
  1. Layered workspace (Recommended) — 4.10: protocol, transport and facade crates (query() + builder-made Client) give the best extensibility and testability, at the cost of more published crates and lower reversibility.
  2. Single crate, query()+Client — 3.85: same idiomatic API in one crate, smallest semver footprint and easiest to split later, but feature flags instead of crate boundaries.
  3. TS mirror, single crate — 3.05: closest one-to-one mapping to the TS API, but public-field options, untyped tool schemas and no test seam.
- **Rejected:** D. Trait-centric agent — 3.00: one handler trait cannot express per-event hook matcher lists; derive and async-trait add compile cost; E. Protocol-first, defer the high-level API — 3.30: leaves custom tools and the permission callback out of the foundation slice (Q-scope-01).
- **Sources:** C001-OA-002, C001-OA-001
- **Answer:** Layered workspace (Recommended)
- **Extracted instructions:** none

## Round 5 — 2026-11-28

P-01 chose to clarify the round in the question dialog and answered as plain text.

### Q-cli-01 — How should CHG-001 provision the Claude Code CLI that the SDK drives?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-R-002)
- **Why it matters:** The binary (~402 MB) cannot be embedded (10 MB crates.io limit); the constitution forbids network calls the user did not initiate.
- **Options:**
  1. Discovery only (Recommended) — locate an installed CLI; typed not-found error; no network call.
  2. Discovery + opt-in installer — explicit user call runs Anthropic's installer.
  3. Per-platform binary crates — mirrors the TS optional-dependency model.
- **Rejected:** Binary vendored in the main crate — ~402 MB vs 10 MB limit; build.rs download — network call not initiated by the user.
- **Sources:** C001-R-002, C001-DEC-001
- **Answer:** 1. Why would we need Claude Code CLI ? we would need a Rust equivalent too.
- **Extracted instructions:**
  - "we would need a Rust equivalent too" → P-01 questions the dependency on the Claude Code CLI and wants a Rust equivalent of the runtime; this challenges C001-DEC-001. Not answered as an option; the meaning is asked in Round 6 (Q-native-01) before C001-DEC-001 is revisited. Q-cli-01 stays open until then.

### Q-scope-02 — Which borderline features from R-001 should join the foundation slice of CHG-001?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 3 (C001-R-001 borderline list)
- **Why it matters:** Sets the size of the foundation slice.
- **Options:**
  1. interrupt/permission mode + settings sources (Recommended) — F-15 interrupt()/setPermissionMode() and F-24 settingSources; F-20 and F-32 stay later.
  2. All four borderline items — also F-20 continue/resume/persistSession and F-32 thinking/effort.
  3. Keep R-001's split — only F-01..F-14.
- **Sources:** C001-R-001
- **Answer:** 2. all four listed.
- **Extracted instructions:** none

### Q-licence-01 — Under which licence should the published crates be released?
- **Blocking:** no · **Material:** no
- **Why it matters:** Crate metadata, the cargo-deny licence check and the legal framing of the port depend on it.
- **Options:**
  1. MIT OR Apache-2.0 (Recommended) — common Rust dual licence.
  2. Apache-2.0 — explicit patent grant.
  3. MIT — shortest permissive text.
- **Sources:** C001-R-002
- **Answer:** 3. MIT or suggest better
- **Extracted instructions:**
  - "or suggest better" → the conductor states its suggestion (MIT OR Apache-2.0) with reasons and asks P-01 to confirm in Round 6 (Q-licence-02).

## Round 6 — 2026-11-28

### Q-native-01 — By "a Rust equivalent" of the Claude Code CLI, what do you want the project to deliver?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 3 (clarification of the Q-cli-01 instruction; architecture options follow in C001-OA-003)
- **Why it matters:** Decides whether the SDK depends on the Claude Code CLI, whether a native Rust runtime is built, and whether a Rust terminal app is in the project; challenges C001-DEC-001.
- **Options:**
  1. Native goal, CLI as a bridge (Recommended) — keep DEC-001's transport trait; CLI transport first, native Rust runtime built behind the same trait.
  2. Native runtime only — no Claude Code CLI at any point; DEC-001 superseded.
  3. SDK plus a Rust CLI app — besides the SDK, a Rust terminal agent built on the SDK's native runtime; largest scope.
- **Sources:** Q-cli-01 extracted instruction, C001-DEC-001, C001-R-001, C001-R-002
- **Answer:** SDK plus a Rust CLI app
- **Extracted instructions:** none

### Q-licence-02 — Which licence should the published crates use?
- **Blocking:** no · **Material:** no
- **Why it matters:** Follows Q-licence-01's "or suggest better".
- **Options:**
  1. MIT OR Apache-2.0 (Recommended) — Rust ecosystem standard; users pick either, with Apache's explicit patent grant.
  2. MIT — shortest permissive text, no explicit patent grant.
- **Sources:** Q-licence-01
- **Answer:** MIT OR Apache-2.0 (Recommended)
- **Extracted instructions:** none

## Round 7 — 2026-11-28

### Q-native-02 — How should the native Rust runtime, the SDK and the Rust CLI app be structured, and what role should the Claude Code CLI keep?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (C001-OA-003)
- **Why it matters:** Decides the crate list and public seams of CHG-001 and whether C001-DEC-001 and C001-DEC-002 are kept, amended or superseded.
- **Options:**
  1. Native runtime only (Recommended) — 3.55: crates protocol, model (Messages API, rustls), core (loop, permissions, sessions, settings), tools, facade, cli; no Claude Code dependency (test oracle only); supersedes DEC-001, amends DEC-002.
  2. Native + stream-JSON compat — 3.40: the Rust binary also speaks Claude Code's stream-JSON; undocumented upstream protocol enlarges the slice and the semver contract.
  3. Runtime in binary, thin SDK client — 3.15: mirrors the official architecture, keeps DEC-001/002; SDK users must install the binary.
- **Rejected:** Dual backend behind DEC-001's trait — 2.95: highest maintenance, keeps the Claude Code dependency; SDK library only, app in a separate repository — 3.10: contradicts Q-native-01.
- **Sources:** C001-OA-003, C001-R-001, C001-R-002, C001-DEC-001, C001-DEC-002, Q-native-01
- **Answer:** Native runtime only (Recommended)
- **Extracted instructions:** none

### Q-slice-01 — Which change delivers the Rust CLI app, and in what form?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (C001-OA-003)
- **Why it matters:** Sets the size of CHG-001's spec and plan.
- **Options:**
  1. Thin app in CHG-001 (Recommended) — non-TUI binary (one-shot prompt, line-based multi-turn, text/JSON output, terminal permission prompt); full TUI and slash commands later.
  2. SDK only, app from CHG-002 — shorter path to the first SDK release.
  3. SDK + full interactive app — everything in one change, much larger slice.
- **Rejected:** App first, SDK facade published later — conflicts with Q-scope-01 and C001-DEC-002's facade crate.
- **Sources:** C001-OA-003, Q-native-01, Q-scope-01, Q-scope-02
- **Answer:** Thin app in CHG-001 (Recommended)
- **Extracted instructions:** none

## Round 8 — 2026-11-28

### Q-rcslice-01 — Which runtime capabilities from R-003 form CHG-001's native foundation slice?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 5 (inline, from C001-R-003)
- **Why it matters:** Sets the size of the native runtime work in CHG-001.
- **Options:**
  1. R-003 split + app basics (Recommended) — 22 foundation-candidate RCs plus RC-41 (headless mode, JSON output) and basic RC-44 (flags) for C001-DEC-004's thin app.
  2. Same + compaction and web tools — adds RC-08 context compaction and RC-18/RC-19 WebFetch/WebSearch; the "user-initiated network call" question must be settled now.
  3. Minimal tool set — Read/Write/Edit/Bash with simple allow/deny permissions only.
- **Rejected:** All 44 RCs — contradicts Q-scope-01 (foundation slice first); R-003 split + cloud providers (RC-35) — adds auth surface; server-side tools unavailable on Bedrock.
- **Sources:** C001-R-003, C001-DEC-004, Q-scope-01, Q-scope-02
- **Answer:** Same + compaction and web tools
- **Extracted instructions:** none

### Q-legal-01 — How should the project handle the risk that a native runtime and a Claude-Code-like CLI app could be read as competing under Anthropic's Commercial Terms (D.4)?
- **Blocking:** no · **Material:** no
- **Why it matters:** Affects the scope of the native runtime and CLI app, names and documentation; unresolved by the sources read (C001-R-003).
- **Options:**
  1. Proceed, record the risk (Recommended) — record in ideation Risks with a revisit trigger (before first public release).
  2. Ask Anthropic first — written clarification before the spec phase.
  3. Defer the CLI app — reverses C001-DEC-004 and part of Q-native-01.
- **Sources:** C001-R-003
- **Answer:** 1 + it's non commercial and experiment
- **Extracted instructions:**
  - "it's non commercial and experiment" → the project is stated as non-commercial and experimental in ideation.md (Problem statement and the Risks entry for Commercial Terms D.4, as context for the risk, with the revisit trigger before any public release).

## Round 9 — 2026-11-28

### Q-web-01 — When the model calls WebFetch or WebSearch, under what conditions does that count as a network call initiated by the user (constitution, Forbidden technologies)?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 4 (inline)
- **Why it matters:** Q-rcslice-01 put RC-18/RC-19 in the foundation slice; the constitution forbids network calls not initiated by the user.
- **Options:**
  1. Opt-in + permission-gated (Recommended) — web tools off unless enabled; every call passes the permission engine; no constitution change.
  2. On by default, permission-gated — like Claude Code; needs a constitution clarification that permission-approved tool calls are user-initiated.
  3. Server-side tools only — Messages API server-side web_search/web_fetch; unavailable on Bedrock.
- **Rejected:** Unrestricted client-side fetching — violates the constitution's Forbidden technologies rule.
- **Sources:** C001-R-003, Q-rcslice-01, constitution §Forbidden technologies
- **Answer:** On by default, permission-gated
- **Extracted instructions:** none

## Round 10 — 2026-11-28

### Q-amend-01 — How should the approved constitution be updated for DEC-006 (permission-approved tool calls count as user-initiated), the crate licence and the NFR-D-02 method change?
- **Blocking:** yes · **Material:** no
- **Why it matters:** C001-DEC-006, Q-licence-02 and C001-DEC-003 change or add constitution wording.
- **Options:**
  1. Amend now, re-approve G0 (Recommended) — draft constitution v2 with the three edits; P-01 re-approves through /architect:gate constitution.
  2. Defer to end of CHG-001 — record the deviation in CHG-001 only and amend later.
- **Sources:** C001-DEC-006, C001-DEC-003, Q-licence-02
- **Answer:** Amend now, re-approve G0 (Recommended)
- **Extracted instructions:** none

Closure note (Round 7): Q-cli-01 is closed as moot by C001-DEC-003 (Q-native-02); no CLI is provisioned.

## Round 11 — 2026-11-28

Questions from the readiness review (critic-report.md CR-3, CR-4, CR-5, CR-8).

### Q-constitution-01 — Constitution Principle 1 requires matching the TS SDK's wire formats, but DEC-003 and NG-2 leave Claude Code's stream-JSON protocol out. When and how should they be reconciled?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4 (critic-report CR-4)
- **Why it matters:** The CHG-001 spec is reviewed for consistency with the constitution and against DOD-G-07 parity notes.
- **Options:**
  1. Amend before 10-spec (Recommended) — Constitution v3: parity means capabilities, message types and observable behaviour, wire formats only where a peer protocol exists; one more G0 re-approval.
  2. Waiver for CHG-001 — waive Principle 1's "wire formats" at G1 and amend before CHG-002.
- **Rejected:** Keep Principle 1 and add stream-JSON compatibility to CHG-001 — reverses NG-2 and C001-DEC-003; Keep the text and read "where one exists" into it — the approved text would still contradict NG-2.
- **Sources:** C001-DEC-003, C001-OA-003, Q-latitude-01, Q-amend-01, CR-4
- **Answer:** Amend before 10-spec (Recommended)
- **Extracted instructions:** none

### Q-ondisk-01 — Should the native runtime and CLI app read/write Claude Code's on-disk files (.claude/settings*.json, CLAUDE.md, ~/.claude/projects transcripts), or use their own locations?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4 (critic-report CR-8)
- **Why it matters:** Decides file locations in the settings (RC-29), sessions (RC-30) and CLAUDE.md (RC-31) requirements.
- **Options:**
  1. Read project files, own storage (Recommended) — read a project's .claude/settings.json, settings.local.json and CLAUDE.md; user-level settings and transcripts under the app's own directory, never in Claude Code's internal format.
  2. Own names everywhere — own config directory and memory-file name.
- **Rejected:** Full read-write compatibility including transcripts — internal, unstable format; risk of corrupting Claude Code sessions; Configurable, both layouts in CHG-001 — doubles the surface (risk RK-2).
- **Sources:** C001-R-003, OQ-1, CR-8
- **Answer:** Read project files, own storage (Recommended)
- **Extracted instructions:** none

### Q-webperm-01 — For web-tool calls (DEC-006), does a permission mode the user explicitly selects (acceptEdits, bypassPermissions) count as user approval, and what is the default?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 3 (inline; critic-report CR-5)
- **Why it matters:** The spec cannot write the permission requirements for web tools until settled; an "allow" default would conflict with constitution v2.
- **Options:**
  1. User-set modes count; default ask (Recommended) — a mode or allow rule the user configured counts as approval; with no configuration each web call prompts.
  2. Per-call or explicit rule only — even bypassPermissions does not approve web calls.
- **Rejected:** Built-in allow default / preapproved domain list — not configured by the user; conflicts with constitution v2.
- **Sources:** C001-DEC-006, C001-R-003 RC-24, CR-5
- **Answer:** User-set modes count; default ask (Recommended)
- **Extracted instructions:** none

### Q-output-01 — Which output formats should the thin CLI app (RC-41) offer, given NG-2 excludes Claude Code stream-JSON compatibility?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 3 (inline; critic-report CR-3)
- **Why it matters:** Fixes the CLI-app surface of CHG-001.
- **Options:**
  1. text, json, own json-lines (Recommended) — text, a final json result, and a JSON-lines event stream of the Rust protocol types (the app's own format, not Claude Code-compatible); basic flag list fixed in the spec.
  2. text and json only — smallest surface.
- **Rejected:** Claude Code-compatible stream-json — excluded by NG-2 and C001-DEC-003.
- **Sources:** C001-DEC-004, C001-R-003 RC-41/RC-44, CR-3
- **Answer:** text, json, own json-lines (Recommended)
- **Extracted instructions:** none

## Round 12 — 2026-11-28

Questions from the focused re-review (critic-report.md CR-16, CR-17).

### Q-trust-01 — Which keys of a repository's shared .claude/settings.json apply without the user's confirmation, and does CHG-001 include a workspace-trust step?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4 (critic-report CR-16)
- **Why it matters:** Under the constitution's user-initiated rule, allow rules or a mode from a file someone else committed could approve web calls; env or apiKeyHelper could redirect API traffic carrying the user's key or run a script.
- **Options:**
  1. Trust step for sensitive keys (Recommended) — deny/ask rules apply at once; allow rules, default mode, env and apiKeyHelper from the shared file apply only after the user trusts the folder once, recorded in the app's own directory.
  2. Never apply sensitive keys — shared files supply only deny/ask rules and harmless keys; no trust step; project allow lists stop working.
- **Rejected:** Apply every key without confirmation — conflicts with the user-initiated rule; Ignore shared project settings entirely — reverses part of Q-ondisk-01.
- **Sources:** C001-DEC-009, C001-DEC-006, C001-R-003, CR-16
- **Answer:** Trust step for sensitive keys (Recommended)
- **Extracted instructions:** none

### Q-permpersist-01 — Where should approved permission updates with a project or local destination, and the CLI app's "don't ask again", be saved, given NG-7 forbids writing Claude Code's files?
- **Blocking:** no · **Material:** yes · **Candidates considered:** 4 (critic-report CR-17)
- **Why it matters:** Fixes the settings precedence, the permission-callback interface and the CLI prompt.
- **Options:**
  1. Own per-project file (Recommended) — per-project file under the app's own directory, read as an extra layer above .claude/settings.local.json; NG-7 unchanged.
  2. Session only in CHG-001 — persistent destinations later.
  3. Write settings.local.json — share approvals with Claude Code; requires narrowing NG-7 and C001-DEC-009.
- **Rejected:** User-level file only — loses per-project scope.
- **Sources:** C001-DEC-009, C001-DEC-005, C001-DEC-004, C001-R-001, CR-17
- **Answer:** Own per-project file (Recommended)
- **Extracted instructions:** none

## Deferred questions

Not asked in ideation; deferred with an owner (ideation.md §11). IDs for clarification markers in
later phases.

| ID | Question | Owner | Needed by |
|---|---|---|---|
| Q-names-01 | Crate, binary and own config-directory names (OQ-1) | P-01 | 10-spec |
| Q-mclient-01 | Messages API client / agent-loop base and TLS crypto provider (OQ-2) | P-01 (sdd-architect proposes, ADR) | 20-plan |
| Q-winshell-01 | Windows shell strategy for the Bash tool (OQ-3) | P-01 (sdd-architect proposes) | 10-spec |
| Q-settingsdefault-01 | Default settings sources (OQ-5) | P-01 | 10-spec |
| Q-crates-01 | Published vs implementation crates; re-check of C001-OA-002's single-crate trigger (OQ-7) | P-01 (sdd-architect proposes) | 10-spec |
| Q-policyfiles-01 | Which managed-policy and user-level Claude Code files (if any) are read, besides the project files of C001-DEC-009 (OQ-8, critic CR-19) | P-01 (sdd-spec-writer proposes) | 10-spec |
