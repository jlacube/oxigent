---
id: "C001-SPEC-CTX-02"
artifact: spec/context/personas
change: "CHG-001"
phase: 10-spec
status: draft
---
# Stakeholders and personas

## P-01 — Project owner (spec owner)
- **Role:** owns the project, approves every gate (G0 to G3) and answers the deferred questions of
  [ideation §11](../../00-ideation/ideation.md#11-open-questions).
- **Goals:** C001-GOAL-01 to C001-GOAL-06; in particular a documented path for every later
  feature (C001-GOAL-05) and parity notes against the reference (DOD-G-07, C001-DEC-007).
- **Frustrations:** no first-party Rust SDK for agents on Claude; community Rust ports wrap the
  Claude Code CLI ([ideation §2](../../00-ideation/ideation.md#2-problem-statement), C001-R-002).
- **Constraints:** non-commercial, experimental project (C001-NG-06, Q-legal-01); legal and
  branding limits (RK-1, RK-8, C001-R-003 §H).
- **How the change serves them:** the gates are their interface; this persona owns no stories.

## P-02 — Rust SDK developer
- **Role:** a Rust developer who embeds the native runtime in an application, service or tool
  through the SDK's public API, `query()` and the builder-made `Client` (C001-DEC-002 as amended
  by C001-DEC-003).
- **Goals:** build agents on Claude in Rust with idiomatic types, typed errors, custom tools, and
  explicit control of permissions, settings and sessions, without installing Node.js or the
  Claude Code CLI (C001-GOAL-01, C001-GOAL-02).
- **Frustrations:** today they drive the Claude Code CLI through community wrappers (C001-R-002);
  the TypeScript SDK reports most failures as untyped strings (F-14); default settings sources
  make an embedded agent's behaviour depend on the machine it runs on (F-24).
- **Constraints:** holds an Anthropic API key (C001-AS-02); targets Linux, macOS and Windows
  (NFR-D-07); stable Rust at the MSRV (NFR-D-01); tokio-based async code (constitution
  Principle 4).
- **How the change serves them:** stories of C001-CAP-01 to C001-CAP-11.

## P-03 — CLI app user
- **Role:** a developer who runs the thin Rust CLI app in a terminal or a script against their own
  projects (C001-DEC-004, C001-DEC-010). Their repositories may already hold Claude Code project
  files (`.claude/settings.json`, `.claude/settings.local.json`, `CLAUDE.md`), which the app reads
  (C001-DEC-009).
- **Goals:** one-shot and line-based multi-turn work with a coding agent; machine-readable output
  for scripts; control over file changes, shell commands and network calls (C001-GOAL-04).
- **Frustrations:** no Rust-native agent CLI that honours existing project setups; a settings file
  committed by someone else could widen what the agent may do (C001-DEC-009, Q-trust-01).
- **Constraints:** API-key authentication only (C001-NG-03); no full terminal UI in this change
  (C001-NG-05); on Windows the Bash tool requires Git Bash (Q-winshell-01).
- **How the change serves them:** stories of C001-CAP-12, and the stories of C001-CAP-04 to
  C001-CAP-11 whose behaviour is visible through the app.

## Stakeholder map
| Stakeholder | Interest | Influence | Engagement |
|---|---|---|---|
| P-01 Project owner | Scope, gate decisions, legal risk | High | Approves gates; answers questions through the conductor |
| P-02 Rust SDK developer | Public API, behaviour parity, typed errors | Medium (represented by P-01) | Stories C001-CAP-01 to C001-CAP-11; API documentation and doctests (DOD-G-03) |
| P-03 CLI app user | App behaviour, safety of approvals, output formats | Medium (represented by P-01) | Stories C001-CAP-12 and visible behaviour of C001-CAP-04 to C001-CAP-11 |
| Repository collaborators who commit a shared `.claude/settings.json` | Their committed rules apply to everyone who runs the agent in the repository | Low | Deny and ask rules apply at once; other sensitive keys only after workspace trust (C001-DEC-009) |
| Anthropic (Messages API provider; owner of the Commercial Terms and brand) | API use within the terms; naming | High (external) | No direct engagement; RK-1 revisited before any public release (C001-NG-06) |
| Implementers (developers and agents building from the plan) | A complete, testable specification | Medium | Read `20-plan/handoff.md` after gate G3 ([ideation §5](../../00-ideation/ideation.md#5-scope-boundary)) |
