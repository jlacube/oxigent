---
id: "C001-IF-014"
artifact: spec/interface
change: "CHG-001"
phase: 10-spec
status: draft
kind: conventions
---
# C001-IF-014 — Anthropic Messages API usage (consumed interface)

Provider: Anthropic Messages API (external). Consumer: C001-COMP-002, which every other component
reaches through the model-client seam of §1. Facts about the API are from the sources of C001-R-003
§A and the Messages API documentation as known at this step's knowledge date; items marked
**verify** are re-checked against the live documentation when 20-plan picks the client (OQ-2).

## §1 Model-client seam
- `oxigent-model` defines an internal trait (no semver promise) with one operation: send one
  request and return a stream of raw stream events or a classified failure, honouring a
  cancellation signal. The HTTP implementation and the mocked model client (test seam, C001-NFR-001)
  both implement it.
- The HTTP client crate and the rustls crypto provider are chosen by an ADR in 20-plan (OQ-2,
  Q-mclient-01, C001-CON-14; decided by C001-ADR-001, provider rule C001-CON-19); TLS through
  rustls only (C001-NFR-004). The spec fixes only the wire behaviour below.

## §2 Endpoint and headers
- `POST {base}/v1/messages`, `base` from C001-REQ-0204: the `base_url` option, else
  `ANTHROPIC_BASE_URL`, an empty value counting as not set; default `https://api.anthropic.com`.
  A non-empty value that is not an absolute `http` or `https` URL fails before any request, the
  option at `build()` and the variable at session start, with no fallback to the default
  (ERR-CFG-016; C001-REQ-0236, C001-REQ-0237).
- **Proxy variables.** `HTTPS_PROXY`, `HTTP_PROXY` and `NO_PROXY` are honoured for every model
  request, the summary request and the secondary requests of the web tools included.
  - Each name is accepted in upper or lower case; the lower-case name wins when both are set. An
    empty value counts as not set.
  - **Windows**, where names that differ only in letter case are one variable (`http_proxy` and
    `HTTP_PROXY` are the same variable): each proxy variable is read under the name its entry in
    the merged environment carries, compared letter for letter as on the other systems. An entry
    `http_proxy` is read as `http_proxy`, and the case rule above then counts `HTTP_PROXY` as not
    set; an entry spelled another way, such as `Http_Proxy`, is not read. "The other proxy
    variables" (as in "the other three unset") means that no entry exists under any of the other
    names, compared letter for letter; on Windows a case variant of the set name names that same
    variable, so it is not unset once the set name is written. ERR-CFG-021 names the variable as its entry
    spells it ("Outcome" below).
  - `NO_PROXY` is a comma-separated list of host names or domain suffixes; `*` excludes every host.
  - Values come from the host process environment merged with the applied `env` settings key
    (C001-REQ-0815; C001-IF-001 §11). At each turn start the proxy variables of the `env` key,
    and no other variable of it, are re-applied from the reloaded settings files, merged with the
    host process values read at query start (C001-REQ-0836; Q-proxyreload-01, answered by P-01
    in Round 13 of the 10-spec questions log; rule in the `env` description of C001-IF-007). From the first request of that turn, every request listed above uses the
    re-applied values once they pass the check below (case 2).
  - The rules are own code in one proxy rule function of C001-COMP-002, shared by the model client
    and WebFetch's opt-in path (C001-ADR-001 point 4, C001-ADR-009 point 4).
