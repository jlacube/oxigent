---
id: "C001-CAP-02"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Model client and authentication"
---
# C001-CAP-02 — Requirements

Stories: [stories.md](stories.md). Statements name the system *the SDK*: the oxigent crates of
C001-CON-02 as a P-02 developer uses them; the Messages API client belongs to the model layer,
crate `oxigent-model` (ideation §8, Q-names-02). Greenfield change: requirements carry no Delta
([current-state.md](../../10-context/current-state.md)). A **Parity note** records a deliberate
difference from `@anthropic-ai/claude-agent-sdk` 0.3.332 (C001-DEC-007, C001-DEC-008, DOD-G-07).
The *model table* (called the model capability table in C001-CAP-04 and C001-CAP-10) is release
data: model aliases, the default model and, per model ID, the context window in tokens (used by
C001-REQ-1002), thinking and effort support with the rule for disabled thinking (C001-REQ-0219),
the prior-read rule of C001-CAP-04, and prices with optional price tiers (C001-REQ-0232) (RC-05,
RC-06, RC-08, RK-10; format C001-IF-015, extended by Q-modeltable-01, defect D-002).

### C001-REQ-0201 — Send an API key in the x-api-key header
- **Pattern:** optional-feature
- **Statement:** WHERE the selected credential is an API key, THE SDK SHALL send it in the `x-api-key` header of every Messages API request.
- **Rationale:** F-03 kept in part (C001-DEC-005); RC-01 and RC-34 header use. The key appears in no log, `Debug` output or diagnostic record (NFR-D-03); TLS through rustls only (NFR-D-04).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0201.1

### C001-REQ-0202 — Send a bearer token in the Authorization header
- **Pattern:** optional-feature
- **Statement:** WHERE the selected credential is a bearer token, THE SDK SHALL send it as `Authorization: Bearer <token>` in every Messages API request.
- **Rationale:** RC-01, RC-34 (gateway bearer token); NFR-D-03.
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0202.1

### C001-REQ-0203 — Select the credential by a fixed precedence
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL take the credential of a session from the first of these sources that is set to a non-empty value: the bearer-token option, the API-key option, the key-helper option, the `ANTHROPIC_AUTH_TOKEN` environment variable, the `ANTHROPIC_API_KEY` environment variable, the `apiKeyHelper` settings key (C001-CAP-08), a source set to the empty string counting as not set.
- **Rationale:** RC-34 order (bearer token, then API key, then key helper), applied first to options set in code and then to the environment and settings. An empty value cannot authenticate, so selection moves on to the next source instead of sending a request that the API refuses with HTTP 401 (Q-credempty-01, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). Resolver: C001-COMP-010; options: C001-IF-001 §5. `query()` reads settings files only from the sources the caller lists (Q-settingsdefault-01); an `apiKeyHelper` from a shared project file applies only after workspace trust (C001-DEC-009, C001-US-0805).
- **Parity note:** The reference has no credential options and reads only the environment and settings (F-03); here options set in code come first. `CLAUDE_CODE_OAUTH_TOKEN`, Claude Code's credential store and cloud-provider selection are not credential sources (C001-CON-06, C001-NG-03; RC-35 later).
- **Stories:** C001-US-0201, C001-US-0202
- **Priority:** Must
- **Acceptance:** C001-AC-0203.1

### C001-REQ-0204 — Send requests to the configured base URL
- **Pattern:** optional-feature
- **Statement:** WHERE a base URL is set through the base-URL option or the `ANTHROPIC_BASE_URL` environment variable, THE SDK SHALL send every Messages API request to that base URL instead of `https://api.anthropic.com`, the option taking precedence over the variable, a source set to the empty string counting as not set.
- **Rationale:** F-03, RC-01, RC-34 (gateways). The base URL is an endpoint the user configures (constitution, Forbidden technologies). The empty-string rule is the one of C001-REQ-0203, so an exported but empty variable leaves the default in place (Q-baseurl-02, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). Invalid values: C001-REQ-0236 (option), C001-REQ-0237 (variable).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0204.1

