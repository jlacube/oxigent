---
id: "C001-T-131"
title: "Web-tool failure kinds, secondary usage per turn and the init tool list, as ratified"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-04"
status: done
depends_on: [C001-T-066]
implements: [C001-REQ-0617, C001-REQ-0620, C001-REQ-0625, C001-REQ-0627, C001-REQ-0629, C001-REQ-0635, C001-REQ-0717]
satisfies_ac: []
verified_by: [C001-TS-0687, C001-TS-0688, C001-TS-0689, C001-TS-0690, C001-TS-0691, C001-TS-0692, C001-TS-0693, C001-TS-0725]
components: [C001-COMP-013, C001-COMP-003, C001-COMP-004]
risk_refs: [C001-RISK-024, C001-RISK-025]
estimate: L
report: { commit: 9f8ff24, completed_at: 2026-12-02, notes: "WebSearch error-block rule (Q-websearcherr-01); TS-0687..0693 and TS-0725 pass; mock-api reset response" }
---

# C001-T-131 — Web-tool failure kinds, secondary usage per turn and the init tool list, as ratified

## Intent

P-01 ratified decisions that C001-M-04 took in code (Q-ratifycode-01, 10-spec questions-log
Round 18; hand-off §3) and amended one of them for WebSearch (Q-websearcherr-01, Round 22; critic
CR-43). This task writes their scenarios and makes the one code change the amendment implies: the
WebSearch tool reads the whole secondary response, keeps the search results when any arrived and
ignores error blocks; with no search result and an error block it returns an error result of kind
`network_failure`; `server_tool_unavailable` is left for HTTP 400 only (C001-IF-012 §11 "Error
blocks", "Failures of the request"). The other ratified rules (media-type text first, WebFetch
secondary failures as `network_failure`, the session ledger, the init tool list after the bare-deny
filter, the pinned search tool version, the WebFetch proxy failure text) stay as built and are only
tested here. C001-T-064, C001-T-065, C001-T-066 and C001-T-123 are done, so the scenarios run here;
C001-TS-0725 moves here from C001-T-043 because its new step reads the init message of the built-in
set.

- **Interfaces:** C001-IF-012 §1, §10 (order of the checks, secondary failures), §11; C001-IF-014 §6; `errors.md` ERR-TOOL-020, ERR-TOOL-022, ERR-TOOL-025.
- **Code change (Q-websearcherr-01):** `crates/oxigent-tools/src/web_search.rs` of C001-T-065, where the first error block now ends the call with `server_tool_unavailable` and drops the results received so far (about lines 220 to 225 at `c50e7b1`). C001-T-065 stays done; the change and its module-level test extension are this task's.
- **Scenarios and files (`60-test-plan.md` §4):**
  - C001-TS-0687 and C001-TS-0688 observe the tool result (C001-TC-065, `crates/oxigent-tools/tests/web_fetch_tool.rs`);
  - C001-TS-0690 (all five rows) and C001-TS-0692 observe the tool result and the recorded secondary request (C001-TC-066, `crates/oxigent-tools/tests/web_search.rs`);
  - C001-TS-0689 and C001-TS-0691 observe the query or a `Client` session (C001-TC-066, `crates/oxigent-it/tests/web_search.rs`);
  - C001-TS-0693 runs through `query()` with the proxy opt-in (C001-TC-108, `crates/oxigent-it/tests/web_fetch_proxy_paths.rs`, the file of C001-T-064);
  - C001-TS-0725 observes the first request and the init message (C001-TC-067, `crates/oxigent/tests/tool_set.rs`).
