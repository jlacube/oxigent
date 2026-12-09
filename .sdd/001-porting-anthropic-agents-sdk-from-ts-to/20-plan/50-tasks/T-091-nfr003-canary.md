---
id: "C001-T-091"
title: "NFR-003 canary secret test across every output"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-07"
status: done
depends_on: [C001-T-050, C001-T-067, C001-T-081]
implements: [C001-NFR-003, C001-REQ-0201, C001-REQ-0202, C001-REQ-0207]
satisfies_ac: []
verified_by: [C001-TC-093]
components: [C001-COMP-010, C001-COMP-003, C001-COMP-015]
risk_refs: [C001-RISK-025]
estimate: M
report: { commit: beddad2, completed_at: 2026-12-06, notes: "PR run 47687779732 green: nfr003_canary_sdk_runs (20 runs: success, retried, auth failure x 6 credential sources, helper failure, 11 s slow helper) and nfr003_canary_cli_runs (42 runs: text/json/jsonl) pass on Linux, macOS and Windows with 0 occurrences and the slow-helper warning captured; scanner self-test passes. Reports in canary-report-<os> artifacts. Earlier Windows attempts of 47685093259 stopped before this binary on D-052." }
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
- **URL user-info follow-up (open; Q-dod017obs-01, 10-spec questions-log Round 57, "Fix both";
  mailbox cnd-0066, cnd-0070; spec G2 of 2026-12-09, e4173e5).** C001-NFR-003 now counts the user
  info of the base-URL option, of `ANTHROPIC_BASE_URL` and of the proxy variables `HTTPS_PROXY`,
  `HTTP_PROXY`, `https_proxy` and `http_proxy` as a secret value, as errors.md "URLs in texts"
  delimits it. For these five variables only the user info is secret, whatever source sets them
  (the process environment, the `env` option or the `env` settings key), so their host stays
  visible in the texts. The method adds runs that this done task did not have; the row marked
  "URL user info" in the Targets adds them, recorded as the fixes of cnd-0049 were (D-063 under
  C001-T-146). They pass only once the O1 rows of C001-T-018 have landed, so they are committed
  after them, or with them as the failing tests first. The task keeps status `done` and its report
  until the implementer reports the runs (commit and a green `ci` run on the three platforms).

## Targets

| Kind | Target | Change |
|---|---|---|
| add | `crates/oxigent-it/tests/nfr003_canary.rs` › canary runs and scanner | Sink, `{:?}` and `{}` of public types, transcripts, spill files, CLI stdout and stderr in three formats; a slow helper fixture answering after 11 s (SW-B-06) |
| modify | `crates/oxigent-it/tests/nfr003_canary.rs` › canary generation, the URL runs and the scanner (URL user info) | The canary of a URL is its user info in an otherwise fixed URL. New runs, diagnostics at the most detailed level: (1) an invalid base URL with canary user info (ERR-CFG-016): through the SDK, set once through the base-URL option, once through `ANTHROPIC_BASE_URL` in the process environment and once through `ANTHROPIC_BASE_URL` in the `env` settings key; through the CLI app, set once through `ANTHROPIC_BASE_URL` in the process environment and once through `ANTHROPIC_BASE_URL` in the `env` settings key (the base-URL-option run goes through the SDK only); (2) a connection failure with canary user info (ERR-API-008), through the SDK and through the CLI app, once in a base URL whose host refuses the connection and once in a proxy variable whose proxy refuses it. In the existing runs, the values of the `env` option and of the `env` settings key stay canaries, except for the five variables above, whose canary is only their user info. The scanner searches every captured output of the method, `{:?}` of `Options` included (its `base_url` masked by errors.md rule 2), for every canary and every 8-character substring of it; 0 occurrences on each platform |

## Preconditions

- C001-T-050, C001-T-067 and C001-T-081 done.

## Step outline (no production code)

1. Generate canaries for API key, bearer token, helper output, `env` option and `env` settings values.
2. Run the five runs through the SDK and the CLI; in the slow-helper run, check that the C001-REQ-0209 warning was captured before scanning.
3. Capture all outputs listed in C001-NFR-003 and scan for the canary and its 8-character substrings.
4. Run on Linux, macOS and Windows; archive the report.
5. URL user-info follow-up: add the URL canaries and the new runs of the row marked "URL user
   info" (through the SDK, three invalid base URLs and two refused connections; through the CLI
   app, two invalid base URLs and two refused connections), check that each run produced its
   ERR-CFG-016 or ERR-API-008 before scanning, and run on the three platforms after the O1 rows of
   C001-T-018.

## Verification

- `cargo test -p oxigent-it --test nfr003_canary`

## Done when

- [ ] 0 occurrences in every captured output on each platform (C001-DOD-016)
- [ ] The slow-helper run captured the C001-REQ-0209 warning on each platform
- [ ] URL user info, SDK: the three invalid-base-URL runs (base-URL option; `ANTHROPIC_BASE_URL` in the process environment; `ANTHROPIC_BASE_URL` in the `env` settings key) and the two refused-connection runs each produced their error and found 0 occurrences of the user-info canary on each platform
- [ ] URL user info, CLI app: the two invalid-base-URL runs (`ANTHROPIC_BASE_URL` in the process environment; `ANTHROPIC_BASE_URL` in the `env` settings key) and the two refused-connection runs each produced their error and found 0 occurrences of the user-info canary on each platform
- [ ] URL user info: the report names the commit and the green `ci` run
- [ ] Progress reported
