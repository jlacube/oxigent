---
id: "C001-DEC-009"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-009 — On-disk files: read project files, own user-level and session storage

## Context

Settings (RC-29), sessions (RC-30) and CLAUDE.md loading (RC-31) are in the slice
(C001-DEC-005). Claude Code keeps settings in `.claude/`, memory in CLAUDE.md and transcripts in
an internal, unstable format under `~/.claude/projects` (C001-R-003). Critic finding CR-8.

## Decision

The native runtime and CLI app read a project's `.claude/settings.json`,
`.claude/settings.local.json` and CLAUDE.md files, so existing project setups work. User-level
settings and session transcripts live under the app's own directory (name per OQ-1) in its own
documented format; the runtime never writes Claude Code's transcript format or files.

## Options considered

Q-ondisk-01 (questions-log Round 11; 4 candidates in critic-report CR-8): Read project files, own
storage (chosen); Own names everywhere; rejected: full read-write compatibility including
transcripts; configurable, both layouts.

## Consequences

- Sessions created by the Rust app cannot be resumed by Claude Code and vice versa.
- Which managed-policy and user-level Claude Code files (if any) are also read is deferred
  question Q-policyfiles-01 (OQ-8; owner P-01; needed by 10-spec).

## Refinements (Round 12)

- **Workspace trust (Q-trust-01, critic CR-16):** deny and ask rules from a project's shared
  `.claude/settings.json` apply at once. Allow rules, the default permission mode, `env` and
  `apiKeyHelper` from that file apply only after the user has trusted the folder once; the trust
  record is kept in the app's own directory. CHG-001 includes this trust step.
- **Saved permission updates (Q-permpersist-01, critic CR-17):** permission updates with a project
  or local destination, and the CLI app's "don't ask again" choice, are saved to a per-project file
  under the app's own directory, read as an extra settings layer above
  `.claude/settings.local.json`. NG-7 stays as written; rules saved by the Rust app are not visible
  to Claude Code.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-ondisk-01 (questions-log Round 11)
- **Words (verbatim):** Read project files, own storage (Recommended)
- **Refinements:** Q-trust-01 (Round 12) — "Trust step for sensitive keys (Recommended)";
  Q-permpersist-01 (Round 12) — "Own per-project file (Recommended)"