### C001-REQ-0236 — Reject an invalid base-URL option
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets the base-URL option to a non-empty value that is not an absolute URL with the scheme `http` or `https`, THEN THE SDK SHALL reject the options with a typed configuration error that names the rejected URL with its user info shown as `***@`.
- **Rationale:** Constitution Principle 5; story C001-US-0110 (invalid configurations are rejected before the first model request). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-016 ([errors.md](../../50-interfaces/errors.md) §1). An empty option counts as not set (C001-REQ-0204). The user info is a secret (C001-NFR-003) and is masked by the rule of [errors.md](../../50-interfaces/errors.md) "URLs in texts", which also covers a value that is no valid URL; the rest of the URL is shown as it is (Q-dod017obs-01, 10-spec questions-log Round 57, "Fix both"; observation O1 of the C001-DOD-017 review).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0236.1

### C001-REQ-0237 — Fail the start on an invalid ANTHROPIC_BASE_URL
- **Pattern:** unwanted-behaviour
- **Statement:** IF no base-URL option is set and the `ANTHROPIC_BASE_URL` environment variable holds a non-empty value that is not an absolute URL with the scheme `http` or `https` when a query or `Client` session starts, THEN THE SDK SHALL fail the start with a typed configuration error that names the rejected URL with its user info shown as `***@`, without sending a Messages API request.
- **Rationale:** Constitution Principle 5. The variable is read when the session starts, not by `OptionsBuilder::build`, so the error surfaces from `Client::connect` or as the first item of a `Query` (C001-IF-001 §3); code ERR-CFG-016 ([errors.md](../../50-interfaces/errors.md) §1). Failing instead of falling back to `https://api.anthropic.com` keeps a credential selected for a gateway from reaching another host (Q-baseurl-01, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). The variable can come from the applied `env` settings key (C001-REQ-0815); with the option set it is not read (C001-REQ-0204). User info masked as for C001-REQ-0236 (C001-NFR-003; Q-dod017obs-01, 10-spec questions-log Round 57).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0237.1

### C001-REQ-0239 — Fail the start on a proxy variable that is not an http or https URL
- **Pattern:** unwanted-behaviour
- **Statement:** IF `HTTP_PROXY`, `HTTPS_PROXY`, `http_proxy` or `https_proxy` holds a non-empty value that is not an absolute URL with the scheme `http` or `https`, a value without a scheme such as `proxy.local:3128` included, when a query or `Client` session starts, THEN THE SDK SHALL fail the start with the proxy-value configuration error of C001-IF-014 §2 that names the variable without its value, without sending a Messages API request.
- **Rationale:** Q-proxyscheme-01 (20-plan questions-log Round 5, "Config error at start"): under C001-IF-014 §7 the failed proxy connection would otherwise count as a connection failure and be retried up to 10 times (C001-REQ-0221, C001-REQ-0223). No request is sent, so nothing is retried and no API retry message appears (C001-REQ-0222). The value is never shown, because a proxy URL can carry credentials in its user information (C001-NFR-003). A value without a scheme gives the same error, matching the absolute-URL rule of C001-REQ-0237: open sub-case O-3 of `20-plan/10-strategy.md` §4.2, decided by P-01 in Q-proxyscheme-03 (10-spec questions-log Round 11, "Configuration error"). The values come from the host process environment merged with the applied `env` settings key (C001-REQ-0815; C001-IF-014 §2). The error surfaces from `Client::connect` or as the first item of a `Query`, as for C001-REQ-0237 (C001-IF-001 §3); its code is the proxy-value row of [errors.md](../../50-interfaces/errors.md) §1. One check in the proxy rule function that the model layer shares with WebFetch's opt-in path produces it (Q-proxyscheme-02; C001-ADR-001, amendment of 2026-11-29); after a turn-start reload: C001-REQ-0240; on the WebFetch path: C001-REQ-0634.
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0239.1

