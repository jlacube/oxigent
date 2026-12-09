---
id: "C001-SPEC-ERRORS"
artifact: spec/error-catalogue
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Error catalogue

Rust shapes: `oxigent::Error`, `ConfigErrorKind` and `InvalidInputKind` (C001-IF-001 §13), `ToolErrorKind` and
`AssistantErrorCategory` (C001-IF-002). `Error::code()` returns the code of §1. Messages never
contain a secret value (C001-NFR-003); `<…>` marks inserted values.

**URLs in texts** (Q-dod017obs-01, answered by P-01 in Round 57 of the 10-spec questions log, "Fix
both"; C001-DOD-017 review record, observation O1). Scope: the texts the runtime composes, that is
the messages of this catalogue, the message of a diagnostic record (C001-IF-001 §12) and the
`Debug` of public options types (`Options`, C001-IF-001 §3), and the library error texts it inserts
into them: `<cause>` of ERR-TOOL-020 and a connection failure that names the request URL (§3,
ERR-API-008). In these texts every URL shows its user info as `***@`, by one of the two rules
below; the text outside the part a rule replaces is shown as it is. The rules apply where the
text is made, before the text reaches an error value (its `Display` and `Debug`), a message, a
tool result, a transcript or a diagnostic sink, so the CLI app's standard-error lines
(ERR-CLI-003) show the masked form too. Output of a command or tool carried in a result passes
through unchanged: a Bash command's output, that of a failed command included (ERR-TOOL-019), file
and page content, and custom tool results, the handler's error text of ERR-TOOL-007 included. The
user info is found in the text, without parsing the URL:

1. **The `<url>` of ERR-CFG-016** (value-wide; the value is invalid by definition). When the
   rejected value holds an `@`, everything from the end of a leading `<scheme>://` (`<scheme>`: a
   letter, then any number of letters, digits, `+`, `-` or `.`), or from the value's first
   character when it does not start with one, up to and including the value's last `@` is
   replaced by `***@`. A value without `@` is shown unchanged. `https://user:p@ss@api.example.com/v1` is shown as
   `https://***@api.example.com/v1`, `ftp://u:p q@x` (a space in the password) as
   `ftp://***@x`, `http//u:p@x`, `http:/u:p@x` and `//u:p@x` as `***@x`,
   `u:p@h/v1?next=https://x` as `***@h/v1?next=https://x`, `user:p@ss@proxy.local:3128` as
   `***@proxy.local:3128`.
2. **Every other URL of these texts** (`://` rule). A URL starts at a scheme followed by `://`
   (`https://`, `ftp://`). Its authority runs from there to the first `/`, `?`, `#` or white
   space, or to the end of the text. When the authority holds an `@`, the authority up to and
   including its last `@` is the user info and is replaced by `***@`:
   `https://user:pass@api.example.com/v1` is shown as `https://***@api.example.com/v1`. An
   authority without `@` is shown unchanged. Text without `://` is not matched: no generic
   `user:pass@` pattern runs over all texts, so an e-mail address or a `git@host:` form in a
   library error text keeps its form.

## §1 SDK errors (`oxigent::Error`)
| Code | Condition | Message | Fix | Spec |
|---|---|---|---|---|
| ERR-CFG-001 | `max_turns` is 0 (`ConfigErrorKind::InvalidMaxTurns`) | `max_turns must be at least 1; leave it unset for no limit` | Set a value ≥ 1 or unset it | C001-REQ-0135 |
| ERR-CFG-002 | Budget not finite or ≤ 0 (`InvalidBudget`) | `max_budget_usd must be a finite number greater than 0, got <value>` | Set a positive budget or unset it | C001-REQ-0135 |
| ERR-CFG-003 | Budget set, model or fallback has no price (`MissingPrice`) | `max_budget_usd needs a price for model <model>, which the model table does not list` | Remove the budget or use a priced model | C001-REQ-0136 |
| ERR-CFG-004 | Working or added directory missing or not a directory (`DirectoryNotFound`); also, at `build()` with `cwd` unset, a process current directory that cannot be read, for example removed on Linux (`option` is then `cwd` and `<path>` is `.`, C001-IF-001 §3); also, at session start, the working directory recorded in the transcript of the session to resume or continue (`option` is then `resume` or `continue_session`, C001-IF-001 §10); also the working directory captured at `build()` when it no longer exists at a call of `list_sessions` or `recent_exchanges` (`option` is then `cwd`, C001-IF-001 §10) | `<option>: <path> does not exist or is not a directory` | Create the directory or fix the path; for a removed current directory, change to an existing one; for a resumed session, restore its recorded directory | C001-REQ-0147, C001-REQ-0148, C001-REQ-0929, C001-REQ-0944 |
| ERR-CFG-005 | Fallback equals the model or another fallback (`DuplicateFallback`) | `fallback model <model> repeats the model or another fallback` | Remove the duplicate | C001-REQ-0213 |
| ERR-CFG-006 | Custom tool name does not match the pattern (`InvalidToolName`) | `tool name <name> must match ^[a-zA-Z0-9_-]{1,64}$` | Rename the tool | C001-REQ-0302 |
| ERR-CFG-007 | Two custom tools share a name (`DuplicateToolName`) | `tool name <name> is registered twice` | Rename one tool | C001-REQ-0302 |
| ERR-CFG-008 | Custom tool uses a built-in name (`ReservedToolName`) | `tool name <name> is a built-in tool name` | Rename the tool | C001-REQ-0302 |
| ERR-CFG-009 | Input schema invalid (`InvalidInputSchema`) | `input schema of tool <tool> is invalid: <reason>` | Use an object schema in JSON Schema 2020-12 or draft-07 | C001-REQ-0303, C001-REQ-0325, C001-REQ-0326 |
| ERR-CFG-010 | Tool selection names an unknown tool (`UnknownTool`) | `unknown built-in tool <name>; known: Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch` | Fix the name | C001-REQ-0314 |
| ERR-CFG-011 | A rule in options or programmatic settings does not parse (`InvalidRule`); also a `RuleParseError` of `oxigent-protocol` converted with `From`, `option` then `permission_rule` (C001-IF-001 §13; Q-errscope-01) | `invalid permission rule <rule>: <reason>` | Follow C001-IF-011 §2 | C001-REQ-0725, C001-REQ-0144 |
| ERR-CFG-012 | Programmatic settings JSON does not parse or has a wrong-typed key (`InvalidSettings`) | `invalid settings: <reason>` | Fix the JSON per C001-IF-007 | C001-REQ-0821 |
| ERR-CFG-013 | Continue and resume both set (`ConflictingSessionOptions`) | `continue_session and resume exclude each other` | Set only one | C001-REQ-0910 |
| ERR-CFG-014 | Fork without continue or resume (`ForkWithoutSession`) | `fork_session needs continue_session or resume` | Add one of them | C001-REQ-0923 |
| ERR-CFG-015 | Compaction threshold below 100 000 (`CompactionThresholdTooLow`) | `compaction_threshold must be at least 100000 tokens, got <value>` | Raise the value | C001-REQ-1017 |
| ERR-CFG-016 | Non-empty base URL that is not an absolute http or https URL (`InvalidBaseUrl`): the `base_url` option at `build()`, or `ANTHROPIC_BASE_URL` at session start when the option is not set (`option` is then `ANTHROPIC_BASE_URL`) | `<option or variable>: <url> is not an absolute http or https URL` (`<url>`: the rejected value masked value-wide, "URLs in texts" above, rule 1; `InvalidBaseUrl::url` holds that masked form, C001-IF-001 §13) | Fix the URL, or unset it for the default | C001-REQ-0236, C001-REQ-0237; Q-dod017obs-01 |
| ERR-CFG-017 | Unsupported permission mode (`UnsupportedPermissionMode`) | `permission mode <mode> is not supported; use default, acceptEdits, dontAsk or bypassPermissions` | Use a supported mode | C001-REQ-0701 |
| ERR-CFG-018 | Retry policy inconsistent (`InvalidRetryPolicy`): maximum backoff shorter than initial backoff, or header timeout 0 | `invalid retry policy: <reason>` | Initial backoff ≤ maximum; header timeout > 0 | C001-REQ-0235 |
| ERR-CFG-019 | `Thinking::Enabled` budget below 1024 tokens (`InvalidThinkingBudget`) | `thinking budget must be at least 1024 tokens, got <value>` | Raise the budget | C001-REQ-0238 |
| ERR-CFG-020 | `env` or `env_unset` name empty or containing `=` or NUL, or `env` value containing NUL (`InvalidEnvName`) | `invalid environment variable entry <name>` (the value is never shown) | Fix the name or value | C001-REQ-0526 |
| ERR-CFG-021 | Proxy-value configuration error (`UnsupportedProxyValue`; `option` is the variable's name as set): a non-empty value of `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY` or `http_proxy` in the merged environment is not an absolute `http` or `https` URL with a host, a value without a scheme such as `proxy.local:3128` included (C001-IF-014 §2 "Proxy value check"; Q-proxyscheme-01, Q-proxyscheme-02, Q-proxyscheme-03). Never retried (C001-IF-014 §7) and no request is sent. At session start it is a start failure (C001-IF-001 §2; the CLI app reports it as ERR-CLI-003); after a turn-start reload (C001-REQ-0836) it ends that turn before its first request as `turn_setup_failed` with this message in `errors` (C001-REQ-0145); WebFetch's opt-in proxy path gives this error, never ERR-TOOL-020 | `<variable>: the value is not an http or https URL` (the value is never shown, it can hold credentials) | Set the variable to an `http://` or `https://` proxy URL, or unset it | C001-REQ-0239, C001-REQ-0240, C001-REQ-0634, C001-REQ-0629, C001-NFR-003; URL rule as in C001-REQ-0237 |
| ERR-INP-001 | Image of a user message given to `query()` or `Client::send` with empty data or data that is not valid base64 (RFC 4648 §4 standard alphabet, `=` padding, no white space) (`Error::InvalidInput`); the message is not added to the session | `user message <id> rejected: image block <n> has empty data` / `user message <id> rejected: image block <n> is not valid base64` | Encode the image as standard base64 | C001-REQ-0153 |
| ERR-INP-002 | A `ProtocolError` of `oxigent-protocol` (a JSON value that `Message::from_json` rejects) converted into `Error::Protocol` with `From`; no function of `oxigent` returns it itself (C001-IF-001 §13; Q-errscope-01, defect D-003) | `invalid message JSON: <reason>` | Fix the JSON per C001-IF-003 | C001-REQ-0144 |
| ERR-AUTH-001 | No credential source set at start (`MissingCredential`) | `no credential found; set an API key, a bearer token or a key helper (options), ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY, or apiKeyHelper in settings` | Provide a credential | C001-REQ-0206, C001-REQ-1205 |
| ERR-PERM-001 | `bypassPermissions` requested without the bypass opt-in (`BypassNotAllowed { NoOptIn }`) | `bypassPermissions needs the explicit bypass opt-in` | Call `allow_bypass_permissions(true)` or choose another mode | C001-REQ-0707, C001-REQ-0713 |
| ERR-PERM-002 | `bypassPermissions` while running with effective user ID 0 (`BypassNotAllowed { RunningAsRoot }`) | `bypassPermissions is refused for the root user` | Run as a normal user | C001-REQ-0708, C001-REQ-0713 |
| ERR-SES-001 | Resume ID not a UUID or no transcript; continue with `require_existing_session` and no session; `recent_exchanges` for an ID without a transcript (C001-IF-001 §10) (`SessionNotFound`) | `session <id> not found` / `no session to continue in <dir>` | Check the ID or start a new session | C001-REQ-0918, C001-REQ-0928, C001-REQ-0938, C001-REQ-1229 |
| ERR-SES-002 | Session held open by another query or process (`SessionInUse`) | `session <id> is in use by another query or process; fork it instead` | Wait, or fork with `fork_session(true)` | C001-REQ-0919 |
| ERR-SES-003 | `send` or `interrupt` on a closed or cancelled `Client` (`SessionClosed`); a repeated `close` is no error (C001-REQ-0154) | `the session is closed` | Open a new session | C001-REQ-0143 |
| ERR-SES-004 | Transcript of the session to resume, continue or fork, or of `recent_exchanges`, cannot be read (`TranscriptUnreadable`); `list_sessions` gives no error for it and never lists it: it leaves the session out of the list with the warning ERR-DIAG-016 (C001-REQ-0933; C001-IF-010 §4 "Listing", item 5) | `transcript <path> is unreadable: <reason>` | Repair or delete the transcript | C001-REQ-0911, C001-REQ-0939, C001-NFR-009 |
| ERR-STO-001 | Storage failure at session start (`Storage`): the storage directory of a persisted session, new, resumed, continued or forked, cannot be resolved (no `storage_dir` option and no home directory), checked before the session lookup (C001-IF-010 §1), and the same for a call of `list_sessions` or `recent_exchanges` (C001-IF-001 §10, C001-IF-010 §4); or, for a resumed session or a continued session that found its transcript, neither forked, persistence on or off, the session lock file cannot be opened, created when missing, or locked, for a reason other than a lock held elsewhere (that is ERR-SES-002), or the interrupted-call result cannot be appended to the transcript (C001-IF-010 §1, §5; Q-resumestorage-01). An I/O failure of the session lookup is not this error: it counts as no match (C001-IF-010 §4). The files of a new session are created at the first turn's setup, so a failure to create them is no start error: it ends that turn with `turn_setup_failed`, and the next turn's setup tries again (C001-IF-010 §1; Q-transcriptcreate-01) | `cannot use <path>: <io error>` (`<path>`: the lock file or the transcript); storage directory not resolvable: `cannot use ~/.oxigent: no home directory` (`path`: the unexpanded default `~/.oxigent` on every platform; `source`: an `io::Error` of kind `NotFound`) | Set `storage_dir`, or give the process a home directory (`HOME`; `USERPROFILE` on Windows); for a resumed or continued session, make the named lock file or transcript writable for the user (permissions, free space) and start again | C001-REQ-0901, C001-REQ-0808, C001-REQ-0145, C001-REQ-0917, C001-REQ-0919, C001-REQ-0943 |
| ERR-RUN-001 | Query or session cancelled (`Cancelled`) | `the query was cancelled` | — | C001-REQ-0140 |
| ERR-RUN-002 | Polled outside a tokio runtime (`RuntimeUnavailable`) | `oxigent needs a tokio runtime with time and I/O enabled` | Run inside a tokio runtime | C001-REQ-0146, C001-CON-15 |

## §2 Tool result error kinds (`ToolErrorKind`)
These are not `Error` values: they classify error tool results, which reach the model and do not
end the turn (C001-REQ-0310). JSON value in C001-IF-003.

| Code | Condition | Message | Fix | Spec |
|---|---|---|---|---|
| ERR-TOOL-001 | `shell_not_found`: no shell for the Bash tool; on Windows also a configured Git Bash path that names no existing file or a never-used location of C001-IF-012 §9: the `bash.exe` of `%SystemRoot%\System32` or the WSL app-execution alias `%LOCALAPPDATA%\Microsoft\WindowsApps\bash.exe` (Q-wslalias-01; no fallback to discovery) | `No shell found for the Bash tool. Searched: <locations>.` (with a configured path, `<locations>` is that path) | Install Git for Windows or set `git_bash_path` / `OXIGENT_GIT_BASH_PATH` to its `bash.exe` | C001-REQ-0523, C001-REQ-0520 |
| ERR-TOOL-002 | `invalid_input`: input fails the tool's schema, or a value check the schema cannot express fails: a Grep `type` that is not in ripgrep's default type table | `Invalid input for <tool>: <validation error>` / `Invalid input for Grep: unknown file type <type>.` | — (model retries) | C001-REQ-0304, C001-REQ-0751, C001-REQ-0454 |
| ERR-TOOL-003 | `unavailable`: tool not available in the session | `Tool <name> is not available.` | — | C001-REQ-0316 |
| ERR-TOOL-004 | `permission_denied`: the permission engine denied the call | `Permission denied: <reason>` | — | C001-REQ-0716 |
| ERR-TOOL-005 | `interrupted`: call abandoned by interrupt, cancel, limit or process death | `The tool call was interrupted and did not complete.` | — | C001-REQ-0138, C001-REQ-0917 |
| ERR-TOOL-006 | `timeout`: Bash timeout or WebFetch 300 s deadline | `Command timed out after <ms> ms.` / `The download did not finish within 300 s.` | — | C001-REQ-0505, C001-REQ-0616 |
| ERR-TOOL-007 | `handler_failed`: custom handler returned an error | `<handler error display text>` | — | C001-REQ-0307 |
| ERR-TOOL-008 | `handler_panicked`: custom handler panicked | `Tool <name> failed unexpectedly.` | — | C001-REQ-0308 |
| ERR-TOOL-009 | `not_found`: file or search directory missing; for the Bash tool, the start directory and the working directory of the query both no longer existing directories when a command starts, the command then not run (C001-IF-012 §9 "Working directory gone too"; Q-bashwdgone-01) | `<path> does not exist.` / `Working directory <dir> does not exist; the command was not run.` | — | C001-REQ-0413, C001-REQ-0426, C001-REQ-0437, C001-REQ-0531 |
| ERR-TOOL-010 | `is_directory`: Read on a directory | `<path> is a directory; list it with the Glob tool or the Bash tool (ls).` | — | C001-REQ-0410 |
| ERR-TOOL-011 | `binary_file`: Read on a binary file | `<path> is a binary file (<type>); inspect it with another tool, for example file or xxd through Bash.` | — | C001-REQ-0411 |
| ERR-TOOL-012 | `too_large`: Read size limits, and an `allow_large` read above the remaining context; a WebFetch page body above the 10 MiB cap of 10 485 760 bytes, announced by `Content-Length` or counted while reading, on the direct and the proxy path (C001-IF-012 §10 "Body cap"; Q-webfetchbody-01); no secondary request is sent | texts of C001-IF-012 §4 / `Fetch failed: the page body exceeds the 10 MiB limit (10485760 bytes).` | — | C001-REQ-0404, C001-REQ-0405, C001-REQ-0453, C001-REQ-0630, C001-REQ-0631 |
| ERR-TOOL-013 | `encoding_unsupported`: Edit on another encoding; U+FFFD into a non-UTF-8 file | `<path> is not UTF-8 or UTF-16 LE with a byte-order mark.` / `Refusing to write U+FFFD into a file that is not valid UTF-8.` | — | C001-REQ-0417, C001-REQ-0427 |
| ERR-TOOL-014 | `no_match`: Edit `old_string` not found | `old_string was not found in <path>.` | — | C001-REQ-0422 |
| ERR-TOOL-015 | `ambiguous_match`: several occurrences | `old_string occurs <n> times in <path>; make it unique or set replace_all.` | — | C001-REQ-0423 |
| ERR-TOOL-016 | `no_change`: equal strings or empty `old_string` | `No change to make: old_string and new_string are equal.` / `old_string is empty; use the Write tool to create or replace a whole file.` | — | C001-REQ-0424, C001-REQ-0425 |
| ERR-TOOL-017 | `read_required`: prior-read rule | `Read <path> before changing it.` | — | C001-REQ-0418, C001-REQ-0419, C001-REQ-0429, C001-REQ-0430 |
| ERR-TOOL-018 | `invalid_pattern`: Glob NUL byte, Grep regex error | `Invalid pattern: <diagnostic>` | — | C001-REQ-0436, C001-REQ-0450 |
| ERR-TOOL-019 | `command_failed`: Bash non-zero exit counted as failure | result text with `[exit code <n>]` | — | C001-REQ-0506 |
| ERR-TOOL-020 | `network_failure`: page request failed in transport; an 11th same-host redirect after 10 followed redirects; with the WebFetch proxy opt-in, a proxy that cannot be reached, refuses the connection or answers `CONNECT` with a status other than 2xx (C001-IF-012 §10); a WebFetch secondary request that fails in any way, the text naming the HTTP status when the API answered one; a WebSearch request that fails in any way other than HTTP 400; a WebSearch response whose `web_search_tool_result` blocks hold at least one error and no search result, the text naming the `error_code` of the first error block (C001-IF-012 §11 "Error blocks"; Q-websearcherr-01, critic CR-43). A proxy value that is not an `http` or `https` URL is ERR-CFG-021, not this kind (Q-ratifycode-01 for the secondary requests and the proxy text) | `Fetch failed: <cause>` (a URL in `<cause>` with its user info shown as `***@`, "URLs in texts" above) / `Fetch failed: more than 10 redirects (last HTTP <status>).` / `Fetch failed: proxy <host>: <cause>` (`<host>`: the proxy URL's host, without port or user info) / `The secondary request for the page failed (HTTP <status>): <cause>` (the status part only when there is one) / `The search request failed (HTTP <status>): <API message>` / `The search request failed: <cause>` / `The search failed: <error_code>` | — | C001-REQ-0617, C001-REQ-0614, C001-REQ-0629, C001-REQ-0620, C001-REQ-0625 |
| ERR-TOOL-021 | `http_status`: page request status ≥ 400 | `Fetch failed with HTTP <status>.` | — | C001-REQ-0617 |
| ERR-TOOL-022 | `unsupported_media_type`: media type other than the text types of C001-IF-012 §10, or no `Content-Type` and content not valid UTF-8 or holding a NUL byte; a `Content-Encoding` other than `identity`, refused before the body is read (C001-IF-012 §10 "Content coding"). A response refused for both its media type and its content coding gets the media-type text (Q-ratifycode-01; critic CR-42) | `Content type <type> is not supported.` / `No content type given and the content is not UTF-8 text.` / `Content coding <coding> is not supported.` | — | C001-REQ-0618, C001-REQ-0635 |
| ERR-TOOL-023 | `url_rejected`: scheme other than http or https, or a host the URL parser rejects; host `localhost`, dotless, a loopback, unspecified or link-local address or one of the cloud metadata addresses `100.100.100.200` and `fd00:ec2::254` in any spelling (C001-IF-012 §10), or, on a direct connection, a name with a resolved address of these kinds; both domain lists | `URL rejected: <reason>` / `Use allowed_domains or blocked_domains, not both.` | — | C001-REQ-0612, C001-REQ-0613, C001-REQ-0623 |
| ERR-TOOL-024 | `limit_reached`: 200 WebSearch calls in the turn | `Search limit of 200 calls per turn reached.` | — | C001-REQ-0624 |
| ERR-TOOL-025 | `server_tool_unavailable`: API rejected the server-side web search tool for the account or the model: the WebSearch request answered HTTP 400 (the API's message) (C001-IF-012 §11; Q-ratifycode-01). An error block of a response with HTTP 200 is not this kind: it is ignored when the response holds a search result, and ERR-TOOL-020 when it holds none (Q-websearcherr-01, critic CR-43); other request failures are ERR-TOOL-020 | `Web search is unavailable: <API message>` | Use a model and account with web search | C001-REQ-0625 |

## §3 Messages API failures → error category
`AssistantErrorCategory` of the assistant `error` field (C001-REQ-0224) and of the API retry
message (C001-REQ-0222). The API error `type` decides first, the HTTP status second.

| Code | API error type | HTTP status (no type) | Category | Retry |
|---|---|---|---|---|
| ERR-API-001 | `authentication_error`, `permission_error` | 401, 403 | `authentication_failed` | no (key helper: 2 refreshes, C001-REQ-0208) |
| ERR-API-002 | `billing_error` | 402 | `billing_error` | no |
| ERR-API-003 | `not_found_error` | 404 | `model_not_found` | no |
| ERR-API-004 | `invalid_request_error`, `request_too_large` | 400, 413, other 4xx | `invalid_request` | no (prompt too long: compaction, C001-REQ-1011) |
| ERR-API-005 | `rate_limit_error` | 429 | `rate_limit` | yes |
| ERR-API-006 | `overloaded_error` | 529 | `overloaded` | yes; then fallback (C001-REQ-0215) |
| ERR-API-007 | `api_error` | 500–599 except 529 | `server_error` | yes |
| ERR-API-008 | — (connection failure, header timeout, unparseable data; a connection-failure text that names the request URL shows its user info as `***@`, "URLs in texts" above) | — | `unknown` | yes, except unparseable data |
| ERR-API-009 | — (redirect, never followed: C001-IF-014 §2 "Redirects"; C001-REQ-0241, Q-apiredirect-01) | 300–399 | `unknown` | no; the text names the status: `Messages API answered HTTP <status> (redirect not followed); check the base URL` |

`max_output_tokens`, `account_on_hold`, `oauth_org_not_allowed` and `cloud_credential_error` are
not produced in CHG-001 (C001-REQ-0107 open item; C001-NG-03; RC-35). The result message of a turn
ended this way: C001-REQ-0225.

## §4 CLI app errors
| Code | Condition | Message | Fix | Spec |
|---|---|---|---|---|
| ERR-CLI-001 | Unknown flag, invalid flag value or rule, conflicting flags (`--continue` with `--resume`; `--list-sessions` with a `PROMPT` argument, empty included, `--continue`, `--resume` or `--interactive`, C001-IF-004 "Session list"); a `-C` path that does not exist or is not a directory, on a run and with `--list-sessions` alike (C001-IF-004 "Session list", item 1); exit 2 | `error: <clap-style usage message>`; for a conflict `error: the argument '<flag>' cannot be used with '<other>'`, where a prompt argument is named `[PROMPT]`; for a `-C` path that names no directory `error: invalid value '<path>' for '--cwd <DIR>': no such directory` | Fix the command line | C001-REQ-1235, C001-REQ-1262, C001-REQ-1267 |
| ERR-CLI-002 | `--permission-mode bypassPermissions` without `--allow-bypass-permissions`; exit 2 | `error: bypassPermissions needs --allow-bypass-permissions` | Add the opt-in flag | C001-REQ-1223 |
| ERR-CLI-003 | SDK error before or during a run, or from `list_sessions` with `--list-sessions`: ERR-CFG-004 when `-C` is not given and the current directory no longer exists (path `.` when `build()` cannot read it, C001-IF-004 "Session list" item 4), ERR-STO-001 when the storage directory cannot be resolved (a `-C` path that names no directory is ERR-CLI-001 instead); exit 3 | `error: <Error Display> (<code>)` | Per the §1 code | C001-REQ-1205, C001-REQ-1229, C001-REQ-1231, C001-REQ-1267 |
| ERR-CLI-004 | Piped input above 10 485 760 bytes; exit 3 | `error: standard input exceeds 10 MiB` | Shorten the input | C001-REQ-1238 |
| ERR-CLI-005 | Usage error about the prompt or the terminal, before any model request; exit 2: the prompt argument is empty or white space only; no prompt argument while standard input is not a terminal and holds only white space (or nothing); `-i` while standard input is not a terminal | `error: the prompt is empty` / `error: no prompt given and standard input holds no text` / `error: --interactive needs a terminal on standard input` | Give a non-empty prompt, or run with a terminal | C001-REQ-1235, C001-REQ-1236, C001-REQ-1210 |
| ERR-CLI-006 | A turn ended with a result whose `is_error` is true; a single-turn run then exits 1, a line-based conversation waits for the next line | On standard error: `error: <terminal reason, or subtype when there is none>`, then each entry of `errors` (error subtype) or each line of `result` (`success` subtype) on its own line indented by two spaces; nothing on standard output in the `text` format | — | C001-REQ-1231, C001-REQ-1232, C001-REQ-1202, C001-REQ-1213 |
| ERR-CLI-007 | Single-turn run interrupted with Ctrl+C; exit 130 | `error: interrupted` | — | C001-REQ-1239 |
| ERR-CLI-008 | SIGTERM or Ctrl+Break; exit 143 | — | — | C001-REQ-1234 |
| ERR-CLI-009 | Warning, not an exit: lines typed during a turn were discarded because an approval or trust prompt appeared (C001-IF-004, "Terminal input"; Q-typeahead-02) | `warning: discarded <n> line(s) typed during the turn` | Type the answer after the prompt appears; re-enter the discarded lines | C001-REQ-1244, C001-REQ-1243 |
| ERR-CLI-010 | Warning, not an exit: the resume display cannot read the last exchanges of the resumed session, because `recent_exchanges` returned an error after the session opened (C001-IF-004, "Resume display"; Q-clireplay-01); the run goes on and its exit status is unchanged | `warning: cannot show the last exchanges: <Error Display> (<code>)`, after the `resumed session <id>` line | Per the §1 code; the session itself is open | C001-REQ-1270, C001-REQ-1254 |

## §5 Diagnostic codes (warnings)
| Code | Condition | Message | Fix | Spec |
|---|---|---|---|---|
| ERR-DIAG-001 | `settings.invalid_entry`: entry of wrong type or unparseable rule in a file | `<file>: skipped <key>: <reason>` | Fix the entry | C001-REQ-0817 |
| ERR-DIAG-002 | `settings.invalid_file`: settings file not valid JSON at start | `<file>: not valid JSON, skipped` | Fix the file | C001-REQ-0818 |
| ERR-DIAG-003 | `settings.reload_failed`: broken file on reload | `<file>: not valid JSON, keeping the previous content` | Fix the file | C001-REQ-0835 |
| ERR-DIAG-004 | `settings.bypass_ignored`: bypass default mode from a project-level file or without opt-in | `<file>: defaultMode bypassPermissions ignored` | Use the option with the opt-in | C001-REQ-0709 |
| ERR-DIAG-005 | `permissions.allow_glob_ignored` | `allow rule <rule> ignored: no tool-name wildcard in allow rules` | Name the tool | C001-REQ-0720 |
| ERR-DIAG-006 | `permissions.rule_never_matches` | `rule <rule> ignored: it can never match` | Use Edit(...) or Read(...) rules | C001-REQ-0723 |
| ERR-DIAG-007 | `permissions.save_failed` | `could not save permission update to <file>: <cause>` | Fix file permissions | C001-REQ-0763 |
| ERR-DIAG-008 | `trust.handler_failed` | `trust handler failed; folder treated as not trusted` | Fix the handler | C001-REQ-0832 |
| ERR-DIAG-009 | `auth.key_helper_slow`: the text names the helper by its credential source (`option:key_helper` or `settings:apiKeyHelper`, C001-IF-003 `CredentialSource`), never by its command, which can carry secrets (Q-keyhelpertext-01, defect D-009) | `key helper <credential source> took longer than 10 s` | Speed up the helper | C001-REQ-0209, C001-NFR-003 |
| ERR-DIAG-010 | `model.unsupported_parameter` | `<parameter> is not supported by <model>; left out` | Change the option | C001-REQ-0219 |
| ERR-DIAG-011 | `model.price_missing` | `no price for <model>; its cost counts as 0 USD` | — | C001-REQ-0234 |
| ERR-DIAG-012 | `bash.git_bash_missing` | `Git Bash not found at <configured path or searched locations>; the Bash tool will fail. Set git_bash_path or OXIGENT_GIT_BASH_PATH.` | Install or point to Git Bash | C001-REQ-0524, C001-REQ-0520 |
| ERR-DIAG-013 | `context.file_unreadable` | `<path>: unreadable or not UTF-8, skipped` | Fix the file | C001-REQ-1112 |
| ERR-DIAG-014 | `session.bypass_not_restored` | `recorded mode bypassPermissions not restored without the opt-in; using default` | Pass the opt-in | C001-REQ-0914 |
| ERR-DIAG-015 | `session.cwd_restored`: the working directory recorded in the transcript of the session being resumed, continued or forked differs from the query's working directory (the `cwd` option, or the current directory when unset; C001-IF-001 §10) | `session <id> continues in its recorded directory <recorded dir>, not <query dir>` | Run from the recorded directory to avoid the warning | C001-REQ-0930, C001-REQ-0929 |
| ERR-DIAG-016 | `session.transcript_unreadable`: `list_sessions` met a transcript of the working directory that cannot be read or holds an invalid line other than a cut last line or a record of an unknown kind (C001-IF-009); the session is left out of the list and the other sessions are listed (C001-IF-001 §10, C001-IF-010 §4 "Listing", item 5). The CLI app writes it as `warning: <message>` with `--list-sessions` and still exits 0 | `transcript <path> is unreadable, left out of the list: <reason>` | Repair or delete the transcript | C001-REQ-0933, C001-REQ-1266 |
