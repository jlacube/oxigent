# CHG-001 — Scenario-wording sweep of the 22 open tasks (2026-12-06)

P-01 asked for it ("Sweep all 22 tasks") after D-049. Three read-only critic runs checked every
scenario, test case and NFR or DoD item of the open tasks for six fault classes: 1 an order that
nothing enforces, 2 timing taken for granted, 3 platform, 4 environment taken for granted, 5 a value
that cannot be checked, 6 a contradiction or a step that no task can build. Placement was not
re-checked (D-046 sweep). Paths below are relative to `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/`.

Totals: 57 findings — 1 blocker, 39 major, 17 minor (SW-B-18 and SW-C-19 are the same finding).
**Owner:** `spec` = fixed in the 10-spec revision; `plan` = fixed in the 20-plan revision after it.

## P-01 decisions (2026-12-06)

| Question | Answer | Applies to |
|---|---|---|
| Q-evalratio-01 | Share of oracle's (Recommended) — of the scenarios the oracle completes, the share the runtime also completes | SW-C-01: C001-NFR-016 metric line; C001-T-111, 60-test-plan §6 |
| Q-oraclebudget-01 | Ceiling, both on key (Recommended) | SW-C-02: both sides bill the API key; cost estimate before each dispatch; stop at the ceiling |
| Q-oracleceiling-01 | $80 total (Recommended) | SW-C-02: one shared $80 ceiling for all C001-M-07 real-API runs; C001-RISK-015 trigger |
| Q-panichook-01 | Hook ignores boom (Recommended) | SW-B-14: C001-TS-01090 |
| Q-maxturnszero-01 | Build error, 0 panics (Recommended) | SW-B-15: C001-TS-01090 |
| Q-helpertimeout-01 | 11 s slow helper (Recommended) | SW-B-06: C001-NFR-003 method; C001-T-091 fixture |
| Q-semverminor-01 | --release-type minor (Recommended) | SW-B-18 / SW-C-19: C001-TS-01042; C001-T-095 |
| Q-msrvdrift-01 | At release (Recommended) | SW-B-22: C001-NFR-010 threshold; C001-T-095 release record |

## A — CLI tasks (C001-T-085, T-086, T-087, T-106)

