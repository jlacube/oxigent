---
id: "C001-DEC-005"
artifact: ideation/decision
change: "CHG-001"
phase: 00-ideation
status: accepted
updated: "2026-11-28"
---
# C001-DEC-005 — Foundation slice of CHG-001

## Context

P-01 chose a foundation slice with every other feature documented for later changes (Q-scope-01),
added the four borderline SDK features (Q-scope-02), chose a native runtime (C001-DEC-003) and a
thin CLI app in CHG-001 (C001-DEC-004). The runtime capabilities are inventoried in C001-R-003 and
the SDK features in C001-R-001.

## Decision

CHG-001 delivers:

- **SDK features (C001-R-001):** F-01..F-14 as classified `foundation`, plus F-15 (interrupt,
  set permission mode), F-20 (continue, resume, persist sessions), F-24 (settings sources) and F-32
  (thinking and effort) — Q-scope-02.
- **Runtime capabilities (C001-R-003):** the 22 `foundation-candidate` capabilities (RC-01..RC-07,
  RC-09..RC-16, RC-24..RC-26, RC-29..RC-31, RC-34), plus RC-08 (context-window management and
  compaction), RC-18 (WebFetch) and RC-19 (WebSearch) — Q-rcslice-01.
- **CLI app (C001-DEC-004):** RC-41 (headless mode, text and JSON output) and the basic flags of
  RC-44.

Everything else in C001-R-001 and C001-R-003 is `later` and stays documented there for later
changes.

## Options considered

Q-rcslice-01 (questions-log Round 8; 5 candidates inline): R-003 split + app basics; Same +
compaction and web tools (chosen); Minimal tool set; rejected: all 44 RCs, R-003 split + cloud
providers.

## Consequences

- The slice is large: the spec will have many capabilities; the plan may split delivery into
  milestones.
- Web tools require the network-call rule settled in C001-DEC-006.

## Decided

- **Date:** 2026-11-28 · **Decider:** P-01 · **Questions:** Q-scope-02 (Round 5), Q-rcslice-01
  (Round 8)
- **Words (verbatim):** "2. all four listed." (Q-scope-02); "Same + compaction and web tools"
  (Q-rcslice-01)
