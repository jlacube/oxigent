---
id: "C001-T-065"
title: "WebSearch tool and web-tool usage accounting"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-014, C001-T-015, C001-T-016, C001-T-044, C001-T-105]
implements: [C001-REQ-0601, C001-REQ-0620, C001-REQ-0621, C001-REQ-0622, C001-REQ-0623, C001-REQ-0624, C001-REQ-0625, C001-REQ-0626, C001-REQ-0627]
satisfies_ac: []
verified_by: [C001-TS-0601, C001-TS-0602, C001-TS-0641, C001-TS-0642, C001-TS-0643, C001-TS-0644, C001-TS-0645, C001-TS-0646, C001-TS-0647, C001-TS-0648, C001-TS-0649, C001-TS-0651]
components: [C001-COMP-013, C001-COMP-003]
risk_refs: [C001-RISK-017]
estimate: M
report: { commit: c50e7b1, completed_at: 2026-12-02, notes: "WebSearch tool and usage ledger; CI green e129ad6; real-API check C001-AS-04 passed 2026-12-02 (owner run, server-side search available)" }
---

# C001-T-065 — WebSearch tool and web-tool usage accounting

## Intent

Search through a secondary request that declares the server-side web search tool, never in
agent-loop requests; return result titles and URLs; limit backend searches per call and searches
per turn; pass the domain filter and refuse both lists together; report unavailable server-side
search; use the query's model; add every secondary request's usage and search count to the run.

- **Interfaces:** C001-IF-012 §11; C001-IF-013 (WebSearch input); C001-IF-014 §6.
- **Note:** re-check the web search tool version of C001-IF-014 §6 against live documentation (C001-ADR-001 follow-up 2).
- **Scope assumption check (C001-AS-04):** before C001-M-04 closes, one opt-in run through the `api-smoke` harness of C001-T-105 sends a WebSearch secondary request to the real API and records whether server-side search is available to the account. If it is not, the task is marked `blocked` and the outcome goes to P-01 as a defect against C001-AS-04 (its stated fallback: a client-side provider or a later change); the evaluation scenario ev10 depends on the answer.
- **Oracle:** C001-TS-0650 runs in C001-T-096.
- **Spec revision of 2026-12-02 (Q-ratifycode-01, 10-spec questions-log Round 18; Q-websearcherr-01, Round 22):** the server tool version `web_search_20250305`, the failure kinds of the search request (HTTP 400: `server_tool_unavailable`; other failures: `network_failure`) and the session ledger are ratified as built. Q-websearcherr-01 (critic CR-43) amended the error-block rule: results are kept beside error blocks, and an error block without any search result is `network_failure` naming the first `error_code` (C001-IF-012 §11). That code change in `web_search.rs` and the scenarios C001-TS-0689 to C001-TS-0692 are C001-T-131's. The task stays done.
- **DoD:** C001-DOD-006.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-tools/src/web_search.rs` › WebSearch tool | Definition, description, secondary request |
| add | `crates/oxigent-core/src/session/ledger.rs` › session-level usage ledger | Usage and search counts of secondary requests carried into the result of the turn in which the call ran; turn numbering for the per-turn search cap (as built, `c50e7b1`; ratified by Q-ratifycode-01) |
| add | `crates/oxigent-tools/tests/web_search.rs` › tests with the mocked model client | Every scenario observed on the tool result |
| add | `crates/oxigent-it/tests/web_search.rs` › query-level tests | The rows that observe the query: C001-TS-0601, C001-TS-0602, the result subtype of C001-TS-0648, C001-TS-0651 |
| modify | `crates/oxigent-it/tests/real_api_smoke.rs` › `real_api_web_search` (ignored) | One secondary request with the server-side search tool against the real API |

## Preconditions

- C001-T-014, C001-T-015, C001-T-016 and C001-T-044 done.

## Step outline (no production code)

1. Assert agent-loop requests never declare server-side web tools (C001-REQ-0601).
2. Build the secondary request with the server-side tool, the query's model (C001-REQ-0626), the per-call limit (C001-REQ-0621) and the domain filter (C001-REQ-0622); refuse both lists (C001-REQ-0623).
3. Count searches per turn and refuse above the cap (C001-REQ-0624); report unavailable search (C001-REQ-0625).
4. Return titles and URLs (C001-REQ-0620).
5. Add secondary usage and search counts of WebFetch and WebSearch to the run's usage and cost (C001-REQ-0627).
6. Add the ignored real-API WebSearch test and run it once through the `api-smoke` workflow.

## Verification

- `cargo test -p oxigent-tools --test web_search`
- `cargo test -p oxigent-it --test web_search`
- Manual dispatch of the `api-smoke` workflow with `real_api_web_search`

## Done when

- [ ] All scenarios in `verified_by` pass on Linux, macOS and Windows (C001-DOD-006)
- [ ] The real-API WebSearch run is recorded in `docs/dependencies.md` (C001-AS-04 holds), or a defect against C001-AS-04 is raised to P-01
- [ ] Progress reported