| ID | Sev | Owner | Refs | Fault and fix |
|---|---|---|---|---|
| SW-A-01 | major | spec (+plan TC-079) | C001-TS-1241, 1297, 1248, 1243, 1263 | `<home>` paths in trust questions, trust records and the TS-1263 environment block are compared canonical (oxigent-api.md:573, storage-layout.md:105); `<home>` is under `/var` (macOS) or holds 8.3 names (Windows). Fix: one CAP-12 preamble rule "expected `<home>`-based paths mean the canonical absolute path", or write "the canonical absolute path of …" in each step (TS-1319 already does). |
| SW-A-02 | major | spec | C001-TS-1316, 1317 | "Both forms" (permission-rules.md:1616) adds a second rule for a non-canonical path, so "exactly the line …" fails on macOS and Windows. Fix: the calls name the canonical path; expect that form. |
| SW-A-03 | major | spec | C001-TS-1325 | Message quotes the canonical recorded cwd. Fix: expect "resume: <canonical path of <home>/gone> does not exist or is not a directory". |
| SW-A-04 | major | spec | C001-TS-1235 | No step creates the no-suggestion state (same call as TS-1234, which gets a suggestion). Fix: Given "the user settings file holds the ask rule "Bash(rm -rf build)"" (C001-REQ-0772). |
| SW-A-05 | major | spec | C001-TS-1253 row `plan` | `plan` mode is out of CHG-001: usage error, exit 2, so "a.txt holds old" passes without a run. Fix: replace with `dontAsk` (expected `old`), or move `plan` to the usage-error rows. |
| SW-A-06 | major | spec (+plan TP §4.6 @unix list, T-086 Done-when) | C001-TS-1246 | Symbolic-link Given is Unix-only, scenario untagged. Fix: `@unix`, or a Windows directory-junction variant (as TC-114). |
| SW-A-07 | major | spec (+IF-014 §2) | C001-TS-1334 row `http_proxy` | Windows environment names are case-insensitive; "the other three unset" includes `HTTP_PROXY`. Fix: state that on Windows the variable is stored under exactly the row's name and "the other three" means the other names; same rule in C001-IF-014 §2 (messages-api-usage.md:57). |
| SW-A-08 | major | spec | 30+ scenarios of the four tasks (see critic list: TS-1224, 1234–1239, 1241–1249, 1265–1267, 1275, 1277–1279, 1297, 1298, 1303, 1304, 1310, 1313, 1314, 1317, 1318, 1324, 1326, 1327) | Givens script no answer to the request after the call; the mock then returns HTTP 500 and the SDK retries ~190 s. TS-1244 "make" and TS-1238 later run depend on unscripted Bash calls. Fix: CAP-12 preamble rule "after its scripted responses the mock answers each request with the end_turn text "OK""; script the "make" and "npm test" calls. |
| SW-A-09 | minor | spec | C001-TS-1239, 1263, 1266 | `<home>/other`, `<home>/elsewhere` never created. Fix: add "the directory … exists". |
| SW-A-10 | minor | spec | C001-TS-1215, 1223, 1252, 1274 | "the error text" has no value. Fix: name the mock's error message and expect it (as TS-1292). |
| SW-A-11 | minor | spec | C001-TS-1248, 1327 | TS-1248 states no settings content; TS-1327 never enters "Q2". Fix: state the settings; add "enters "Q2" after the first result". |
| SW-A-12 | minor | spec | C001-TS-1253 row `acceptEdits` | Edit with no prior Read depends on the default model's prior-read flag. Fix: add a Read call for "a.txt" before the Edit. |

## B — NFR tasks (C001-T-089 to T-095)