- **Not moved here:** C001-TS-0673 and the proxy row of C001-TS-0686 stay with C001-T-123, which wrote and ran them in `web_fetch_proxy_paths.rs` as built (`073ddd3`; its Targets and Verification name the file), so C001-TC-108 already has that extension.
- **A failing row other than C001-TS-0690:** a defect in the module of the task that built it (C001-T-064, C001-T-065, C001-T-066, C001-T-123), fixed there with its module-level test extended.
- **Size:** L. Eight scenarios, but a code change, a new test proxy that answers every `CONNECT` with 407, and tests in five files of three crates (`10-strategy.md` §6 sizing rule, "a large implementation").
- **DoD:** C001-DOD-001, C001-DOD-006.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-tools/src/web_search.rs` › reading of the secondary response (created by C001-T-065) | Read every event of the stream, so the usage of the whole response reaches the ledger (C001-REQ-0627); collect the search results of every `web_search_tool_result` block in either order and remember the `error_code` of the first error block (`unknown` when it has none); at the end return the results when at least one arrived, otherwise the error result of kind `network_failure` with the text `The search failed: <error_code>`; `server_tool_unavailable` only for the HTTP 400 answer (C001-IF-012 §11, ERR-TOOL-020, ERR-TOOL-025); a response with neither keeps `No results found.` |
| modify | `crates/oxigent-tools/tests/web_search.rs` › tests (created by C001-T-065) | C001-TS-0690: the HTTP 400 row, the changed row "an error block only" and the three new rows "an empty result block and two error blocks", "results, then an error block", "an error block, then results"; C001-TS-0692 (one declared server tool, type "web_search_20250305", name "web_search"); module-level: the usage of a response whose error block precedes later events is counted in full |
| modify | `crates/oxigent-tools/tests/web_fetch_tool.rs` › tests (created by C001-T-064) | C001-TS-0687 (body held back until the client closes: the media type decides before any body read) and C001-TS-0688 (HTTP 400, HTTP 500 on every attempt, reset connection) |
| modify | `crates/oxigent-it/tests/web_search.rs` › query-level tests (created by C001-T-065) | C001-TS-0689 (HTTP 500, HTTP 403, reset connection; result subtype success) and C001-TS-0691 (two turns of one `Client` session, usage per turn) |
| modify | `crates/oxigent-it/tests/web_fetch_proxy_paths.rs` › tests through `query()` (created by C001-T-064, extended by C001-T-123) | C001-TS-0693: the closed-port `HTTP_PROXY` row and the `HTTPS_PROXY` row with a test proxy that answers every `CONNECT` with 407; user information "u-canary" and "s3cret" written only in the test code |
| modify | `crates/oxigent/tests/tool_set.rs` › tests (created by C001-T-066) | C001-TS-0725 with the init-message step, for the bare and the scoped deny rule |

## Preconditions

- C001-T-066 done (through it C001-T-043, C001-T-064, C001-T-065 and C001-T-123).
- 10-spec G2 approved again after Rounds 17 to 22 (C001-IF-012 §11 "Error blocks" as written by Q-websearcherr-01).

## Step outline (no production code)

1. Write the five rows of C001-TS-0690 first; rows 2 to 5 fail against the code of `c50e7b1`.
2. Change the response reading of `web_search.rs` as the Targets row states: no early return on an error block, results and the first `error_code` collected over the whole stream, the outcome decided after the last event. Keep the HTTP 400 mapping to `server_tool_unavailable` with the API's message and every other request failure as `network_failure` naming the HTTP status where there is one.
3. Check that the tool's usage observation still sees every event, so the ledger of C001-T-065 receives the full usage and search count of a response that holds an error block (module-level test).
4. Write C001-TS-0692 on the recorded secondary request.
5. Write C001-TS-0687 so that the page server holds the body back: the test fails if the tool waits for the body before the header checks.
6. Write C001-TS-0688 and C001-TS-0689 per row; assert the kind and the leading text, and that no row is `http_status`.
7. Write C001-TS-0691 over two turns; the turn 2 result holds the secondary usage and search count, the turn 1 result none.
8. Write C001-TS-0693: add the test proxy that answers `CONNECT` with 407 next to the forwarding proxies of the file; assert kind `network_failure`, the prefix "Fetch failed: proxy 127.0.0.1: ", no request at the page server, no secondary request, and search the tool result, every query-stream item and every request recorded by `mock-api` for "s3cret" and "u-canary".
9. Move C001-TS-0725 into `tool_set.rs` with the init-message step; remove its copy from `decision_order.rs` if one exists, so it runs once.

## Verification

- `cargo test -p oxigent-tools --test web_search`
- `cargo test -p oxigent-tools --test web_fetch_tool --features oxigent-model/test-connector`
- `cargo test -p oxigent-it --test web_search`
- `cargo test -p oxigent-it --test web_fetch_proxy_paths`
- `cargo test -p oxigent --test tool_set`

## Done when

- [ ] C001-TS-0687 to C001-TS-0693 and C001-TS-0725 pass on Linux, macOS and Windows (C001-DOD-001, C001-DOD-006)
- [ ] A WebSearch response with results and error blocks returns the results in either order; an error block without any result gives `network_failure` with "The search failed: <first error_code>"; only HTTP 400 gives `server_tool_unavailable`
- [ ] The full usage of a response that holds an error block reaches the turn result (C001-REQ-0627; module-level test)
- [ ] C001-TS-0693 finds neither "s3cret" nor "u-canary" in any output it searches
- [ ] The existing scenarios of `web_search.rs`, `web_fetch_tool.rs`, `web_fetch_proxy_paths.rs` and `tool_set.rs` still pass
- [ ] Progress reported