- **Proxy value check** (Q-proxyscheme-01, answered by P-01 in Round 5, and Q-proxyscheme-02,
  Round 6, of the 20-plan questions log; Q-proxyscheme-03, answered by P-01 in Round 11, open
  sub-case O-3; C001-ADR-001 and C001-ADR-009 amendments of 2026-11-29):
  - **Checked values:** every non-empty value of `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY` and
    `http_proxy` in the merged environment, in this order, also a value that the case rule above
    hides behind its lower-case counterpart; an empty value counts as not set. `NO_PROXY` holds no
    URL and is not checked.
  - **Accepted:** an absolute URL with the scheme `http` or `https` (any letter case) and a host,
    the rule C001-REQ-0237 applies to the base URL; a port, user info (credentials, secrets under
    C001-NFR-003) and a path such as `/` are allowed.
  - **Rejected:** every other value: another scheme (`socks5://127.0.0.1:1080`, `socks5h://…`,
    `ftp://…`), a value without a scheme (`proxy.local:3128`, `127.0.0.1:3128`), or text that does
    not parse as a URL.
  - **Outcome:** one configuration error, ERR-CFG-021, naming the first rejected variable in the
    order above as its entry in the merged environment spells it (for example `https_proxy`, on
    Windows too; the environment block's spelling for a host value) and never its value. It is never retried
    under §7: no request is sent and no API retry message appears.
  - **Where it runs:** in the proxy rule function, at every evaluation of the merged proxy
    variables:
    1. at session start, before any request, whatever the base URL's scheme and whether the
       WebFetch opt-in is given: a start failure of the query or `Client` (C001-IF-001 §2), like an
       invalid `ANTHROPIC_BASE_URL` (C001-REQ-0239);
    2. at the first request of each turn whose merged proxy variables differ from the values that
       last passed the check, which happens when the turn-start reload re-applied changed proxy
       variables of the `env` settings key (the only part of `env` it re-applies; C001-REQ-0836,
       Q-proxyreload-01): the turn ends before that request with a
       result message of subtype `error_during_execution`, terminal reason `turn_setup_failed` and
       the ERR-CFG-021 message in `errors` (C001-REQ-0145, C001-REQ-0240); the session stays
       open, and the next turn evaluates again;
    3. on WebFetch's opt-in proxy path (C001-IF-012 §10 "Proxy use", C001-REQ-0634): the same
       error, never
       `network_failure`; as cases 1 and 2 run first on the same values, a WebFetch call does not
       meet an unchecked value.
- **Redirects** (C001-REQ-0241; Q-apiredirect-01, answered by P-01 in Round 14 of the 10-spec
  questions log, "Never follow"): the model client follows no redirect, for every request listed
  under "Proxy variables" (redirect policy none, C001-ADR-001 verification outcome). A response
  with a status from 300 to 399 is an API error: it is not retried (§7), no request is sent to the
  `Location` URL, and the error text names the status (ERR-API-009, category `unknown`). An
  agent-loop request ends the turn as for any other API error (C001-REQ-0224, C001-REQ-0225): the
  result text names the status, and `api_error_status` stays absent, as for every status below
  400 (C001-REQ-0225). The credential header (`x-api-key` or `authorization`) is therefore sent only in
  requests to the base URL (through the configured proxy when one applies), never to a host that
  a redirect names.
- No other host is contacted by the model layer (C001-NFR-006).
- WebFetch page requests are not model requests: they connect directly and ignore the proxy
  variables unless the application sets the opt-in `web_fetch_via_proxy` (C001-REQ-0628,
  C001-REQ-0629; C001-IF-001 §7, C001-IF-012 §10).
- Headers: `anthropic-version: 2023-06-01`; `content-type: application/json`;
  `accept: text/event-stream`; `user-agent: oxigent/<version>`; credential as `x-api-key: <key>`
  (C001-REQ-0201) or `authorization: Bearer <token>` (C001-REQ-0202). No `anthropic-beta` header
  is sent in CHG-001 (C001-REQ-1003, RK-12).
- Body: `"stream": true`; responses are server-sent events.

## §3 Request assembly
- **Order** (C001-REQ-0227): `tools` (C001-IF-012 §1), `system` (one text block: the system prompt
  snapshot, C001-REQ-1105), then `messages`. The project context is the first content block of the
  first user message, wrapped as `<project-context>…</project-context>` (C001-REQ-1108).
- **Tool results** (C001-REQ-0105, C001-REQ-0112): one user message per response, `tool_result`
  blocks first in call order, then the text and image blocks of user messages sent during the turn.
- **Thinking blocks** (C001-REQ-0220): every `thinking` and `redacted_thinking` block of the turn's
  earlier responses is sent back unchanged, signature included, in its assistant message. This is
  the Messages API rule for extended thinking with tool use ("preserving thinking blocks": the
  blocks of the assistant turn that requested tools must be passed back unmodified). Blocks of
  earlier turns are also kept unchanged, which keeps the prefix stable (C001-REQ-0220); **verify**
  at the oracle run.
- **pause_turn** (C001-REQ-0108): the paused response's content is appended unchanged as the last
  assistant message and the request is resent.
- **Model** (C001-REQ-0211): the resolved model ID. **max_tokens**: the model table's
  `max_output_tokens`, or 32 000 for a model absent from the table.
- **Thinking** (C001-REQ-0216, C001-REQ-0217, C001-REQ-0219): `"thinking": {"type": "adaptive"}`,
  `{"type": "enabled", "budget_tokens": N}` or `{"type": "disabled"}`; left out when the model table
  marks the mode unsupported (warning `model.unsupported_parameter`), for `disabled` by the model's
  `thinking.disabled` rule, which can depend on the effort (C001-IF-015; Q-modeltable-01); sent
  unchanged for a model absent from the table. `N` is at least 1024, checked by `build()` whatever the model
  (ERR-CFG-019, C001-REQ-0238); a budget at or above `max_tokens` is left to the API
  (C001-REQ-0224).
- **Effort** (C001-REQ-0218, C001-REQ-0219): `"output_config": {"effort": "<level>"}`, same
  leave-out rule (**verify** field placement).
- **Tool names** (C001-REQ-0302): every tool name matches `^[a-zA-Z0-9_-]{1,64}$`.
- **Server-side web tools** are never declared in agent-loop requests (C001-REQ-0601).

## §4 Prompt caching
- At most 4 `cache_control: {"type": "ephemeral"}` markers per request, which selects the 5-minute
  lifetime (C001-REQ-0228, C001-REQ-0229): marker 1 on the project-context block, or on the system
  block when there is no project context (end of the stable prefix); marker 2 on the last content
  block of the last message. Markers 3 and 4 are unused in CHG-001.
- Summary requests reuse the same prefix and markers (C001-REQ-1003).

## §5 Streaming and message production
- Events `message_start`, `content_block_start`, `content_block_delta` (`text_delta`,
  `input_json_delta`, `thinking_delta`, `signature_delta`), `content_block_stop`, `message_delta`,
  `message_stop`, `ping`, `error`.
- On `content_block_stop` the runtime emits the complete assistant message of that block before the
  stream event of the stop (C001-REQ-0121, C001-REQ-0124); with partial messages on, every received
  event except `ping` and `error` (§7) is emitted as a stream event in order (C001-REQ-0123). An
  event of a type that the API adds after this release is among them: it is forwarded unchanged,
  and C001-IF-003 accepts its type (Q-streamevent-01, C001-REQ-0117). A cut stream gets a
  synthetic `message_stop` (C001-REQ-0125).
- Usage: `message_start.message.usage` and the cumulative `message_delta.usage`; fields
  `input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`,
  `server_tool_use.web_search_requests` (C001-REQ-0230).

## §6 Server-side web search tool
Used only in the WebSearch tool's secondary request (C001-REQ-0620):
`{"type": "web_search_20250305", "name": "web_search", "max_uses": 8}` plus `allowed_domains` or
`blocked_domains`. Results come as `web_search_tool_result` blocks with `title` and `url` per
result.

**Version pinned: `web_search_20250305`** (Q-ratifycode-01, ratified by P-01 in Round 18 of the
10-spec questions log; code `c50e7b1`). The pin closes this section's earlier **verify** item and
the web-search item of C001-ADR-001 follow-up 2, not the follow-up as a whole: its other item, the
effort field placement, stays **verify** in §3. Checked against the live documentation on 2026-12-01: the newer
`web_search_20260209` adds dynamic filtering, which runs code on the server, and exists only on
some models. The secondary request goes to whatever model the query uses (C001-REQ-0626), so the
runtime pins the basic version, which every model with web search accepts. A later version is
adopted only by a spec revision.

## §7 Retry and failure classification
| Condition | Retry (C001-REQ-0221) | Notes |
|---|---|---|
| HTTP 429, 500–599 (529 = overloaded) | yes | `retry-after` as a number of seconds or an HTTP date is honoured as a minimum delay, capped at 60 s (a longer value counts as 60 s); any other form is ignored (Q-retryafter-01) |
| connection failure before response headers | yes | |
| no response headers within the header timeout | yes | default 60 s (Q-retry-01) |
| SSE `error` event before any assistant message of the response was emitted | yes, as its `error.type` (for example `overloaded_error` as 529) | |
| any failure after an assistant message of the response was emitted | no | C001-REQ-0226 |
| HTTP 401 or 403 with a key-helper credential | rerun the helper, resend, at most 2 times, no retry message | C001-REQ-0208 |
| HTTP 400 `invalid_request_error` whose message starts with `prompt is too long` (case-insensitive) | no; compaction path | C001-REQ-1011, C001-REQ-1013 |
| HTTP 300–399 (redirect) | no; never followed | ERR-API-009 (C001-REQ-0241, Q-apiredirect-01; §2 "Redirects") |
| other 4xx, unparseable response data | no | C001-REQ-0224 |
| proxy value rejected by the proxy value check of §2 | no; no request is sent | ERR-CFG-021 (Q-proxyscheme-01) |

Policy values: C001-IF-001 §4. HTTP 529 after the last retry falls back to the next untried model
(C001-REQ-0215). Categories: [errors.md](errors.md) §3.
