---
id: "C001-T-091"
title: "NFR-003 canary secret test across every output"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: in-progress
depends_on: [C001-T-050, C001-T-067, C001-T-081]
implements: [C001-NFR-003, C001-REQ-0201, C001-REQ-0202, C001-REQ-0207]
satisfies_ac: []
verified_by: [C001-TC-093]
components: [C001-COMP-010, C001-COMP-003, C001-COMP-015]
risk_refs: [C001-RISK-025]
estimate: M
report: { commit: null, completed_at: null, notes: null }
---

# C001-T-091 — NFR-003 canary secret test

## Intent

Run the canary method of C001-NFR-003: random canary values for every secret kind, through the SDK
and the CLI app, in the runs success, retried request, authentication failure, key-helper failure
and slow key helper, with diagnostics at the most detailed level; search every captured output
for the canary and every 8-character substring of it.

- **NFR:** C001-NFR-003 (0 occurrences).
- **Slow key helper (SW-B-06; Q-helpertimeout-01, 10-spec Round 45):** no key-helper timeout
  exists. The fifth run uses a helper that prints its canary after 11 s, so the slow-helper warning
  of C001-REQ-0209 (10 s) is emitted and captured with the other outputs (C001-NFR-003 Method).
- **Scenario drop (SW-B-07):** C001-TS-02001, C001-TS-02003 and C001-TS-02014 compare literal
  values that the random canaries replace, so this task no longer lists them; they run in
  C001-T-115 (C001-TS-02001, C001-TS-02003) and C001-T-050 (C001-TS-02014). The task is verified by
  the canary test itself (C001-TC-093).
- **DoD:** C001-DOD-016.

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr003_canary.rs` › canary runs and scanner | Sink, `{:?}` and `{}` of public types, transcripts, spill files, CLI stdout and stderr in three formats; a slow helper fixture answering after 11 s (SW-B-06) |

## Preconditions

- C001-T-050, C001-T-067 and C001-T-081 done.

## Step outline (no production code)

1. Generate canaries for API key, bearer token, helper output, `env` option and `env` settings values.
2. Run the five runs through the SDK and the CLI; in the slow-helper run, check that the C001-REQ-0209 warning was captured before scanning.
3. Capture all outputs listed in C001-NFR-003 and scan for the canary and its 8-character substrings.
4. Run on Linux, macOS and Windows; archive the report.

## Verification

- `cargo test -p oxigent-it --test nfr003_canary`

## Done when

- [ ] 0 occurrences in every captured output on each platform (C001-DOD-016)
- [ ] The slow-helper run captured the C001-REQ-0209 warning on each platform
- [ ] Progress reported
