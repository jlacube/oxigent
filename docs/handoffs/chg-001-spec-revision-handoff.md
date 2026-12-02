# CHG-001 — hand-off to sdd-conductor: spec revision for the open defects

- **From:** the implementer (sdd-implement), after C001-M-04 (tag `v0.1.0-alpha.4`, merge `bd3ed79`).
- **To:** `architect:sdd-conductor`, for one spec revision (and the plan edits it implies) before
  C001-M-05 starts.
- **Date:** 2026-12-02.
- **P-01's instruction:** "before M-05, let's pause, and build a handoff file for sdd-conductor, to
  fix all defect through spec revision".

The defects are recorded in `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/change.md`
(`defects:`), each raised with `sdd defect add`. This file adds the evidence, the options and the
implementer's recommendation for each, the decisions already taken in code that the spec should
ratify, and the plan edits found during M-01 to M-04. Recommendations come first in each list;
the choices are P-01's.

## 1. Summary

| Defect | Ref | Blocks | Implementer recommendation |
|---|---|---|---|
| D-002 | C001-IF-015 (model table schema) | nothing blocked; T-010 uses the base Haiku tier | Extend the schema with optional fields |
| D-003 | C001-TS-01087 | **C001-T-018** | Scope the scenario to `oxigent`, exempt the protocol's own error types |
| D-005 | C001-TS-01074 | **C001-T-030** | Drop the 0.01/0.012 USD row |
| D-006 | C001-TS-0788 row 4 | **C001-T-046** (with D-007) | Use a Read outside the working directories |
| D-007 | C001-TS-0788 row 2 | **C001-T-046** (with D-006) | Replace with a call that reaches the callback, or drop |
| D-008 | C001-REQ-0749, C001-IF-011 §8/§9 | nothing blocked; known issue | Suggest both the lexical and the resolved rule |
| D-009 | C001-TS-02020, ERR-DIAG-009 | **C001-T-050** | Name the helper by its credential source |
| D-010 | C001-TS-0512, C001-IF-012 §9, C001-IF-011 §4.3 | **C001-T-051** | Strip `env` and its assignments for the exit-code rule |
| D-011 | C001-TS-0790, storage-layout §5 | nothing (fixed in code, `f254486`) | Ratify: blocking OS lock wait, 5 s deadline |

D-001 and D-004 are closed; D-004 still needs its plan edit (§4).

Status-check after the revision: C001-T-018, C001-T-030, C001-T-046, C001-T-050 and C001-T-051 go
back to the implementer, who finishes each against the revised text and reports it `done`.

## 2. Defects

### D-002 — the model table schema cannot express three facts (C001-IF-015)

- **Problem:** `model-table.schema.json` (`additionalProperties: false`) cannot hold (1) Haiku 5.5's
  prompt-length price tier (0.10/0.50 USD per MTok up to 100K prompt tokens, 0.50/2.50 above),
  (2) which models reject `thinking: disabled` (Opus 5.5, Sonnet 5.5, Fable 5.x; Opus 5 and Haiku
  5.5 only at effort high or below), which C001-REQ-0219 needs, (3) the review date that C001-T-010
  step 1 asks to record in the file.
- **Today:** the base Haiku tier only; the date lives in `data/README.md`. Affects C001-T-014 and
  C001-T-016 (cost and request assembly).
- **Options:** (a, recommended) add optional fields: `price_tiers` (threshold in prompt tokens with
  input/output prices), `thinking: { disabled: "accepted" | "rejected" | "up_to_effort_high" }`
  or similar, and a top-level `reviewed` date; (b) keep the schema and move the facts to code
  constants with a note in IF-015; (c) record only the review date now and the rest later.

### D-003 — C001-TS-01087 cannot hold for `oxigent-protocol` (blocks C001-T-018)

- **Problem:** TS-01087 requires every public function returning `Result` in `oxigent` **and**
  `oxigent-protocol` to use the public error enum `oxigent::Error`. C001-IF-002 itself declares
  `Message::from_json -> Result<Message, ProtocolError>` and `FromStr for PermissionRule` with
  `Err = RuleParseError`, and `oxigent-protocol` cannot depend on `oxigent` (C001-CON-12,
  dependency direction).
- **Options:** (a, recommended) scope the scenario to the `oxigent` crate's public functions and
  exempt the protocol crate's own error types, which convert into `oxigent::Error` with `From`;
  (b) scope it to inherent functions only; (c) move the protocol errors into a shared error crate
  (architecture change, not recommended).
- **P-01 so far (2026-11-30):** "Continue, fix spec later"; T-018 stays blocked until the scope is decided.

### D-005 — a row of C001-TS-01074 contradicts C001-TS-01065 (blocks C001-T-030)

- **Problem:** the row "a budget of 0.01 USD spent at 0.012 USD" expects the next request to hold the
  synthetic tool result, but C001-REQ-0134 / C001-TS-01065 refuse a turn with 0 requests once the
  budget is spent, so there is no next request.
