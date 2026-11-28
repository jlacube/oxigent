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
  Q-mclient-01, C001-CON-14); TLS through rustls only (C001-NFR-004). The spec fixes only the wire
  behaviour below.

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
  - `NO_PROXY` is a comma-separated list of host names or domain suffixes; `*` excludes every host.
  - Values come from the host process environment merged with the applied `env` settings key
    (C001-REQ-0815; C001-IF-001 §11).
  - The client ADR of 20-plan verifies that the chosen client follows these rules.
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
  marks the mode unsupported (warning `model.unsupported_parameter`); sent unchanged for a model
  absent from the table. `N` is at least 1024, checked by `build()` whatever the model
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
  event except `ping` is emitted as a stream event in order (C001-REQ-0123). A cut stream gets a
  synthetic `message_stop` (C001-REQ-0125).
- Usage: `message_start.message.usage` and the cumulative `message_delta.usage`; fields
  `input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`,
  `server_tool_use.web_search_requests` (C001-REQ-0230).

## §6 Server-side web search tool
Used only in the WebSearch tool's secondary request (C001-REQ-0620):
`{"type": "web_search_<version>", "name": "web_search", "max_uses": 8}` plus `allowed_domains` or
`blocked_domains`. Version: `web_search_20250305` is the version known at this step; 20-plan pins
the newest generally available version (**verify**). Results come as `web_search_tool_result`
blocks with `title` and `url` per result.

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
| other 4xx, unparseable response data | no | C001-REQ-0224 |

Policy values: C001-IF-001 §4. HTTP 529 after the last retry falls back to the next untried model
(C001-REQ-0215). Categories: [errors.md](errors.md) §3.