| ID | Sev | Owner | Refs | Fault and fix |
|---|---|---|---|---|
| SW-B-01 | major | plan | TC-091; C001-TS-1001, 03032 | Scenarios contradict the NFR-001 method data. Fix: drop them from T-089 and TC-091 (they run in C001-T-074, T-113). |
| SW-B-02 | major | spec (NFR-001) + plan TC-091 | C001-NFR-001 | Criterion samples are batch means, so no per-step p95 exists. Fix: state "p95 over the criterion samples, each a batch mean" (or record each step to a side file). |
| SW-B-03 | major | plan | TC-092; C001-TS-01071, 01077, 0534 | Scenarios contradict the TC-092 data. Fix: drop TS-01071, 01077 (run in C001-T-030); name only the interrupt and cancel rows of TS-0534. |
| SW-B-04 | major | plan | TC-092, T-090, ci.yml:349 | `nfr002_latency` not ignored, runs in debug/coverage jobs. Fix: 50-run loop `#[ignore = "nfr"]` plus a smoke run; `-- --ignored` on both steps in T-090 Targets. |
| SW-B-05 | major | plan | TC-092 | Windows PID poll via `tasklist` costs more than 10 ms. Fix: a safe check with known resolution; state the tolerance in TC-092. |
| SW-B-06 | major | spec (NFR-003) + plan T-091 | C001-NFR-003 | No key-helper timeout exists. P-01: 11 s slow-helper run capturing the C001-REQ-0209 warning. |
| SW-B-07 | minor | plan | TC-093; C001-TS-02001, 02003, 02014 | Literal values vs random canaries. Fix: drop from TC-093 (run in T-115, T-050). |
| SW-B-08 | major | plan | TC-094; C001-TS-0664 | Forwarding proxy vs refusing recording proxy. Fix: drop from T-092 and TC-094 (runs in T-064). |
| SW-B-09 | minor | plan | T-092 step 3 | Proxy connection itself appears. Fix: connections to the proxy address are expected; proxied requests count by target host. |
| SW-B-10 | major | plan | TC-096, T-093, ci.yml:356 | 200-run kill loop never runs (no `--ignored`). Fix: T-093 Target for `-- --ignored`; Done-when checks 200 kills per platform. |
| SW-B-11 | minor | plan | T-093 | bin target cannot use dev-dependencies. Fix: manifest change in Targets, or re-run the test binary as the child. |
| SW-B-12 | minor | spec (CAP-09 conventions) | C001-TS-0922 | `/tmp` under Git Bash is %TEMP%. Fix: state the marker mapping (resume.rs:748) in the CAP-09 conventions. |
| SW-B-13 | minor | plan | TC-096; C001-TS-0911 | Unix-only scenario in an OS3 case. Fix: keep it only in TC-095 and TC-068. |
| SW-B-14 | **blocker** | spec | C001-TS-01090 row "boom" | Hook counts the handler's own panic. P-01: the hook ignores the boom handler's own panic. |
| SW-B-15 | major | spec | C001-TS-01090 row max_turns 0 | Options rejected at build (C001-REQ-0135). P-01: building returns the typed configuration error; panic count 0. |
| SW-B-16 | minor | plan | TC-097 | Shell-path row is an ordinary Bash call on Linux. Fix: child process with missing `SHELL` and PATH without bash; expect shell-not-found. |
| SW-B-17 | minor | plan | T-094 | `PROPTEST_CASES` not set in CI. Fix: `ProptestConfig::with_cases(10_000)` in code. |
| SW-B-18 | major | spec + plan T-095 | C001-TS-01042 | No "minor" verdict; probe hidden. P-01: `--release-type minor` reports no failure; probe variants visible under the cfg. (= SW-C-19) |
| SW-B-19 | minor | plan | T-095 | Rustdoc JSON toolchain and tool version unnamed. Fix: name the toolchain, pin cargo-semver-checks. |
| SW-B-20 | minor | plan | TC-001 | Compile-fail `.stderr` across toolchains. Fix: run on one pinned toolchain. |
| SW-B-21 | major | spec | C001-TS-01055 | "every non-oracle scenario" vs hooked helpers only. Fix: Given "the results the Linux coverage run records" (plan lists the helpers). |
| SW-B-22 | major | spec (NFR-010) + plan T-095 | C001-NFR-010 | Equality drifts at the next stable. P-01: checked at release and recorded in the release record; msrv job tests the declared version. |
| SW-B-23 | minor | plan | C001-NFR-012, coverage job | Doctests not in coverage. Fix: add a nightly `--doctests` coverage run (spec unchanged). |

## C — Oracle, evaluation, docs and release (C001-T-096 to T-099, T-101, T-107 to T-112)