### C001-REQ-0240 — Fail a turn on a proxy value that a turn-start reload introduces
- **Pattern:** event-driven
- **Statement:** WHEN a turn starts after the turn-start reload of C001-REQ-0836 has given `HTTP_PROXY`, `HTTPS_PROXY`, `http_proxy` or `https_proxy` a non-empty value that is not an absolute URL with the scheme `http` or `https`, a value without a scheme included, THE SDK SHALL fail that turn with the proxy-value configuration error of C001-IF-014 §2 that names the variable without its value, without sending a Messages API request in that turn.
- **Rationale:** Q-proxyscheme-02 (20-plan questions-log Round 6, "Same config error everywhere"): the check of C001-REQ-0239 runs at every evaluation of the shared proxy rule function, so a value that appears after the session started gives the same error instead of a retried connection failure (C001-IF-014 §7). The turn-start reload re-applies the proxy variables of the `env` settings key (C001-REQ-0836, split from C001-REQ-0834 by critic CR-31; Q-proxyreload-01, 10-spec questions-log Round 13, "Re-apply proxy vars"), so a settings file edited during a session can introduce such a value. C001-ADR-001 (point 4 and its amendment of 2026-11-29) rebuilds the model client when a turn-start reload changes the merged proxy variables. O-3 as in C001-REQ-0239 (Q-proxyscheme-03). Priority follows C001-REQ-0836, on whose reload this requirement depends.
- **Stories:** C001-US-0201
- **Priority:** Could
- **Acceptance:** C001-AC-0240.1

### C001-REQ-0205 — Report the credential source
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL name in the init message (C001-REQ-0119) the source of the selected credential as one of the sources listed in C001-REQ-0203.
- **Rationale:** F-03 (`apiKeySource` on the init message).
- **Parity note:** The reference's values are `ANTHROPIC_API_KEY`, `apiKeyHelper`, `/login managed key` and `none` (F-03); here the value set follows C001-REQ-0203 and has no login value.
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0205.1

### C001-REQ-0206 — Fail the start without a credential
- **Pattern:** unwanted-behaviour
- **Statement:** IF none of the sources of C001-REQ-0203 is set to a non-empty value when a query or `Client` session starts, THEN THE SDK SHALL fail the start with a typed missing-credential error without sending a Messages API request.
- **Rationale:** Constitution Principle 5; C001-AS-02. An environment variable, option or settings key set to the empty string counts as not set (C001-REQ-0203). `Error::MissingCredential`, code ERR-AUTH-001 ([errors.md](../../50-interfaces/errors.md) §1); surfaced by `Client::connect` or as the first item of a `Query` (C001-IF-001 §3).
- **Parity note:** The reference starts with `apiKeySource: none` and reports the API's authentication failure in band (F-03, F-07); here the start fails with a typed error.
- **Stories:** C001-US-0201, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0206.1

### C001-REQ-0207 — Obtain the API key from the key helper
- **Pattern:** optional-feature
- **Statement:** WHERE the selected credential source is a key helper, THE SDK SHALL run the helper command, with the environment that the Bash tool gives its commands (C001-REQ-0515), before the session's first Messages API request and use its standard output, with leading and trailing whitespace removed, as the API key for that request and the session's later requests.
- **Rationale:** RC-34 item 4 (`apiKeyHelper`). The command runs as a local subprocess through the shell of the Bash tool (C001-CAP-05; Git Bash on Windows, Q-winshell-01; NFR-D-07). Its output is a secret (NFR-D-03). Its environment holds the effective `env` entries, so both the `env` option and the `env` settings key reach the helper (C001-IF-001 §11; critic CR-18). Only the `env` settings key also feeds the environment-derived credential sources and base URL of C001-REQ-0203 and C001-REQ-0204 (C001-REQ-0815); the `env` option does not.
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0207.1
- **Open items:** Claude Code may send the helper value in the `Authorization` header as well; C001-R-003 does not state it, so the opt-in differential oracle checks it (C001-DEC-003).

### C001-REQ-0208 — Refresh the helper credential after an authentication failure
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API request authenticated with a key-helper credential receives HTTP 401 or 403, THE SDK SHALL rerun the key helper and resend the request with the new value, at most 2 times for that request, without emitting an API retry message.
- **Rationale:** RC-01 (a 401 or 403 on a key-helper credential retries quietly twice first); short-lived keys (story C001-US-0202).
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0208.1

