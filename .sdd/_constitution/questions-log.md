---
id: CONSTITUTION-QLOG
artifact: constitution/questions-log
status: draft
updated: "2026-11-28"
---
# Constitution — Questions log

## Round 1 — 2026-11-28

### Q-principles-01 — Which principles should decide trade-offs across every change in rust-agents-sdk?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Principles settle trade-offs in every later change.
- **Options:**
  1. Library-first set (Recommended) — 1 Safe Rust by default (no unsafe without an ADR); 2 small, stable public API, semver strict; 3 async-first on tokio, runtime-agnostic where cheap; 4 explicit errors (thiserror, no panics in library code); 5 prefer reversible decisions; 6 minimal dependencies.
  2. Velocity-first set — Ship fast and iterate: API may break freely before 1.0, fewer dependency restrictions, unsafe allowed when measured.
- **Sources:** /architect:init step 4
- **Answer:** 1 - worth noting, we will convert the anthropic agent-sdk from TypeScript into Rust
- **Extracted instructions:**
  - "we will convert the anthropic agent-sdk from TypeScript into Rust" → the project is a Rust port of Anthropic's TypeScript Agent SDK; the porting stance (parity vs idiomatic Rust) is asked in round 2 (Q-port-01) before it becomes a principle.

### Q-quality-01 — What quality bar should specs and code meet?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Sets review rules and required test levels for every change.
- **Options:**
  1. Strict Rust bar (Recommended) — cargo fmt clean, clippy -D warnings (pedantic advisory), unit tests per module, integration tests per public feature, doctests on every public item, every requirement traced to a test; one reviewer per PR.
  2. Standard bar — fmt + clippy clean, unit tests for core logic, doctests optional.
- **Sources:** /architect:init step 4
- **Answer:** Strict Rust bar (Recommended)
- **Extracted instructions:** none

### Q-nfr-01 — Which NFR defaults should every change inherit unless its spec says otherwise?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (constitution defaults; inline analysis)
- **Why it matters:** Default thresholds inherited by every spec.
- **Options:**
  1. SDK defaults (Recommended) — MSRV stable minus 2 releases; SDK overhead ≤ 5 ms p95 per agent step excluding model/network latency; no secrets in logs or Debug output; TLS via rustls; cargo audit with 0 known vulnerabilities; line coverage ≥ 80% on core crates; builds on Linux, macOS, Windows.
  2. Minimal defaults — Only security (no secrets logged, cargo audit clean) and cross-platform builds; performance and coverage set per change.
- **Sources:** /architect:init step 4
- **Answer:** SDK defaults (Recommended)
- **Extracted instructions:** none

### Q-forbidden-01 — Which technologies, licences or services must changes not introduce?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (inline analysis)
- **Why it matters:** Guards the supply chain of every change.
- **Options:**
  1. Standard ban list (Recommended) — Copyleft licences (GPL/AGPL/LGPL) in dependencies, OpenSSL/native-tls (use rustls), unmaintained crates flagged by RustSec, telemetry or network calls not initiated by the user, and the nightly toolchain for the published crates.
  2. Licences only — Forbid only copyleft licences; everything else decided per change.
- **Sources:** /architect:init step 4
- **Answer:** Standard ban list (Recommended)
- **Extracted instructions:** none

## Round 2 — 2026-11-28

### Q-port-01 — How should the Rust port relate to Anthropic's TypeScript Agent SDK?
- **Blocking:** yes · **Material:** yes · **Candidates considered:** 3 (inline analysis)
- **Why it matters:** Follows from the round-1 instruction (Q-principles-01); decides how every change measures fidelity to the TS SDK.
- **Options:**
  1. Behaviour parity, idiomatic API (Recommended) — Same features, protocol messages and observable behaviour as the TS SDK (wire formats, options, events), but expressed with idiomatic Rust types (builders, enums, Result, Stream); each change cites the TS SDK version it ports.
  2. Close 1:1 translation — Mirror TS names and structure as closely as Rust allows.
  3. Inspired re-design — Use the TS SDK as a reference only and design freely.
- **Sources:** Q-principles-01 extracted instruction
- **Answer:** Behaviour parity, idiomatic API (Recommended)
- **Extracted instructions:** none

### Q-dod-01 — Which global Definition-of-Done items should every change meet?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Every feature DoD references these items.
- **Options:**
  1. Full Rust DoD (Recommended) — DOD-G-01 all tests pass in CI on Linux/macOS/Windows; G-02 fmt + clippy -D warnings clean; G-03 public items documented with doctests; G-04 cargo audit + licence check clean; G-05 CHANGELOG updated; G-06 every requirement traced to a passing test; G-07 parity notes vs the TS SDK updated.
  2. Core DoD only — Tests pass in CI, fmt + clippy clean, cargo audit clean.
- **Sources:** /architect:init step 4
- **Answer:** Full Rust DoD (Recommended)
- **Extracted instructions:** none

### Q-workflow-01 — Which profile thresholds and version-control setting should the workflow use?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Sets lite/full profile proposals and whether gate approvals are committed.
- **Options:**
  1. Defaults + auto-commit (Recommended) — Lite when ≤ 3 stories, ≤ 10 requirements, ≤ 2 touched modules (crates); commit .sdd/ at each gate approval.
  2. Defaults, commit manually — Same thresholds, but P-01 commits .sdd/ manually.
- **Sources:** /architect:init step 4
- **Answer:** Defaults + auto-commit (Recommended)
- **Extracted instructions:** none

### Q-conventions-01 — Which language and conventions should specs and code follow?
- **Blocking:** yes · **Material:** no
- **Why it matters:** Applies to every artifact and to code.
- **Options:**
  1. English + Rust API Guidelines (Recommended) — Specs and code in English; Rust API Guidelines and RFC 430 naming; rustfmt defaults; Cargo workspace with crates prefixed by the SDK name; glossary in .sdd/_living/glossary.md mapping TS SDK terms to Rust names.
  2. French specs, English code — Specs in French, code and identifiers in English.
- **Sources:** /architect:init step 4
- **Answer:** English + Rust API Guidelines (Recommended)
- **Extracted instructions:** none