| ID | Sev | Owner | Refs | Fault and fix |
|---|---|---|---|---|
| SW-C-01 | major | spec (NFR-016 metric) + plan T-111, TP §6 | C001-NFR-016, C001-DOD-031 | Two formulas. P-01: share of the oracle's completed scenarios that the runtime also completes. |
| SW-C-02 | major | plan (+RISK-015) | T-096, T-097, T-107–T-112 | No spend ceiling. P-01: both sides on the API key; estimate before dispatch; stop at the shared $80 ceiling. |
| SW-C-03 | major | plan | T-096, T-097 | Oracle uses the operator's Claude Code config and drifting version. Fix: empty config directory and temporary home per run, auto-update off, stop unless `claude --version` prints 2.1.332, record it. |
| SW-C-04 | major | plan | driver format; T-107, T-108 | One run, no check the model made the call. Fix: check each side's transcript for the named call; up to N retries; outcome "precondition not reached" (neither match nor defect). |
| SW-C-05 | major | plan | T-096 | No forwarding recording gateway or approval probe. Fix: add both to T-096 Targets (header values redacted). |
| SW-C-06 | major | plan | TS-02016 driver | Environment key outranks the helper. Fix: driver removes `ANTHROPIC_API_KEY`/`ANTHROPIC_AUTH_TOKEN`; gateway canned response with dummy key, or records header names and a fingerprint. |
| SW-C-07 | major | spec (TS-03046) + plan T-107 | C001-TS-03046, 02070 | Oracle exposes custom tools only via MCP. Fix: TS-03046 records the SDK's real-API outcome with "no oracle counterpart"; MCP `echo` fixture in T-107. |
| SW-C-08 | major | plan | TS-0637 driver | Local page server refused on both sides. Fix: public HTTPS URLs for pdf and png, recorded in the parity note. |
| SW-C-09 | major | plan | TS-0474 driver | Copy resets modification times. Fix: per-side setup hook sets and checks them. |
| SW-C-10 | major | spec | C001-TS-04506 | Fresh session has far more than 32 000 tokens free. Fix: Given names a file whose estimate exceeds the configured threshold (e.g. W/dump.txt of TS-04505 with `autoCompactWindow` 100000). |
| SW-C-11 | major | plan | T-096 Grep golden run | No rg command line, version, order rule. Fix: state the rg flags, pin rg, normalise paths, compare sorted sets, list masked differences. |
| SW-C-12 | major | plan | ev13, ev14 | Threshold floor is 100 000. Fix: threshold exactly 100 000 and size the tasks to need more reads, or record compaction separately from completion. |
| SW-C-13 | major | plan | T-097 format | Check gets no side or transcript path. Fix: pass both; name each side's compact-boundary record. |
| SW-C-14 | major | plan | ev04, ev05, ev17, ev19 | Exact compare of model-written text. Fix: normalisation rules; prove each check on several solved variants. |
| SW-C-15 | major | plan | ev06 | "no 0.2.x" fails a correct CHANGELOG. Fix: apply to Cargo.toml, README.md and the top entry only. |
| SW-C-16 | major | plan | ev08, ev19 | Embedded `.git` cannot be committed. Fix: setup script or git bundle; fixed author and dates; derive the expected hash from the copy. |
| SW-C-17 | major | plan | T-096, T-097, T-109, T-110 | No LF rule for `oracle/`, `eval/`. Fix: `.gitattributes` `oracle/** text eol=lf`, `eval/** text eol=lf`; hashes from the fresh copy; name the operator platform. |
| SW-C-18 | major | spec (DOD-034) + plan T-098 | C001-DOD-034 | rustdoc does not check links to `docs/`, `schemas/`; nothing is "published". Fix: link check over the built HTML; DOD-034 says "the built crate documentation". |
| SW-C-19 | — | — | C001-TS-01042 | Same as SW-B-18. |
| SW-C-20 | minor | plan | TC-100, TC-101 | Mock-only scenarios listed in eval/doc cases. Fix: "runs no scenario step; the scenarios run in TC-0xx". |
| SW-C-21 | minor | plan | T-112, T-101 | Partial re-runs; no waiver path. Fix: "re-run all 20 scenarios, 3 runs per side"; waiver record for DOD-031 at the implementation gate if P-01 accepts a miss. |
| SW-C-22 | minor | spec (DOD-035) | C001-DOD-035 | "release date" undefined before the tag. Fix: "on the date of the review, at most N days before the `v0.1.0-alpha.7` tag", re-checked at tagging. |

## Checked without findings

Recorded in the three critic hand-backs (conductor session 2026-12-06); among them C001-TS-1237,
1240, 1276, 1247, 1299, 1300, 1319, 1328, 1211, 1257, 1258, 1260, 1268–1273, 1292, 1306, 1308,
1335, 1311, 1312, 1280, 1289, 0603, 0661, 0837, 1130, 01015, 0939; C001-NFR-007, -014;
C001-DOD-013, -017, -021, -032, -033, -036.