### C001-REQ-0209 — Warn about a slow key helper
- **Pattern:** event-driven
- **Statement:** WHEN a key-helper run takes longer than 10 seconds, THE SDK SHALL emit a warning diagnostic (C001-REQ-0151) that names the helper by its credential source (C001-REQ-0205) and contains neither the helper command nor its output.
- **Rationale:** RC-34 item 4 (warning when the helper is slower than 10 s). Q-keyhelpertext-01 (10-spec questions-log Round 17, defect D-009): a command line can carry secrets (NFR-D-03), so the warning names the source, `option:key_helper` or `settings:apiKeyHelper` (C001-IF-003), never the command text; code ERR-DIAG-009 ([errors.md](../../50-interfaces/errors.md) §5).
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0209.1

### C001-REQ-0210 — End the turn after repeated helper failures
- **Pattern:** unwanted-behaviour
- **Statement:** IF the key helper exits with a non-zero status or prints no output on 3 consecutive attempts before a turn's first model request, THEN THE SDK SHALL end the turn with a result message of subtype `error_during_execution` and terminal reason `turn_setup_failed` whose errors list reports the helper failure without the helper's output.
- **Rationale:** RC-34 item 4 (failure after three attempts); C001-REQ-0145. A helper that fails while refreshing after HTTP 401 or 403 leaves that failure in place (C001-REQ-0224).
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0210.1

### C001-REQ-0242 — Keep key-helper runs off the console of the runtime process on Windows
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE SDK SHALL start each run of the key helper so that no process of the run's process tree is attached to the console of the runtime process.
- **Rationale:** Q-winconsole-01 (10-spec questions-log Round 53, "All three"): the rule that C001-REQ-0532 sets for Bash commands holds for every Git Bash start of the runtime, against defect D-057, the outside cause of defect D-052. The key helper runs through the shell of the Bash tool, Git Bash on Windows (C001-REQ-0207), so a run attached to that console can take a key typed while it runs. Every run is concerned: the first run of C001-REQ-0207, the reruns after HTTP 401 or 403 of C001-REQ-0208 and the attempts of C001-REQ-0210. Unchanged: the helper's environment (C001-REQ-0207), its standard output taken as the API key, and the slow-helper warning (C001-REQ-0209). A runtime process without a console meets the rule as it is, and a process of the run that attaches itself to that console through the Windows console API is outside the rule, as for C001-REQ-0532. A helper program that prompts at the console itself, for example a password prompt that reads `CONIN$`, then waits on a console that receives no input until an interrupt or cancel ends the run (C001-REQ-0243; C001-IF-012 §9 "Console on Windows", item 5). The mechanism is shared with C001-REQ-0532 and fixed in 20-plan (C001-IF-012 §9, C001-COMP-016). Priority follows C001-REQ-0207, on whose helper runs this requirement depends.
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0242.1

### C001-REQ-0243 — End a key-helper run on interrupt or cancel
- **Pattern:** event-driven
- **Statement:** WHEN the developer interrupts a turn of a `Client` session, or cancels a query or a `Client` session, while a key-helper run of that turn is in progress, THE SDK SHALL terminate every process of the run's process tree before it ends the turn, ending an interrupted turn with a result message of subtype `error_during_execution` and terminal reason `turn_setup_failed` when the run started before the turn's first model request, or `aborted_streaming` when the run is a rerun of C001-REQ-0208.
- **Rationale:** Q-helperinterrupt-01 (10-spec questions-log Round 54, "Interrupt ends it"; critic CR-142). On Windows a helper program that reads the console itself waits on a console that receives no input (C001-REQ-0242; C001-IF-012 §9 "Console on Windows", item 5), and a key-helper run has no time limit (Q-helpertimeout-01; C001-REQ-0209 only warns), so an interrupt or cancel is what ends such a run; the rule holds on every platform. Every run is concerned: the first run of C001-REQ-0207, the attempts of C001-REQ-0210 and the reruns of C001-REQ-0208. The tree stops as the tree of a Bash command does (C001-REQ-0518; C001-IF-012 §9 "Process tree"). Before the turn's first model request the interrupt ends the turn's setup: no model request is sent, no further attempt of C001-REQ-0210 follows, and the turn's user message is added neither to the history nor to the transcript, as for every `turn_setup_failed` turn (C001-REQ-0145; [state-machines.md](../../40-domain/state-machines.md) §1). A rerun of C001-REQ-0208 belongs to the model request in progress, which C001-REQ-0208 resends, so the turn is still in state `Requesting`; no tool call runs, so of the two terminal reasons that an interrupt of C001-REQ-0137 gives (C001-IF-001 §14) `aborted_streaming` applies. A cancel emits no result message and ends the stream with the cancellation error (C001-REQ-0140). The latency bound of C001-NFR-002 covers Bash commands only. Priority follows C001-REQ-0207, on whose helper runs this requirement depends.
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0243.1