- **Options:** (a, recommended) drop the row (TS-01065 already covers the spent budget); (b) observe
  the synthetic result in the result message or the session transcript instead of a request.
- **P-01 so far (2026-11-30):** "Continue, fix spec later".

### D-006 and D-007 — two rows of C001-TS-0788 never reach the permission callback (block C001-T-046)

- **D-006 (row 4, `blockReadsOutsideWorkingDirectories`):** the Read of `/work/proj/a.txt` is inside
  the working directories, so the built-in read approval (C001-REQ-0740, step 5 of C001-REQ-0715)
  approves it before the ask outcome; the callback is never asked and no changed input can arise.
  **Recommendation:** use a Read outside the working directories (for example `/work/other/a.txt`)
  or put the path under an ask rule.
- **D-007 (row 2, a deny rule in `bypassPermissions`):** the Bash call `make test` is approved by
  `bypassPermissions` at step 3 of C001-REQ-0715 (C001-REQ-0706) before the ask outcome.
  **Recommendation:** replace the row with a call that reaches the callback (mode `default`, no
  matching rule), or drop it; the deny-rule behaviour in bypass mode is covered elsewhere.
- **Today:** the guards of both rows are checked on the engine; T-046 is otherwise complete.

### D-008 — suggested rules name the lexical path only (C001-REQ-0749)

- **Problem:** C001-IF-011 §9 suggests Read and Edit rules with the lexical form of the path, but §8
  approves a call only when both the lexical and the resolved form match an allow rule (the
  stricter outcome). For a path whose forms differ (a symbolic link, macOS `/var` to
  `/private/var`, Windows 8.3 short names) accepting the suggestion does not approve the same call,
  against C001-REQ-0749.
- **Options:** (a, recommended) suggest both forms when they differ (two rules in one update);
  (b) let §8 approve on the lexical form for rules that came from a suggestion (weakens the
  stricter-outcome rule); (c) accept and document as a known limitation.

### D-009 — ERR-DIAG-009 text vs the C001-TS-02020 canary (blocks C001-T-050)

