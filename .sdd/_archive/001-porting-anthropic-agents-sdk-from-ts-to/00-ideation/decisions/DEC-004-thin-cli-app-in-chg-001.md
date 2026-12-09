---
id: "C001-DEC-004"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-004 — A thin, non-TUI Rust CLI app ships in CHG-001

## Context

The project delivers a Rust SDK with a native runtime and a Rust CLI app (Q-native-01,
C001-DEC-003). Which change delivers the app, and in what form, was analysed in C001-OA-003.

## Decision

CHG-001 includes a thin, non-TUI CLI app over the foundation slice: one-shot prompt, line-based
multi-turn, text and JSON output, and a terminal permission prompt. A full interactive TUI and
slash commands are later changes.

## Options considered

Q-slice-01 (questions-log Round 7; 4 candidates, proposed in the options analyst's hand-back for
C001-OA-003, which itself only notes the slicing question): Thin app in CHG-001 (chosen); SDK
only, app from CHG-002; SDK + full interactive app; rejected: App first, SDK facade published
later (conflicts with Q-scope-01 and C001-DEC-002). Output formats and flags: C001-DEC-010.

## Consequences

- One more crate in CHG-001; the app exercises the SDK end-to-end before release.
- TUI, slash commands and other terminal features are recorded as later features.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Question:** Q-slice-01 (questions-log Round 7)
- **Words (verbatim):** Thin app in CHG-001 (Recommended)