### C001-REQ-0211 — Resolve model aliases through the model table
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL send as the model of each Messages API request the model ID that the release's model table maps the configured value to, or the configured value unchanged when the table does not list it as an alias.
- **Rationale:** F-09 (`model`, alias or full ID); RC-06 (aliases resolve per provider and move between releases); RK-10 (capability table keyed by model ID). A gateway model ID passes through unchanged.
- **Stories:** C001-US-0203
- **Priority:** Must
- **Acceptance:** C001-AC-0211.1

### C001-REQ-0212 — Use the release's default model
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets no model, THE SDK SHALL use the default model that the release's model table names.
- **Rationale:** RC-06; the default moves with model releases like the aliases (RK-10).
- **Stories:** C001-US-0203
- **Priority:** Must
- **Acceptance:** C001-AC-0212.1

### C001-REQ-0213 — Validate fallback models
- **Pattern:** unwanted-behaviour
- **Statement:** IF a fallback model equals the model in use or another fallback model after alias resolution, THEN THE SDK SHALL reject the options with a typed configuration error that names that fallback model.
- **Rationale:** F-09 (a fallback equal to the model is rejected).
- **Parity note:** The reference takes a comma-separated chain in one string (F-09); here the fallback models are an ordered list.
- **Stories:** C001-US-0203, C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0213.1

### C001-REQ-0214 — Fall back after a refusal
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `refusal` and an untried fallback model remains, THE SDK SHALL resend the request to the next untried fallback model and send the session's later model requests to that model.
- **Rationale:** RC-02 (a refusal can be retried on a fallback model); RC-06 (the session stays on the fallback model). With no fallback left, C001-REQ-0109 applies.
- **Parity note:** The reference reports the switch with a `model_refusal_fallback` message (F-32 part outside the slice); here the switch shows in the per-model usage (C001-REQ-0231).
- **Stories:** C001-US-0203
- **Priority:** Must
- **Acceptance:** C001-AC-0214.1
- **Open items:** Assistant messages already emitted for the refused response stay in the stream; the reference's `supersedes` field (F-06) is not in the slice.

### C001-REQ-0215 — Fall back after persistent overload
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API request fails with HTTP 529 after its last retry and an untried fallback model remains, THE SDK SHALL resend the request to the next untried fallback model and send the session's later model requests to that model.
- **Rationale:** Story C001-US-0203 (a run continues when the primary model is unavailable); retries come first (C001-REQ-0221).
- **Stories:** C001-US-0203, C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0215.1

### C001-REQ-0216 — Send the configured thinking mode
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets a thinking mode, THE SDK SHALL send that mode in each Messages API request: adaptive, enabled with the configured token budget, or disabled.
- **Rationale:** F-32 kept for thinking (C001-DEC-005). Thinking content reaches the developer as assistant messages (C001-REQ-0121) and thinking deltas (C001-REQ-0123). Option `Thinking` (C001-IF-001 §4); wire form `thinking` (C001-IF-014 §3).
- **Parity note:** The thinking `display` setting of F-32 (`summarized`, `omitted`) is not carried in CHG-001 (C001-IF-001 §4); adding it later is additive (constitution Principle 6).
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0216.1

### C001-REQ-0238 — Reject a thinking budget below 1024 tokens
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets the enabled thinking mode with a token budget below 1024 tokens, THEN THE SDK SHALL reject the options with a typed configuration error that names the thinking budget.
- **Rationale:** The Messages API refuses an extended-thinking `budget_tokens` below 1024; checking the option moves that failure before the first model request (constitution Principle 5; story C001-US-0110). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-019 ([errors.md](../../50-interfaces/errors.md) §1); wire form C001-IF-014 §3. The check does not depend on the model, so it applies also where C001-REQ-0219 would leave the parameter out. A budget at or above the request's `max_tokens` (C001-IF-014 §3) depends on the model and is left to the API, whose refusal C001-REQ-0224 reports.
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0238.1

