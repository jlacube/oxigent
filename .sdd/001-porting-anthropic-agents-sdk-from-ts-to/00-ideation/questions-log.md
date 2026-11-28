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