- **Problem:** `errors.md` words warning `auth.key_helper_slow` as "key helper <command> took longer
  than 10 s", naming the command; C001-TS-02020 runs the helper `sleep <seconds>; echo
  key-slow-9d1e` and requires that no diagnostic record contains `key-slow-9d1e`, which the
  command text holds.
- **Options:** (a, recommended) the warning names the helper by its credential source
  (`option:key_helper`, `settings:apiKeyHelper`), never the command (a command line can carry
  secrets); (b) keep the text and change the scenario's canary so it is not in the command.
- **P-01 (2026-12-02):** "fix later". The key helper is built and in use (C001-T-050 code is merged);
  only this row is open.

### D-010 — `env FOO=1 diff …` and the exit-code rule (blocks C001-T-051)

- **Problem:** C001-TS-0512 lists `env FOO=1 diff file.txt other.txt` as a command whose exit status 1
  is a valid result. C001-IF-012 §9 decides the exit-code rule of C001-REQ-0506 on the first
  subcommand after the stripping of C001-IF-011 §4.3, which explicitly does not strip `env`, so the
  command name is `env` (not listed) and the result is an error.
- **Options:** (a, recommended) §9 strips `env` and its `NAME=value` assignments (and no `env`
  options) for the exit-code rule only, leaving the permission analysis of §4.3 unchanged;
  (b) drop the row.
- **P-01 (2026-12-02):** "fix later".

### D-011 — update-lock starvation (C001-TS-0790; fixed in code)

- **Problem:** storage-layout §5 had update locks retry `try_lock` every 50 ms for up to 5 s. A writer
  saving back to back released and re-took the lock before the waiter's next attempt; on the
  Windows runner 50 saves took longer than 5 s, so the waiter timed out and an update was lost (6 CI
  failures of C001-TS-0790).
- **P-01 (2026-12-02):** "make waiting writers take turns fairly, or use a blocking lock wait".
- **Code (`f254486`, in `v0.1.0-alpha.4`):** one `try_lock`; when held, the blocking OS lock on a
  helper thread under the same 5 s deadline; on timeout the helper drops the lock as soon as it
  gets it. The 50 ms constant is gone.
- **Spec edit:** storage-layout §5 "Update locks" and C001-IF-010 §5 wording: "waits for the
  exclusive lock (a blocking wait in the operating system's lock queue) for up to 5 s". C001-TS-0790
  stays as written. Then close D-011.

## 3. Decisions taken in code that the spec should ratify

| Item | Where in the spec | What the code does | Commit |
|---|---|---|---|
| WebSearch server tool version (C001-IF-014 §6 "verify", C001-ADR-001 follow-up 2) | IF-014 §6 | Pins `web_search_20250305`. Checked against the live docs on 2026-12-01: `web_search_20260209` adds dynamic filtering, runs code server-side and exists only on some models; the secondary request goes to whatever model the query uses | `c50e7b1` |
| Header-check order, media type vs content coding (`10-spec/90-critic-report.md` CR-42, plan critic CR-17) | IF-012 §10 | A response refused for both gets the media-type text ("Content type <type> is not supported.") | `073ddd3` |
| Failure kinds of secondary requests | IF-012 §10, §11; `errors.md` | WebFetch secondary failure: `network_failure` naming the HTTP status; WebSearch: HTTP 400 → `server_tool_unavailable` with the API's message, other failures → `network_failure` | `2a0797d`, `c50e7b1` |
| WebFetch proxy failure text | `errors.md` ERR-TOOL-020 | `Fetch failed: proxy <host>: <cause>` | `073ddd3` |
| Allow-rule star check vs grammar (C001-REQ-0720 with IF-011 §2) | IF-011 §2 | The star check runs on the rule text before the grammar: allow `Web*` is ignored with a warning (TS-0729), deny or ask `Web*` is a parse error; only `*` is a tool name | M-03 |
| Usage of secondary requests (C001-REQ-0627) | architecture (COMP-004/COMP-013) | A session-level ledger (`oxigent_core::session::ledger`) carries secondary usage into the run and numbers turns for the WebSearch cap | `c50e7b1` |
| Built-in definitions and bare deny rules (C001-REQ-0717) | IF-012 §1 | Deny filter applied after every built-in is registered; definitions in the reference order, then custom tools; the init message lists the offered tools | `2836fa8` |

## 4. Open spec questions recorded in `docs/dependencies.md` ("Spec questions raised during implementation")

Each needs a yes/no in the revision, or a note that it stands as implemented:

1. C001-IF-002 §1 ("unknown fields are ignored") vs C001-REQ-0118 (lossless round trip): message-level
   structs keep unknown fields; content blocks, `Usage`, `ModelUsage`, `ImageSource`,
   `ToolResultBlock`, `CompactMetadata`, `PermissionDenial` drop them.
2. C001-IF-002 §1 ("`None` fields are omitted") vs C001-IF-003 (required nullable
   `parent_tool_use_id`, `status`): the code writes `null` per the schema.
3. `ToolResultContent` has no unknown variant; an unknown item reads as `UserContentBlock::Unknown`.
4. C001-T-007 names a "mode change" system message that C001-IF-002 §4 does not define.
5. `DiagnosticCode` closed enum added (C001-IF-002 §7 has only `code: Option<String>`); §7 values
   have no serde form.
6. C001-IF-011 §2 does not say how parentheses inside a specifier are handled (`Bash(echo ( )`).

## 5. Plan edits (20-plan)

| Item | Edit |
|---|---|
| D-004 (closed) | Move C001-TS-01026 from C001-T-028's `verified_by` to C001-T-030 (it runs in `crates/oxigent/tests/interrupt.rs`) |
| C001-TC-065 | The rows that observe the query (C001-TS-0634 result subtype, C001-TS-0640, C001-TS-02094) run in `crates/oxigent-it/tests/web_fetch_query.rs`; `oxigent-tools` tests cannot reach the facade |
| C001-TC-108 | Also holds the proxy rows C001-TS-0673 and C001-TS-0686 (`crates/oxigent-it/tests/web_fetch_proxy_paths.rs`) |
| C001-T-065 | WebSearch query-level rows (C001-TS-0601, 0602, 0648 subtype, 0651) in `crates/oxigent-it/tests/web_search.rs`; the ledger lives in `crates/oxigent-core/src/session/ledger.rs` (target named `result.rs`) |
| C001-T-066 | Registration lives in `crates/oxigent/src/start.rs` (target named `tools.rs`); descriptions in `crates/oxigent-tools/src/descriptions/*.txt` with `version:` headers; C001-TS-03034 runs through the dispatcher in `crates/oxigent-tools/tests/tool_classes.rs` |
| Dependencies | `rcgen` 0.14.10 (ring backend, dev-dependency of `oxigent-it`) added by C001-T-064 for the TLS page server; recorded in `docs/dependencies.md` |
| Status warnings | `sdd` warned that C001-T-058 was reported done before C001-T-051, and C001-T-066 before C001-T-051 and C001-T-065 (dependencies counted satisfied per P-01's "fix later" decisions) |

## 6. After the revision

1. The conductor records the decisions (questions log), revises 10-spec (and 20-plan where §5
   applies), runs lint and trace, and presents G2 (and G3 if the plan changed) to P-01.
2. Close each defect with its resolution through the sdd CLI.
3. Hand back to the implementer: finish C001-T-018, C001-T-030, C001-T-046, C001-T-050 and
   C001-T-051 against the revised text, adjust the code for any decision that differs from §3,
   then start C001-M-05 on a new branch from `main`.