### C001-REQ-0217 — Default to adaptive thinking where the model offers it
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets no thinking mode, THE SDK SHALL request adaptive thinking for a model that the model table marks as offering it, and send no thinking parameter for any other model.
- **Rationale:** F-32 (adaptive is the default on models that offer it); RC-06 (feature detection by model ID).
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0217.1

### C001-REQ-0218 — Send the configured effort level
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets an effort level (`low`, `medium`, `high`, `xhigh` or `max`), THE SDK SHALL send that level in each Messages API request.
- **Rationale:** F-32 (`effort`) kept (C001-DEC-005).
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0218.1

### C001-REQ-0219 — Leave out unsupported thinking or effort
- **Pattern:** unwanted-behaviour
- **Statement:** IF the model table marks the configured thinking mode or effort level as unsupported by the model in use, the disabled thinking mode counting as unsupported where the table records that the model rejects it, or that the model accepts it only up to effort level `high` and the request carries the effort level `xhigh` or `max`, THEN THE SDK SHALL leave that parameter out of the request and emit a warning diagnostic that names it.
- **Rationale:** Story C001-US-0204 leaves the response to an unsupported combination to requirements; RC-06. For a model ID absent from the model table the SDK sends the configured parameters unchanged, so a gateway model works without a table entry. The per-model rule for disabled thinking (accepted, rejected, or accepted only up to effort level `high`) is a field of the model table: Q-modeltable-01 (10-spec questions-log Round 18, defect D-002; C001-IF-015). An effort level that this requirement leaves out is not carried by the request, so it does not count against disabled thinking.
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0219.1

### C001-REQ-0220 — Return thinking blocks unchanged within a turn
- **Pattern:** state-driven
- **Statement:** WHILE a turn continues after tool calls, THE SDK SHALL send the thinking and redacted-thinking blocks of the turn's earlier model responses back to the model unchanged, signatures included.
- **Rationale:** Messages API rule for extended thinking with tool use ("preserving thinking blocks"), recorded in C001-IF-014 §3 and re-checked at the opt-in oracle run (C001-DEC-003); RC-06.
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0220.1

### C001-REQ-0221 — Retry transient Messages API failures
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API request fails with HTTP 429, an HTTP status from 500 to 599, a retryable stream error event (C001-IF-014 §7), a connection failure or no response headers within the header timeout, before the SDK has emitted an assistant message of that response, THE SDK SHALL resend the request, up to the maximum number of retries (C001-REQ-0223), after an exponential-backoff delay (C001-IF-001 §4) of at least the duration of the response's `retry-after` header when that header holds a number of seconds or an HTTP date, that duration counting as at most 60 s.
- **Rationale:** RC-01 (rate limit, overload, server error and a missing-headers timeout are retry causes; streaming over server-sent events). HTTP 529 is the overload status. The 60 s ceiling keeps a server-supplied value from stalling an unattended run while never retrying earlier than 60 s when the server asks for longer; a `retry-after` value in another form is ignored (Q-retryafter-01, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). Classification: C001-IF-014 §7, [errors.md](../../50-interfaces/errors.md) §3; component C001-COMP-002.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0221.1

### C001-REQ-0222 — Report each retry
- **Pattern:** event-driven
- **Statement:** WHEN the SDK schedules a retry of a Messages API request, THE SDK SHALL emit a system message of subtype API retry carrying the attempt number, the maximum number of retries, the delay in milliseconds, the HTTP status when there is one, and the error category.
- **Rationale:** RC-01 (retry event with attempt, `max_retries`, `retry_delay_ms`, `error_status` and error category); F-06 (`SDKAPIRetryMessage`); categories from the F-07 set of assistant-message errors.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0222.1

### C001-REQ-0223 — Apply the retry policy
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL apply the maximum number of retries, the initial and maximum backoff delays and the header timeout that the developer sets, and otherwise the defaults of 10 retries, an initial backoff delay of 1 s that doubles with each retry, a maximum backoff delay of 32 s and a header timeout of 60 s, the backoff before a retry being the doubled delay increased by a random jitter of up to 25 % and then limited to the maximum backoff delay, so that the jitter never takes the backoff above that maximum.
- **Rationale:** Story C001-US-0205; RC-01 describes the retry behaviour but gives no values; the defaults are the long-run defaults of Q-retry-01 (questions-log Round 5), chosen for unattended runs before a fallback model applies (C001-REQ-0215). Option `RetryPolicy` and the delay formula with jitter: C001-IF-001 §4, which caps the delay after jitter. With the defaults the backoff therefore never exceeds 32 s, and equals 32 s once the doubled delay reaches the maximum (critic CR-9). Only a `retry-after` header can make the delay longer than the maximum backoff (C001-REQ-0221); inconsistent values are rejected by C001-REQ-0235.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0223.1

### C001-REQ-0224 — Report a failed request in an assistant message
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Messages API request fails with a non-retryable error, with response data that the SDK cannot parse, or after its last retry, and no fallback model applies (C001-REQ-0215), THEN THE SDK SHALL emit an assistant message whose error field holds the failure's error category.
- **Rationale:** F-07 (`SDKAssistantMessageError`); F-14 (in-band failure channel). Mapping from API error type and HTTP status to category: [errors.md](../../50-interfaces/errors.md) §3 (`AssistantErrorCategory`, C001-IF-002).
- **Parity note:** The categories `oauth_org_not_allowed` and `cloud_credential_error` are not produced (C001-NG-03; RC-35 later).
- **Stories:** C001-US-0205, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0224.1

### C001-REQ-0225 — End the turn after a failed request
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API failure of C001-REQ-0224 ends a turn, THE SDK SHALL end it with a result message of subtype `success`, `is_error` true, terminal reason `api_error`, a result text that describes the failure, and the HTTP status of the failed response when that status is 400 or above, the HTTP status being absent otherwise.
- **Rationale:** F-07 (the `success` shape carries `api_error_status`; `success` does not imply an answer); C001-REQ-0131. A connection failure, a header timeout, response data the SDK cannot parse (also under HTTP 200) and an error event inside a 200 response stream have no error status to report; the error category of the assistant message ([errors.md](../../50-interfaces/errors.md) §3) names them. Field `api_error_status` is optional (C001-IF-002 §5).
- **Stories:** C001-US-0205, C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0225.1

### C001-REQ-0226 — Do not retry after content was emitted
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Messages API response fails after the SDK has emitted an assistant message of that response, THEN THE SDK SHALL NOT resend the request.
- **Rationale:** Emitted messages cannot be withdrawn, and the reference's `supersedes` mechanism (F-06) is not in the slice; C001-REQ-0224 and C001-REQ-0225 report the failure. With partial messages on, C001-REQ-0125 closes the cut stream.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0226.1

### C001-REQ-0241 — Follow no redirect of a Messages API request
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Messages API request is answered with an HTTP status from 300 to 399, THEN THE SDK SHALL fail that request, without a retry and without sending a request to the location that the answer names, with a failure that names the HTTP status.
- **Rationale:** Q-apiredirect-01 (10-spec questions-log Round 14, "Never follow"). A followed redirect could carry the credential header of C001-REQ-0201 or C001-REQ-0202 to another host, and the `x-api-key` header is not a standard authorization header that an HTTP client strips on a cross-host redirect (rejected option of Q-apiredirect-01). Not following keeps the credential on the configured base URL (C001-REQ-0204, C001-REQ-0237; C001-NFR-006). A redirect answer is not a retry cause of C001-REQ-0221; retrying it would hide a misconfigured base URL (the other rejected option). The rule covers every Messages API request, the secondary requests of the web tools included (C001-REQ-0606, C001-REQ-0620). An agent-loop request reports the failure through C001-REQ-0224 and C001-REQ-0225, whose result text names the status, while the `api_error_status` field stays absent below 400 (C001-REQ-0225). The redirect policy, the error category and the retry table row belong to C001-IF-014 (C001-ADR-001 verification outcome).
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0241.1

### C001-REQ-0227 — Keep the request prefix stable
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL place the tool definitions, the system prompt and the project context ahead of the conversation in every Messages API request of a session, byte-identical across requests while the model, the tool set, the system prompt and the effort level stay unchanged.
- **Rationale:** RC-04 (stable content first; exact-prefix matching; a change of tool set, system prompt, model or effort invalidates the cache); RC-02 (the same `tools` array is kept). Project context: C001-CAP-11.
- **Stories:** C001-US-0206
- **Priority:** Should
- **Acceptance:** C001-AC-0227.1

### C001-REQ-0228 — Mark cache breakpoints
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL mark each Messages API request with at most 4 cache-control breakpoints, among them one at the end of the stable prefix of C001-REQ-0227 and one at the end of the conversation's last message.
- **Rationale:** RC-04 (explicit breakpoints, up to 4; prefix order tools, system, messages).
- **Stories:** C001-US-0206
- **Priority:** Should
- **Acceptance:** C001-AC-0228.1

### C001-REQ-0229 — Use the 5-minute cache lifetime
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL request the 5-minute cache lifetime for every cache-control breakpoint.
- **Rationale:** RC-04 (Claude Code uses 5 minutes outside a subscription; subscriptions are excluded by C001-NG-03).
- **Stories:** C001-US-0206
- **Priority:** Should
- **Acceptance:** C001-AC-0229.1
- **Open items:** A 1-hour lifetime switch (F-29 `ENABLE_PROMPT_CACHING_1H`) is not in the slice.

### C001-REQ-0230 — Report the turn's token usage
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL report in each result message the turn's usage as the sums over the turn's model requests of input tokens, output tokens, cache-read input tokens, cache-creation input tokens and web-search requests.
- **Rationale:** F-29 kept in part (usage in results, C001-DEC-005); RC-05. Compaction requests count (C001-CAP-10).
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0230.1

### C001-REQ-0231 — Report usage and cost per model
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL report in each result message, for every model the session has sent requests to, the session's cumulative token and web-search counts of C001-REQ-0230 and the estimated cost in USD for that model.
- **Rationale:** F-29 (`modelUsage`, cumulative, with `costUSD` per model).
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0231.1

### C001-REQ-0232 — Estimate the cost of a session
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL compute the total estimated cost in USD of a session as the sum, over its model requests, of each token count and web-search request count multiplied by the price that the release's model table gives for that model, the input and output prices taken from the price tier that the request's prompt tokens fall in where the table gives price tiers for that model, and the cache-read, cache-write and web-search prices always taken from the model's base prices.
- **Rationale:** RC-05 (client-side estimate from a per-model price table, not the bill); F-29 (`total_cost_usd`). The budget compares this value (C001-REQ-0133). Price tiers by prompt length (for example Haiku 5.5): Q-modeltable-01 (10-spec questions-log Round 18, defect D-002), whose answer gives a tier input and output prices only; tier format C001-IF-015 (critic CR-45). Prompt tokens count cache reads and cache writes and no output tokens, as Anthropic's long-context pricing counts them (glossary, "Prompt tokens").
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0232.1

### C001-REQ-0233 — Count each model response once
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL count the usage of a model response once in the totals of C001-REQ-0230, C001-REQ-0231 and C001-REQ-0232, however many assistant messages carry that response's message ID.
- **Rationale:** F-29 (per-step usage is de-duplicated by message ID); C001-REQ-0121.
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0233.1

### C001-REQ-0234 — Handle a model without a price
- **Pattern:** unwanted-behaviour
- **Statement:** IF the release's model table has no price for a model that the session sent a request to, THEN THE SDK SHALL count that model's cost as 0 USD and emit a warning diagnostic that names the model.
- **Rationale:** RC-05 (the price table is data that changes with model releases). C001-REQ-0136 keeps a budget from relying on such a model.
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0234.1

### C001-REQ-0235 — Reject an inconsistent retry policy
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets a retry policy whose maximum backoff delay is shorter than its initial backoff delay or whose header timeout is 0, THEN THE SDK SHALL reject the options with a typed configuration error that names the retry policy.
- **Rationale:** Constitution Principle 5; story C001-US-0110 (invalid configurations are rejected before the first model request). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-018 ([errors.md](../../50-interfaces/errors.md) §1). A maximum of 0 retries is valid and turns retries off.
- **Stories:** C001-US-0205, C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0235.1
