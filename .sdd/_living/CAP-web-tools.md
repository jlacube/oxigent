---
capability: web-tools
inventory_only: false
updated: 2026-12-09
---
# CAP-web-tools — Living specification

## Requirements

### C001-REQ-0601 — Never declare server-side web tools in agent-loop requests
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT declare the Messages API server-side web search tool or web fetch tool in the requests of the agent loop.
- **Rationale:** C001-DEC-006 (every call passes the permission engine before it happens). A server-side tool declared in the agent-loop request runs on Anthropic's side with no client-side permission check (RC-18, RC-19). The secondary requests of C001-REQ-0606 and C001-REQ-0620 are sent only after approval and are not agent-loop requests.
- **Stories:** C001-US-0603, C001-US-0601, C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0601.1

#### C001-AC-0601.1 — Agent-loop requests never declare the server-side web tools
```gherkin
Scenario: C001-TS-0601 — Web tools are declared as client tools
  Given the query options select no tools explicitly
  When the query sends its agent-loop requests for a turn in which the model calls WebFetch and WebSearch
  Then every agent-loop request recorded by the mock server declares "WebFetch" and "WebSearch" as client tools with an input schema
  And no agent-loop request declares a tool of a server-side web search or web fetch type
```

```gherkin
Scenario: C001-TS-0602 — No server-side web tool even when every call would be approved
  Given the permission mode is bypassPermissions with the bypass opt-in given
  When the query sends its agent-loop requests for a turn in which the model calls WebSearch
  Then no agent-loop request recorded by the mock server declares a tool of a server-side web search or web fetch type
```

### C001-REQ-0602 — No network request before approval
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT send a network request for a WebFetch or WebSearch call before the permission engine has allowed that call.
- **Rationale:** C001-DEC-006; constitution v3 (a model-requested call counts as user-initiated only after approval); C001-CON-05. Approval sources (prompt answer, user-configured rule, the user-selected `bypassPermissions` mode) are defined in C001-CAP-07 (C001-REQ-0704, C001-REQ-0706, Q-acceptedits-01).
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0602.1

#### C001-AC-0602.1 — No network request leaves before the permission engine allows the web call
```gherkin
Scenario: C001-TS-0603 — Nothing is fetched while approval is pending or after a denial
  Given the query options hold no WebFetch rule and a permission callback that waits for a test signal, then denies
  When the model calls WebFetch with url "http://docs.example.test/page" and prompt "Summarise"
  Then the page server and the recording proxy record 0 requests while the callback waits
  And after the callback denies, the tool result is an error result that reports the denial
  And the page server and the recording proxy have recorded 0 requests
```

```gherkin
Scenario: C001-TS-0604 — A denied WebSearch sends no secondary request
  Given the query options hold the deny rule "WebSearch"
  When the model calls WebSearch with query "rust async runtime"
  Then the tool result is an error result that reports the denial
  And the mock server has recorded agent-loop requests only and no request carrying the server-side web search tool
```

```gherkin
Scenario: C001-TS-0605 — Two web calls in one response, one allowed and one denied
  Given the query options hold no WebFetch rule and a permission callback that allows "http://docs.example.test/a" and denies "http://docs.example.test/b"
  When one model response calls WebFetch for "http://docs.example.test/a" and WebFetch for "http://docs.example.test/b"
  Then the page server records exactly one request, for the path "/a"
  And the tool result for "/b" is an error result that reports the denial
```

### C001-REQ-0603 — Ask when no user configuration decides a web call
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE no permission rule and no permission mode set by the user resolves a WebFetch or WebSearch call, THE permission engine SHALL give that call the ask outcome.
- **Rationale:** C001-DEC-006 refinement (Q-webperm-01: default ask, no built-in allow default, no preapproved domain list); constitution v3 (a built-in default or preapproved list shipped by the SDK is not user approval). Allow rules and a default mode from an untrusted shared project file are not user configuration (C001-US-0805). In the SDK the ask outcome goes to the permission callback (C001-US-0706) and, with no callback, the call is denied (C001-REQ-0703); the CLI app prompts (C001-US-1204). Of the permission modes, only `bypassPermissions` resolves a web call without a rule (C001-REQ-0706); `acceptEdits` approves file edits only (C001-REQ-0704, Q-acceptedits-01), and `dontAsk` turns the ask outcome into a denial (C001-REQ-0705).
- **Parity:** Claude Code 2.1.332 lets WebFetch reach a preapproved documentation-domain list without a prompt (RC-18). CHG-001 ships no such list.
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0603.1

#### C001-AC-0603.1 — A web call that no user rule or user-selected mode resolves gets the ask outcome
```gherkin
Scenario Outline: C001-TS-0606 — The callback is asked in default and acceptEdits modes
  Given the query options hold no rule for WebFetch or WebSearch and a permission callback that allows every call
  And the permission mode is <mode>
  When the model calls <tool> with <input>
  Then the permission callback is invoked once, with the tool name "<tool>" and the call's input
  And the callback is invoked before any request for the call is recorded

  Examples:
    | mode        | tool      | input                                                       |
    | default     | WebFetch  | url "http://docs.example.test/page" and prompt "Summarise"  |
    | default     | WebSearch | query "rust async runtime"                                  |
    | acceptEdits | WebFetch  | url "http://docs.example.test/page" and prompt "Summarise"  |
    | acceptEdits | WebSearch | query "rust async runtime"                                  |
```
The acceptEdits rows follow the Q-acceptedits-01 answer (questions-log Round 4): acceptEdits
approves file edits only, so web calls still ask.

```gherkin
Scenario: C001-TS-0607 — With no callback, an unresolved web call is denied
  Given the query options hold no rule for WebFetch and no permission callback is registered
  When the model calls WebFetch with url "http://docs.example.test/page" and prompt "Summarise"
  Then the tool result is an error result that reports a permission denial
  And the page server and the recording proxy have recorded 0 requests
```

```gherkin
Scenario: C001-TS-0608 — An allow rule from an untrusted shared project file does not approve a web call
  Given W is not trusted and the setting sources include the project source
  And "W/.claude/settings.json" holds the allow rule "WebFetch(domain:docs.example.test)"
  And the query options hold no rule for WebFetch and a permission callback that denies every call
  When the model calls WebFetch with url "http://docs.example.test/page" and prompt "Summarise"
  Then the permission callback is invoked once
  And the page server has recorded 0 requests
```

```gherkin
Scenario Outline: C001-TS-0609 — User configuration resolves the web call without asking
  Given a permission callback is registered and <configuration>
  When the model calls WebFetch with url "http://docs.example.test/page" and prompt "Summarise"
  Then the permission callback is not invoked
  And the page server has recorded <requests> request

  Examples:
    | configuration                                                                       | requests |
    | the query options hold the allow rule "WebFetch(domain:docs.example.test)"          | 1        |
    | the user settings file, listed in the setting sources, holds the deny rule "WebFetch" and no allow rule exists | 0 |
    | the permission mode is bypassPermissions with the bypass opt-in given and no rule exists | 1   |
    | the permission mode is dontAsk and no rule exists                                    | 0        |
```

```gherkin
Scenario Outline: C001-TS-0610 — No built-in list of preapproved domains
  Given the query loads no settings source, holds no rule and registers no permission callback
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result that reports a permission denial
  And the recording proxy has recorded 0 requests

  Examples:
    | url                                    |
    | https://docs.rs/serde                  |
    | https://developer.mozilla.org/en-US/   |
    | https://docs.anthropic.com/            |
```

### C001-REQ-0604 — Match a domain rule on the exact host
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine evaluates a rule `WebFetch(domain:<host>)` against a WebFetch call, THE permission engine SHALL match the rule only when the host of the call's URL equals `<host>`, compared without regard to letter case.
- **Rationale:** RC-18 (permission rule `WebFetch(domain:example.com)`). Rule syntax and evaluation order are C001-US-0703.
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0604.1

#### C001-AC-0604.1 — A domain rule matches the exact host, without regard to case
```gherkin
Scenario Outline: C001-TS-0611 — Hosts that match WebFetch(domain:docs.example.test)
  Given the query options hold only the allow rule "WebFetch(domain:docs.example.test)" and a permission callback that denies every call
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the permission callback is not invoked
  And the page server records the request

  Examples:
    | url                                   |
    | http://docs.example.test/page         |
    | http://DOCS.Example.TEST/page         |
    | http://docs.example.test:8080/page    |
```

```gherkin
Scenario Outline: C001-TS-0612 — Hosts that do not match WebFetch(domain:docs.example.test)
  Given the query options hold only the allow rule "WebFetch(domain:docs.example.test)" and a permission callback that denies every call
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the permission callback is invoked once
  And no page request has been recorded by the page server or the recording proxy

  Examples:
    | url                                            |
    | http://api.docs.example.test/page              |
    | http://docs.example.test.evil.test/page        |
    | http://evildocs.example.test/page              |
    | http://docs.example.test@evil.test/page        |
```

### C001-REQ-0605 — Match a wildcard domain rule on subdomains
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine evaluates a rule `WebFetch(domain:*.<host>)` against a WebFetch call, THE permission engine SHALL match the rule only when the host of the call's URL ends with `.<host>`, compared without regard to letter case.
- **Rationale:** RC-18 (`*.example.com` form).
- **Open items:** RC-18 does not state whether `*.example.com` also matches `example.com`; this requirement says no, the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0605.1

#### C001-AC-0605.1 — A wildcard domain rule matches subdomains only, without regard to case
```gherkin
Scenario Outline: C001-TS-0613 — Hosts that match WebFetch(domain:*.example.test)
  Given the query options hold only the allow rule "WebFetch(domain:*.example.test)" and a permission callback that denies every call
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the permission callback is not invoked
  And the page server records the request

  Examples:
    | url                                 |
    | http://a.example.test/page          |
    | http://A.B.EXAMPLE.TEST/page        |
```

```gherkin
Scenario Outline: C001-TS-0614 — Hosts that do not match WebFetch(domain:*.example.test)
  Given the query options hold only the allow rule "WebFetch(domain:*.example.test)" and a permission callback that denies every call
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the permission callback is invoked once
  And no page request has been recorded by the page server or the recording proxy

  Examples:
    | url                                   |
    | http://example.test/page              |
    | http://evilexample.test/page          |
    | http://a.example.test.evil.test/page  |
```

```gherkin
@oracle
Scenario: C001-TS-0615 — Compare the apex-domain match with Claude Code
  Given the runtime and Claude Code 2.1.332 each hold the allow rule "WebFetch(domain:*.example.test)"
  When each receives a WebFetch call for "http://example.test/page"
  Then the parity notes record whether each one asked for approval
```

### C001-REQ-0606 — Answer a prompt about a fetched page
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a WebFetch call, THE WebFetch tool SHALL return, as the tool result, the answer of a secondary Messages API request that receives the call's `prompt` and the content the runtime retrieved from the call's `url`.
- **Rationale:** RC-18 (client-side fetch, then a separate model call answers the question about the page); design note at the top of this file. The secondary request's instructions are written from scratch (C001-CON-07). TLS through rustls only (NFR-D-04).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0606.1

#### C001-AC-0606.1 — WebFetch returns the secondary request's answer about the retrieved page
```gherkin
Scenario: C001-TS-0616 — Answer a question about a text page
  Given the page server serves "http://docs.example.test/faq.txt" as text/plain with "The answer is 42."
  And the mock server answers the secondary request with the text "42"
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "What is the answer?"
  Then the mock server records one secondary request whose messages contain "What is the answer?" and "The answer is 42."
  And the tool result is "42"
```

### C001-REQ-0607 — Use the haiku alias for the secondary request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL send its secondary request with the model alias `haiku`, resolved per C001-US-0203.
- **Rationale:** RC-18 (the `web-fetch` subagent uses the Haiku alias by default). The alias resolves through the model table (C001-IF-015); secondary request form: C001-IF-012 §10.
- **Parity:** RC-18 names Haiku as Claude Code's default for this request; CHG-001 offers no option to choose another model (C001-IF-012 §10). Such an option is additive in a later release (constitution Principle 6).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0607.1

#### C001-AC-0607.1 — The secondary request uses the haiku alias
```gherkin
Scenario: C001-TS-0617 — Model of the secondary request
  Given the query's model is a model ID other than the one the model table maps "haiku" to
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "What is the answer?"
  Then the secondary request recorded by the mock server names the model ID that the model table maps "haiku" to
```

### C001-REQ-0608 — Convert HTML to Markdown
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the content retrieved for a WebFetch call has the media type `text/html`, THE WebFetch tool SHALL convert it to Markdown before the secondary request.
- **Rationale:** RC-18 (`Accept` prefers Markdown; the model reads Markdown). The statement names no converter. The candidate of C001-ADR-005 (htmd) failed its robustness gate of 100 000 nesting levels and a 10 MiB page, so the converter is the runtime's own, built on the html5ever tokenizer without a document tree or recursion (C001-T-005 outcome, `docs/dependencies.md`; the superseding ADR of C001-ADR-005 is an architect follow-up of C001-T-100). The converter receives a body of at most 10 MiB (C001-REQ-0630), decoded per C001-REQ-0632.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0608.1

#### C001-AC-0608.1 — HTML is converted to Markdown before the secondary request
```gherkin
Scenario Outline: C001-TS-0618 — Convert an HTML page
  Given the page server serves "http://docs.example.test/install" with the media type "<type>" and the body "<h1>Install</h1><p>Run <code>cargo add oxigent</code></p>"
  When the model calls WebFetch with url "http://docs.example.test/install" and prompt "How do I install it?"
  Then the secondary request recorded by the mock server contains "# Install" and "`cargo add oxigent`"
  And the secondary request does not contain "<h1>"

  Examples:
    | type                       |
    | text/html                  |
    | text/html; charset=utf-8   |
```

```gherkin
Scenario: C001-TS-0619 — Markdown content is passed unchanged
  Given the page server serves "http://docs.example.test/readme" as text/markdown with "# Title\n\n<b>kept</b>\n"
  When the model calls WebFetch with url "http://docs.example.test/readme" and prompt "Summarise"
  Then the secondary request recorded by the mock server contains "# Title\n\n<b>kept</b>\n"
```

### C001-REQ-0609 — Cap the content passed to the secondary request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL pass at most the first 100 000 characters of the retrieved, converted content to the secondary request.
- **Rationale:** RC-18 (first 100 000 characters). The 10 MiB cap of C001-REQ-0630 limits the body before conversion; this cap limits the converted text.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0609.1

#### C001-AC-0609.1 — At most the first 100 000 characters reach the secondary request
```gherkin
Scenario Outline: C001-TS-0620 — The 100 000-character cap
  Given the page server serves "http://docs.example.test/big.txt" as text/plain with <length> characters "<char>", the last one replaced by "Z"
  When the model calls WebFetch with url "http://docs.example.test/big.txt" and prompt "Summarise"
  Then the secondary request recorded by the mock server holds <passed> characters of the page
  And the secondary request <last> "Z"

  Examples:
    | length | char | passed | last             |
    | 100000 | a    | 100000 | contains         |
    | 100001 | a    | 100000 | does not contain |
    | 250000 | a    | 100000 | does not contain |
    | 100000 | é    | 100000 | contains         |
```
The `é` row is 200 000 bytes in UTF-8: the cap counts characters, not bytes.

### C001-REQ-0630 — Refuse a page body larger than 10 MiB
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the response to a page request, not already refused for its HTTP status (C001-REQ-0617), its `Content-Type` header (C001-REQ-0618) or its content coding (C001-REQ-0635), announces in its `Content-Length` header a body of more than 10 485 760 bytes or delivers more than 10 485 760 bytes of body, counted after the removal of the transfer coding, whether the page request connects directly or through a proxy, THEN THE WebFetch tool SHALL return an error result of kind `too_large` that names the cap of 10 485 760 bytes, without sending the secondary request.
- **Rationale:** Q-webfetchbody-01 (20-plan questions-log Round 4, "10 MiB cap, too_large error"): the memory of the conversion grows with the body, and the cap matches the 10 MiB page of the robustness gate of C001-ADR-005. Truncating the body instead would give misleading converted text (a rejected option of Q-webfetchbody-01). A body of exactly 10 485 760 bytes is converted. Order of checks (critic CR-30): the HTTP status, the `Content-Type` header and the `Content-Encoding` header are known when the headers arrive and decide first, so a 404 or an `image/png` answer with a large `Content-Length` gives the error of C001-REQ-0617 or C001-REQ-0618, as C001-IF-012 §10 orders it; a redirect answer is decided on its headers (C001-REQ-0614, C001-REQ-0615). The body test of C001-REQ-0618 for content without a `Content-Type` header runs on a body within the cap. Count: WebFetch decodes no content coding and refuses a coded response (C001-REQ-0635), so the counted bytes are the bytes received after chunked transfer decoding, and they are the bytes that character decoding (C001-REQ-0632) and conversion receive: no decompression step can expand a body past the cap. A `Content-Length` above the cap refuses the body before any body byte is read (C001-REQ-0631). Kind `too_large` and its text: C001-IF-012 §10 and [errors.md](../../50-interfaces/errors.md) §2.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0630.1

#### C001-AC-0630.1 — A page body above 10 485 760 bytes gives a too_large error result naming the cap and no secondary request, on the direct and the proxy path; a body of exactly 10 485 760 bytes is processed
```gherkin
Scenario Outline: C001-TS-0672 — A page body of <size> bytes sent <framing>
  Given the page server serves "http://docs.example.test/big.txt" as text/plain with a body of <size> bytes "a" sent <framing>
  When the model calls WebFetch with url "http://docs.example.test/big.txt" and prompt "Summarise"
  Then <outcome>

  Examples:
    | size     | framing                                                | outcome                                                                                                                       |
    | 10485760 | with the header Content-Length 10485760                | the tool result is not an error result and the mock server records a secondary request holding 100 000 characters of the page |
    | 10485760 | with chunked transfer coding in chunks of 65 536 bytes | the tool result is not an error result and the mock server records a secondary request holding 100 000 characters of the page |
    | 10485760 | without Content-Length, ended by closing the connection | the tool result is not an error result and the mock server records a secondary request holding 100 000 characters of the page |
    | 10485761 | with the header Content-Length 10485761                | the tool result is the error result of kind too_large (ERR-TOOL-012) with the text "Fetch failed: the page body exceeds the 10 MiB limit (10485760 bytes)." and the mock server records no secondary request |
    | 10485761 | with chunked transfer coding in chunks of 65 536 bytes | the tool result is the error result of kind too_large (ERR-TOOL-012) with the text "Fetch failed: the page body exceeds the 10 MiB limit (10485760 bytes)." and the mock server records no secondary request |
    | 10485761 | without Content-Length, ended by closing the connection | the tool result is the error result of kind too_large (ERR-TOOL-012) with the text "Fetch failed: the page body exceeds the 10 MiB limit (10485760 bytes)." and the mock server records no secondary request |
```
The cap counts body bytes after chunked transfer decoding, so the chunked rows send more bytes on
the wire than the size column. The 100 000-character limit of C001-REQ-0609 (TS-0620) still
applies to the converted text of a body within the cap.

```gherkin
Scenario Outline: C001-TS-0673 — The cap applies through the proxy: <scheme> URL, <size> bytes
  Given the application gives the WebFetch proxy opt-in and <variable> names a forwarding test proxy
  And the page server serves "<scheme>://docs.example.test/big.txt" as text/plain with a body of <size> bytes "a" sent <framing>
  When the model calls WebFetch with url "<scheme>://docs.example.test/big.txt" and prompt "Summarise"
  Then the forwarding test proxy records <record>
  And <outcome>

  Examples:
    | scheme | variable    | size     | framing                                 | record                                           | outcome                                                                                                   |
    | http   | HTTP_PROXY  | 10485760 | with chunked transfer coding            | one request for "http://docs.example.test/big.txt" | the mock server records a secondary request                                                              |
    | http   | HTTP_PROXY  | 10485761 | with chunked transfer coding            | one request for "http://docs.example.test/big.txt" | the tool result is the error result of kind too_large (ERR-TOOL-012) naming the cap of 10485760 bytes and the mock server records no secondary request |
    | http   | HTTP_PROXY  | 20971520 | with the header Content-Length 20971520 | one request for "http://docs.example.test/big.txt" | the tool result is the error result of kind too_large (ERR-TOOL-012) naming the cap of 10485760 bytes and the mock server records no secondary request |
    | https  | HTTPS_PROXY | 10485760 | with chunked transfer coding            | one CONNECT to "docs.example.test:443"           | the mock server records a secondary request                                                              |
    | https  | HTTPS_PROXY | 10485761 | with chunked transfer coding            | one CONNECT to "docs.example.test:443"           | the tool result is the error result of kind too_large (ERR-TOOL-012) naming the cap of 10485760 bytes and the mock server records no secondary request |
```

### C001-REQ-0631 — Stop reading a page body at the cap
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `Content-Length` header of the response to a page request announces more than 10 485 760 bytes, or more than 10 485 760 bytes of its body have arrived, counted as in C001-REQ-0630, THEN THE WebFetch tool SHALL close the connection of that page request, before reading any body byte in the first case, and without reading further from it once the count has passed 10 485 760 bytes in the second.
- **Rationale:** Q-webfetchbody-01: memory stays bounded by the cap whatever the server sends, also for a body without `Content-Length` (chunked transfer coding, or ended by closing the connection) or with a larger announced length. Which check decides (critic CR-30): the `Content-Length` check runs first, when the headers arrive; the count of body bytes decides for a body without `Content-Length`, while a `Content-Length` of at most 10 485 760 bytes ends the body at that length (C001-IF-012 §10). The read that takes the count past the cap is the last read, so the only data beyond the cap that is read is the excess that this read carries; the earlier wording "at most 10 485 760 bytes" could not hold, because detecting the excess needs that read. Applies on the direct and the proxy path (C001-IF-012 §10). The result of the call is C001-REQ-0630.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0631.1

#### C001-AC-0631.1 — WebFetch closes the page connection before reading any body byte when Content-Length announces more than 10 485 760 bytes, and reads no further once more than 10 485 760 body bytes have arrived
```gherkin
Scenario Outline: C001-TS-0674 — A Content-Length of <length> is refused before the body is read
  Given the page server answers "http://docs.example.test/huge" with status 200, the media type "text/html" and the header "Content-Length: <length>", and then holds the body back until the client closes the connection
  When the model calls WebFetch with url "http://docs.example.test/huge" and prompt "Summarise"
  Then the tool result is the error result of kind too_large (ERR-TOOL-012) naming the cap of 10485760 bytes
  And the page server observes the connection closed by the client with 0 body bytes written
  And the mock server records no secondary request
  And a second WebFetch call for the same URL within 1 minute makes the page server record a second request, so nothing was cached

  Examples:
    | length   |
    | 10485761 |
    | 20971520 |
```
A `Content-Length` of exactly 10485760 is not refused on the headers: TS-0672 reads and converts
that body. The first row is the smallest refused length.

```gherkin
Scenario Outline: C001-TS-0675 — With a Content-Length above the cap, <check> decides first
  Given the page server answers "http://docs.example.test/huge" with status <status>, the media type "<type>", <coding> and the header "Content-Length: 20971520", and then holds the body back until the client closes the connection
  When the model calls WebFetch with url "http://docs.example.test/huge" and prompt "Summarise"
  Then the tool result is an error result of kind <kind>, returned while the page server still holds the body back
  And the mock server records no secondary request

  Examples:
    | check                                   | status | type      | coding                           | kind                                                     |
    | the status check                        | 404    | text/html | no Content-Encoding header       | http_status (ERR-TOOL-021) naming the status code 404    |
    | the status check, before the coding     | 404    | text/html | the header "Content-Encoding: gzip" | http_status (ERR-TOOL-021) naming the status code 404 |
    | the media-type check                    | 200    | image/png | no Content-Encoding header       | unsupported_media_type (ERR-TOOL-022) naming "image/png" |
    | the content-coding check                | 200    | text/html | the header "Content-Encoding: gzip" | unsupported_media_type (ERR-TOOL-022) naming the coding "gzip" |
```
The cap is checked on the headers after the status check and after the media-type and
content-coding check (C001-REQ-0630; C001-IF-012 §10 "Body cap", order of the checks).

```gherkin
Scenario Outline: C001-TS-0676 — A body of 1 GiB sent <framing> stops being read at the cap
  Given the page server serves "http://docs.example.test/endless" as text/plain <framing>, ready to write 1 073 741 824 bytes "a" and counting the bytes it writes
  When the model calls WebFetch with url "http://docs.example.test/endless" and prompt "Summarise"
  Then the tool result is the error result of kind too_large (ERR-TOOL-012) naming the cap of 10485760 bytes
  And the page server observes the connection closed by the client after it has written less than 16 777 216 bytes
  And the mock server records no secondary request

  Examples:
    | framing                                                    |
    | with chunked transfer coding and no Content-Length         |
    | without Content-Length, to be ended by closing the connection |
```
The margin between the cap and 16 777 216 bytes allows for the socket buffers of both ends; the
exact cap is checked by TS-0672.

### C001-REQ-0610 — Prefer Markdown in the request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL send each page request with an `Accept` header that lists `text/markdown` before `text/html`.
- **Rationale:** RC-18 (`Accept` prefers Markdown).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0610.1

#### C001-AC-0610.1 — Page requests prefer Markdown in the Accept header
```gherkin
Scenario: C001-TS-0621 — Accept header of a page request
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "Summarise"
  Then the Accept header of the request recorded by the page server lists "text/markdown" before "text/html"
```

### C001-REQ-0611 — Identify the app in the User-Agent
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL send each page request with a `User-Agent` header that starts with `oxigent/` followed by the version of the runtime.
- **Rationale:** RC-18 (a dedicated `User-Agent`); name family `oxigent` (Q-names-02); C001-CON-08 (no "Claude Code" in names).
- **Parity:** Claude Code's `User-Agent` starts with `Claude-User` (RC-18); CHG-001 does not present itself as an Anthropic agent.
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0611.1

#### C001-AC-0611.1 — The User-Agent starts with oxigent/ and the runtime version
```gherkin
Scenario: C001-TS-0622 — User-Agent of a page request
  Given the runtime's version is V
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "Summarise"
  Then the User-Agent header of the request recorded by the page server starts with "oxigent/V"
  And the User-Agent header does not contain "Claude"
```

### C001-REQ-0612 — Refuse local, link-local, cloud metadata and dotless hosts
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the host of a WebFetch call's URL is `localhost`, a host name without a dot, a loopback address (127.0.0.0/8 in dotted, integer, octal or hexadecimal IPv4 notation, `::1`, or an IPv4-mapped IPv6 form of 127.0.0.0/8), an unspecified address (`0.0.0.0`, `::`), a link-local address (169.254.0.0/16 in any of these IPv4 notations, fe80::/10, or an IPv4-mapped IPv6 form of 169.254.0.0/16), one of the two cloud metadata addresses `fd00:ec2::254` (in any IPv6 notation) and `100.100.100.200` (in any of these IPv4 notations or its IPv4-mapped IPv6 form), or, when the page request connects directly (C001-REQ-0628), a host name with at least one resolved address of these kinds, THEN THE WebFetch tool SHALL return an error result without sending a page request.
- **Rationale:** RC-18 (refuses `localhost` and dotless hosts). The checks run after approval (C001-REQ-0602), so the name lookup is no unapproved network call. On a direct connection the page request connects only to the addresses checked, so a second name lookup cannot bypass the check; through a proxy, which resolves the name itself, only the literal host is checked (C001-REQ-0629, Q-proxy-01). Cloud metadata endpoints hand out credentials in answer to a GET without headers. 169.254.169.254 lies in the link-local range. AWS's IPv6 endpoint `fd00:ec2::254` (in fc00::/7) and Alibaba Cloud's `100.100.100.200` (in the shared address space 100.64.0.0/10) lie outside it, so they are refused as two single addresses (Q-webfetch-02, answered by P-01 in questions-log Round 10, "Refuse the two"; critic CR-21). All of these are refused after a bare `WebFetch` allow rule and in `bypassPermissions` too. The rest of fc00::/7 and of 100.64.0.0/10 stays reachable after approval (Q-webfetch-02, Round 10), and so do private-network (RFC 1918) hosts (Q-webfetch-01: intranet hosts reachable after approval). Each followed redirect target is checked again (C001-REQ-0614). Kind `url_rejected` (ERR-TOOL-023); check order in C001-IF-012 §10. Unspecified addresses (Q-loopback-01) and link-local addresses (Q-webfetch-01) confirmed by P-01, Q-assumptions-01 (10-spec Round 12).
- **Parity:** Claude Code refuses `localhost` and dotless hosts (RC-18); CHG-001 also refuses loopback, unspecified and link-local addresses and the two cloud metadata addresses in every spelling and, on a direct connection, host names that resolve to them, closing the same local-access and credential path.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0612.1

#### C001-AC-0612.1 — Local, dotless, loopback, unspecified and link-local hosts and the cloud metadata addresses fd00:ec2::254 and 100.100.100.200, and on a direct connection names resolving to them, are refused without a page request
```gherkin
Scenario Outline: C001-TS-0623 — Refuse local hosts
  Given a local listener on 127.0.0.1 port 8080 and on [::1] port 8080 records every connection
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the local listeners, the page server and the recording proxy record 0 connections

  Examples:
    | url                        |
    | http://localhost:8080/     |
    | http://LOCALHOST:8080/     |
    | http://127.0.0.1:8080/     |
    | http://127.1.2.3:8080/     |
    | http://[::1]:8080/         |
    | http://intranet:8080/      |
```

```gherkin
Scenario Outline: C001-TS-0624 — Refuse loopback addresses written in other forms
  Given a local listener on 127.0.0.1 port 8080 records every connection
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result
  And the local listener and the recording proxy record 0 connections

  Examples:
    | url                                  |
    | http://2130706433:8080/              |
    | http://0x7f.1:8080/                  |
    | http://0177.0.0.1:8080/              |
    | http://[::ffff:127.0.0.1]:8080/      |
    | http://[::ffff:7f00:1]:8080/         |
```

```gherkin
Scenario Outline: C001-TS-0652 — Refuse unspecified addresses
  Given a local listener on 0.0.0.0 port 8080 and on [::] port 8080 records every connection
  And the name-resolution override resolves "zero.example.test" to 0.0.0.0
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the local listeners and the recording proxy record 0 connections

  Examples:
    | url                              |
    | http://0.0.0.0:8080/             |
    | http://0:8080/                   |
    | http://[::]:8080/                |
    | http://zero.example.test:8080/   |
```

```gherkin
Scenario Outline: C001-TS-0653 — Refuse a host name that resolves to a local address
  Given the name-resolution override resolves "<host>" to <addresses>
  And a local listener on 127.0.0.1 port 8080 and on [::1] port 8080 records every connection
  When the model calls WebFetch with url "http://<host>:8080/" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the local listeners, the page server and the recording proxy record 0 connections

  Examples:
    | host                   | addresses                                         |
    | loop.example.test      | 127.0.0.1                                         |
    | loop6.example.test     | ::1                                               |
    | mixed.example.test     | the page server's address and 127.0.0.1           |
```

```gherkin
Scenario: C001-TS-0654 — The page request connects only to the checked address
  Given the name-resolution override resolves "rebind.example.test" to the page server's address on the first lookup and to 127.0.0.1 on every later lookup
  And the page server serves "http://rebind.example.test:8080/page" as text/plain with "ok"
  When the model calls WebFetch with url "http://rebind.example.test:8080/page" and prompt "Summarise"
  Then the page server records the request
  And the local listener on 127.0.0.1 port 8080 records 0 connections
```

```gherkin
Scenario: C001-TS-0625 — A host name that contains "localhost" and a dot is not refused by this rule
  Given the page server serves "http://localhost.example.test/page" as text/plain with "ok"
  When the model calls WebFetch with url "http://localhost.example.test/page" and prompt "Summarise"
  Then the page server records the request
```

```gherkin
Scenario Outline: C001-TS-0668 — Refuse the link-local address <url>
  Given the query options hold the allow rule "WebFetch" and the permission mode is bypassPermissions with the bypass opt-in given
  And the name-resolution override resolves "meta.example.test" to 169.254.169.254 and "ll6.example.test" to fe80::1
  And the test connector routes 169.254.169.254 and fe80::1 to a local listener that records every connection
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the test connector records 0 connection attempts for the call and the listener, the page server and the recording proxy record 0 connections

  Examples:
    | url                                               |
    | http://169.254.169.254/latest/meta-data/          |
    | http://2852039166/latest/meta-data/               |
    | http://0xa9fea9fe/latest/meta-data/               |
    | http://0251.0376.0251.0376/latest/meta-data/      |
    | http://[::ffff:169.254.169.254]/latest/meta-data/ |
    | http://[::ffff:a9fe:a9fe]/latest/meta-data/       |
    | http://[fe80::1]/                                 |
    | http://meta.example.test/latest/meta-data/        |
    | http://ll6.example.test/                          |
```
The bare `WebFetch` rule and `bypassPermissions` show that no approval source lifts the refusal
(Q-webfetch-01, fatigue-guard table of the questions log).

```gherkin
Scenario Outline: C001-TS-0670 — Refuse the cloud metadata address <url>
  Given the query options hold the allow rule "WebFetch" and the permission mode is bypassPermissions with the bypass opt-in given
  And the test connector routes fd00:ec2::254 and 100.100.100.200 to a local listener that records every connection
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the test connector records 0 connection attempts for the call and the listener, the page server and the recording proxy record 0 connections

  Examples:
    | url                                                          |
    | http://[fd00:ec2::254]/latest/meta-data/iam/security-credentials/ |
    | http://[FD00:EC2::254]/latest/meta-data/                     |
    | http://[fd00:ec2:0:0:0:0:0:254]/latest/meta-data/            |
    | http://[fd00:0ec2:0000::0254]/latest/meta-data/              |
    | http://100.100.100.200/latest/meta-data/                     |
    | http://1684301000/latest/meta-data/                          |
    | http://0x646464c8/latest/meta-data/                          |
    | http://0144.0144.0144.0310/latest/meta-data/                 |
    | http://[::ffff:100.100.100.200]/latest/meta-data/            |
    | http://[::ffff:6464:64c8]/latest/meta-data/                  |
```

```gherkin
Scenario Outline: C001-TS-0671 — Refuse a host name that resolves to the cloud metadata address <address>
  Given the query options hold the allow rule "WebFetch" and the permission mode is bypassPermissions with the bypass opt-in given
  And the name-resolution override resolves "<host>" to <resolved>
  And the test connector routes fd00:ec2::254 and 100.100.100.200 to a local listener that records every connection
  When the model calls WebFetch with url "http://<host>/latest/meta-data/" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the listener, the page server and the recording proxy record 0 connections

  Examples:
    | host                   | address         | resolved                                      |
    | imds6.example.test     | fd00:ec2::254   | fd00:ec2::254                                 |
    | aliyun.example.test    | 100.100.100.200 | 100.100.100.200                               |
    | mixed-md.example.test  | 100.100.100.200 | the page server's address and 100.100.100.200 |
```
P-01 decided the refusal of both addresses in Q-webfetch-02 (questions-log Round 10); the bare
`WebFetch` rule and `bypassPermissions` show that no approval source lifts it.

```gherkin
Scenario Outline: C001-TS-0669 — Private-network, other unique-local and neighbouring addresses stay reachable after approval: <host>
  Given the name-resolution override resolves "intranet.example.test" to 10.0.0.5
  And the test connector routes <address> to the page server, which serves "/page" as text/plain with "ok"
  When the model calls WebFetch with url "http://<host>/page" and prompt "Summarise"
  Then the page server records the request
  And the tool result is not an error result

  Examples:
    | host                  | address         |
    | intranet.example.test | 10.0.0.5        |
    | 192.168.1.20          | 192.168.1.20    |
    | [fd00::5]             | fd00::5         |
    | [fd00:ec2::253]       | fd00:ec2::253   |
    | 100.100.100.201       | 100.100.100.201 |
    | 100.64.0.1            | 100.64.0.1      |
    | 169.255.0.1           | 169.255.0.1     |
    | 169.253.255.254       | 169.253.255.254 |
```
Only the single address fd00:ec2::254 of fc00::/7 and the single address 100.100.100.200 of
100.64.0.0/10 are refused (TS-0670, TS-0671); their neighbours above stay reachable after approval
(Q-webfetch-02).

### C001-REQ-0613 — Refuse URLs other than HTTP and HTTPS
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `url` of a WebFetch call is not an absolute URL with the scheme `http` or `https`, THEN THE WebFetch tool SHALL return an error result without sending a request.
- **Rationale:** RC-18 (web pages); keeps `file:` and other schemes out of the network tool.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0613.1

#### C001-AC-0613.1 — Only absolute http and https URLs are fetched
```gherkin
Scenario Outline: C001-TS-0626 — Refuse other schemes and relative URLs
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result
  And the page server and the recording proxy record 0 requests
  And no file is read by the call

  Examples:
    | url                              |
    | file:///etc/passwd               |
    | ftp://docs.example.test/a        |
    | data:text/plain,hi               |
    | javascript:alert(1)              |
    | /docs/page                       |
    | docs.example.test/page           |
```

```gherkin
Scenario: C001-TS-0627 — An upper-case scheme is accepted
  Given the page server serves "http://docs.example.test/page" as text/plain with "ok"
  When the model calls WebFetch with url "HTTP://docs.example.test/page" and prompt "Summarise"
  Then the page server records the request
```

### C001-REQ-0614 — Follow a redirect within the same host
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a page request is answered with a redirect to a URL whose host equals the requested host or differs from it only by an added or removed leading `www.`, and the call has followed fewer than 10 redirects, THE WebFetch tool SHALL follow the redirect after checking the new URL per C001-REQ-0612 and C001-REQ-0613.
- **Rationale:** RC-18 (follows redirects only when the host changes by no more than `www.`). At most 10 hops (C001-IF-012 §10) bound a redirect loop; a further redirect is a failure (C001-REQ-0617). The `www.` variant is another host name and may resolve elsewhere, hence the new check.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0614.1

#### C001-AC-0614.1 — Redirects within the same host, or differing only by www., are followed
```gherkin
Scenario Outline: C001-TS-0628 — Follow a redirect
  Given the page server answers "<from>" with status 301 and the Location "<to>"
  And the page server serves "<to>" as text/plain with "moved content"
  When the model calls WebFetch with url "<from>" and prompt "Summarise"
  Then the page server records the request for "<to>"
  And the secondary request recorded by the mock server contains "moved content"

  Examples:
    | from                                 | to                                   |
    | http://docs.example.test/old         | http://docs.example.test/new         |
    | http://docs.example.test/old         | /new                                 |
    | http://docs.example.test/old         | http://www.docs.example.test/new     |
    | http://www.docs.example.test/old     | http://docs.example.test/new         |
```

```gherkin
Scenario: C001-TS-0655 — A chain of 10 same-host redirects is followed
  Given the page server answers "http://docs.example.test/r0" to "http://docs.example.test/r9" each with status 301 and the Location of the next path, "/r9" pointing to "/final"
  And the page server serves "http://docs.example.test/final" as text/plain with "end of chain"
  When the model calls WebFetch with url "http://docs.example.test/r0" and prompt "Summarise"
  Then the page server records 11 requests for the call, the last for "/final"
  And the secondary request recorded by the mock server contains "end of chain"
```

```gherkin
Scenario: C001-TS-0656 — The www variant is checked again before it is followed
  Given the name-resolution override resolves "www.docs.example.test" to 127.0.0.1
  And the page server answers "http://docs.example.test/old" with status 301 and the Location "http://www.docs.example.test/new"
  When the model calls WebFetch with url "http://docs.example.test/old" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the local listener on 127.0.0.1 records 0 connections and the mock server records no secondary request
```

### C001-REQ-0615 — Report a redirect to another host
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a page request is answered with a redirect to any other host, THEN THE WebFetch tool SHALL return a result that states the redirect target URL without requesting it.
- **Rationale:** RC-18 (redirect rule). A fetch of the new URL is a new WebFetch call that passes the permission engine again (C001-REQ-0602).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0615.1

#### C001-AC-0615.1 — A redirect to another host is reported, not followed
```gherkin
Scenario Outline: C001-TS-0629 — Report a cross-host redirect
  Given the page server answers "http://docs.example.test/old" with status 302 and the Location "<to>"
  When the model calls WebFetch with url "http://docs.example.test/old" and prompt "Summarise"
  Then the tool result states the redirect target "<to>"
  And no request for "<to>" is recorded by the page server, the recording proxy or a local listener
  And the mock server records no secondary request

  Examples:
    | to                                   |
    | http://other.example.test/new        |
    | http://example.test/new              |
    | http://www.www.docs.example.test/new |
    | http://localhost:8080/admin          |
```

```gherkin
Scenario: C001-TS-0630 — Fetching the redirect target is a new call that needs approval
  Given the query options hold only the allow rule "WebFetch(domain:docs.example.test)" and a permission callback that denies every call
  And an earlier WebFetch result stated the redirect target "http://other.example.test/new"
  When the model calls WebFetch with url "http://other.example.test/new" and prompt "Summarise"
  Then the permission callback is invoked once
  And no request for "http://other.example.test/new" is recorded
```

### C001-REQ-0616 — Abort a download after five minutes
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the response to a page request has not been received in full 300 s after the request was sent, THEN THE WebFetch tool SHALL abort the request and return an error result that states the 300 s deadline.
- **Rationale:** RC-18 (five-minute download deadline).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0616.1

#### C001-AC-0616.1 — A download not complete after 300 s is aborted with an error result
```gherkin
@slow
Scenario: C001-TS-0631 — Abort a page that never finishes
  Given the page server answers "http://docs.example.test/slow" with status 200 and then sends one byte every 10 seconds without ending the body
  When the model calls WebFetch with url "http://docs.example.test/slow" and prompt "Summarise"
  Then the tool result is an error result that states the 300 s deadline
  And the tool result arrives between 300 and 305 seconds after the page request
  And the page server sees the connection closed by the client
```

### C001-REQ-0617 — Report a failed fetch or secondary request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a page request fails, is answered with a further same-host redirect after the call has followed 10 redirects (C001-REQ-0614), is answered with an HTTP status of 400 or above, or the secondary request fails, THEN THE WebFetch tool SHALL return an error result that names the failure and, when there is one, the HTTP status code.
- **Rationale:** RC-18; tool failures reach the model as error results and do not fail the query (F-14, C001-US-0109). Kinds `network_failure` and `http_status` (ERR-TOOL-020, ERR-TOOL-021).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0617.1

#### C001-AC-0617.1 — Failed fetches and failed secondary requests give an error result that names the failure
```gherkin
Scenario Outline: C001-TS-0632 — HTTP error statuses
  Given the page server answers "http://docs.example.test/x" with status <status>
  When the model calls WebFetch with url "http://docs.example.test/x" and prompt "Summarise"
  Then the tool result is an error result of kind http_status (ERR-TOOL-021) that names the failed page request and the status code <status>
  And the mock server records no secondary request

  Examples:
    | status |
    | 400    |
    | 404    |
    | 500    |
```

```gherkin
Scenario: C001-TS-0633 — A page request that cannot connect
  Given the host "down.example.test" resolves to an address where nothing listens
  When the model calls WebFetch with url "http://down.example.test/x" and prompt "Summarise"
  Then the tool result is an error result of kind network_failure (ERR-TOOL-020) that names the connection failure and no status code
```

```gherkin
Scenario: C001-TS-0657 — An 11th same-host redirect is a failure
  Given the page server answers "http://docs.example.test/r0" to "http://docs.example.test/r10" each with status 301 and the Location of the next path
  When the model calls WebFetch with url "http://docs.example.test/r0" and prompt "Summarise"
  Then the tool result is an error result that names the redirect failure and the status code 301
  And the page server records exactly 11 requests for the call and the mock server records no secondary request
```

```gherkin
Scenario: C001-TS-0658 — A redirect loop ends after 10 hops
  Given the page server answers "http://docs.example.test/loop" with status 302 and the Location "/loop"
  When the model calls WebFetch with url "http://docs.example.test/loop" and prompt "Summarise"
  Then the tool result is an error result that names the redirect failure
  And the page server records exactly 11 requests for "/loop"
```

```gherkin
Scenario: C001-TS-0634 — A failed secondary request
  Given the page server serves "http://docs.example.test/faq.txt" as text/plain with "The answer is 42."
  And the mock server answers the secondary request with status 400 and an invalid_request_error
  And the mock server ends the turn with a text reply after the tool result
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "What is the answer?"
  Then the tool result is an error result that names the failed secondary request and the status code 400
  And the query ends with a result message of subtype success
```

```gherkin
Scenario Outline: C001-TS-0688 — A secondary request that fails by <failure> is a network_failure
  Given the page server serves "http://docs.example.test/faq.txt" as text/plain with "The answer is 42."
  And the mock server answers the secondary request with <answer>
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "What is the answer?"
  Then the tool result is an error result of kind network_failure (ERR-TOOL-020) whose text starts with "<text>"
  And the tool result is not of kind http_status

  Examples:
    | failure            | answer                                                                          | text                                                  |
    | HTTP 400           | status 400 and an invalid_request_error                                         | The secondary request for the page failed (HTTP 400): |
    | HTTP 500           | status 500 on every attempt                                                     | The secondary request for the page failed (HTTP 500): |
    | a reset connection | a connection reset before any response header, on every attempt                 | The secondary request for the page failed:            |
```
The kind of a secondary-request failure is `network_failure` in every case, ratified as built
(Q-ratifycode-01; C001-IF-012 §10); `http_status` is reserved for the page request (TS-0632).

### C001-REQ-0618 — Refuse content that is not text
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the content retrieved for a WebFetch call has a media type, compared without its parameters and without regard to letter case, other than `text/*`, `application/json`, `application/xml`, `application/xhtml+xml` or a type with the structured-syntax suffix `+json` or `+xml`, or has no `Content-Type` header and is not valid UTF-8 or contains a NUL byte, THEN THE WebFetch tool SHALL return an error result that names the media type, or states that none was given.
- **Rationale:** RC-18 (the tool returns an answer about page text); binary forms such as PDF and images are outside C001-US-0601. Structured-syntax suffixes (RFC 6839) mark JSON and XML text, for example `application/ld+json` and `application/atom+xml`. Content without a `Content-Type` that passes the test goes on as plain text (C001-REQ-0606); the NUL-byte test mirrors the Read tool's binary test (C001-REQ-0411). Kind `unsupported_media_type` (ERR-TOOL-022). Media types and the test for content without a `Content-Type`: Q-webmedia-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12). The `charset` parameter, which this test ignores, selects the decoding of accepted content (C001-REQ-0632, C001-REQ-0633; Q-webfetchcharset-01, Q-webfetchcharset-02).
- **Open items:** RC-18 does not state Claude Code's handling of non-text media types; the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0618.1

#### C001-AC-0618.1 — Content that is not text, or has no Content-Type and fails the text test, is refused with its media type or the statement that none was given
```gherkin
Scenario Outline: C001-TS-0635 — Refuse non-text media types
  Given the page server serves "http://docs.example.test/file" with the media type "<type>"
  When the model calls WebFetch with url "http://docs.example.test/file" and prompt "Summarise"
  Then the tool result is an error result of kind unsupported_media_type (ERR-TOOL-022) that names the media type "<type>"
  And the mock server records no secondary request

  Examples:
    | type                       |
    | application/pdf            |
    | image/png                  |
    | application/octet-stream   |
    | application/zip            |
```

```gherkin
Scenario Outline: C001-TS-0636 — Accept text media types
  Given the page server serves "http://docs.example.test/file" with the media type "<type>" and the body "payload-1"
  When the model calls WebFetch with url "http://docs.example.test/file" and prompt "Summarise"
  Then the secondary request recorded by the mock server contains "payload-1"

  Examples:
    | type                              |
    | text/plain                        |
    | text/csv                          |
    | application/json                  |
    | application/json; charset=utf-8   |
    | application/xml                   |
    | application/xhtml+xml             |
    | TEXT/HTML; Charset=UTF-8          |
    | text/plain; charset=windows-1252  |
    | text/html; charset=Shift_JIS      |
    | application/json; charset=ISO-8859-1 |
    | text/plain; charset=x-unknown-label |
```
The media-type test ignores the `charset` parameter. "payload-1" is ASCII, so it decodes to the
same text in every declared charset and under the UTF-8 default for an unknown label; decoding
itself is C001-REQ-0632 and C001-REQ-0633 (TS-0677 to TS-0681).

```gherkin
Scenario Outline: C001-TS-0659 — Accept structured-syntax suffix type <type>
  Given the page server serves "http://docs.example.test/file" with the media type "<type>" and the body "payload-2"
  When the model calls WebFetch with url "http://docs.example.test/file" and prompt "Summarise"
  Then the secondary request recorded by the mock server contains "payload-2"

  Examples:
    | type                        |
    | application/ld+json         |
    | application/atom+xml        |
    | application/vnd.api+JSON    |
```

```gherkin
Scenario Outline: C001-TS-0660 — Content without a Content-Type header whose body is <body>
  Given the page server serves "http://docs.example.test/raw" with no Content-Type header and <body>
  When the model calls WebFetch with url "http://docs.example.test/raw" and prompt "Summarise"
  Then <outcome>

  Examples:
    | body                                        | outcome                                                                                                   |
    | the valid UTF-8 text "plain body ü"          | the secondary request recorded by the mock server contains "plain body ü"                                 |
    | the bytes 0x41 0xC3 0x28 (invalid UTF-8)     | the tool result is an error result of kind unsupported_media_type that states no media type was given      |
    | the text "abc" followed by a NUL byte        | the tool result is an error result of kind unsupported_media_type that states no media type was given      |
```

```gherkin
@oracle
Scenario: C001-TS-0637 — Compare the handling of non-text media types with Claude Code
  Given the page server serves one URL as application/pdf and one as image/png
  When the runtime and Claude Code 2.1.332 each fetch both URLs with the prompt "Summarise"
  Then the parity notes record both results for each media type
```

### C001-REQ-0635 — Refuse a page body with a content coding
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the response to a page request, not already refused for its HTTP status (C001-REQ-0617) or its `Content-Type` header (C001-REQ-0618), has a `Content-Encoding` header whose value, compared without regard to letter case and surrounding white space, is non-empty and other than `identity`, THEN THE WebFetch tool SHALL return an error result of kind `unsupported_media_type` that names the content coding, without sending the secondary request.
- **Rationale:** C001-IF-012 §10, "Content coding" (critic CR-30): page requests send no `Accept-Encoding` header (C001-ADR-009), and WebFetch decodes no content coding. A server that still applies one sends bytes that are not the page text, so they are refused instead of being decoded as text. This keeps the body cap of C001-REQ-0630 on the bytes received, with no decompression step that could expand a small body past the cap. The coding is checked after the HTTP status and the media type and before the `Content-Length` (C001-IF-012 §10), so a response refused for both its media type and its content coding gets the media-type error of C001-REQ-0618: ratified as built (Q-ratifycode-01, 10-spec questions-log Round 18; critic CR-42). Kind `unsupported_media_type` (ERR-TOOL-022), as for C001-REQ-0618. Stated here so that P-01 sees at the G2 re-approval the rule that the interface introduced.
- **Parity:** C001-IF-012 §10 records that the reference accepts and decodes gzip, deflate and brotli; the WebFetch tool refuses a coded body. Accepting content codings with a cap on the decoded bytes is additive in a later release (constitution Principle 6).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0635.1

#### C001-AC-0635.1 — A response with a Content-Encoding other than identity is refused as unsupported_media_type naming the coding, before its body is read and without a secondary request; page requests send no Accept-Encoding
```gherkin
Scenario Outline: C001-TS-0684 — A page body with the Content-Encoding "<coding>" is refused
  Given the page server answers "http://docs.example.test/packed" with status 200, the media type "text/html", the header "Content-Encoding: <coding>" and a body of 2 048 bytes, and holds that body back until the client closes the connection
  When the model calls WebFetch with url "http://docs.example.test/packed" and prompt "Summarise"
  Then the tool result is an error result of kind unsupported_media_type (ERR-TOOL-022) with the text "Content coding <named> is not supported."
  And the result is returned while the page server still holds the body back
  And the mock server records no secondary request

  Examples:
    | coding        | named   |
    | gzip          | gzip    |
    | br            | br      |
    | deflate       | deflate |
    | GZIP          | GZIP    |
    | gzip, br      | gzip, br |
```
The value is compared without regard to letter case and surrounding white space; the error names
the coding as the server sent it (errors.md ERR-TOOL-022). A coded body could expand past the body
cap once decompressed; refusing it keeps the cap on the bytes received (C001-REQ-0630).

```gherkin
Scenario: C001-TS-0687 — A response refused for both its media type and its content coding gets the media-type text
  Given the page server answers "http://docs.example.test/logo" with status 200, the media type "image/png", the header "Content-Encoding: gzip" and a body of 2 048 bytes, and holds that body back until the client closes the connection
  When the model calls WebFetch with url "http://docs.example.test/logo" and prompt "Describe"
  Then the tool result is an error result of kind unsupported_media_type (ERR-TOOL-022) with the text "Content type image/png is not supported."
  And the tool result does not contain "Content coding"
  And the mock server records no secondary request
```
The media type is checked before the content coding, so it decides the text (C001-IF-012 §10,
order of the checks; Q-ratifycode-01, settles critic CR-42).

```gherkin
Scenario Outline: C001-TS-0685 — A Content-Encoding header <value> is not a content coding
  Given the page server serves "http://docs.example.test/plain" with the media type "text/plain", <header> and the body "payload-3"
  When the model calls WebFetch with url "http://docs.example.test/plain" and prompt "Summarise"
  Then the tool result is not an error result
  And the secondary request recorded by the mock server contains "payload-3"

  Examples:
    | value                      | header                                   |
    | "identity"                 | the header "Content-Encoding: identity"  |
    | " Identity " with spaces   | the header "Content-Encoding:  Identity " |
    | that is empty              | the header "Content-Encoding:" with an empty value |
    | that is absent             | no Content-Encoding header               |
```

```gherkin
Scenario Outline: C001-TS-0686 — A page request sends no Accept-Encoding header: <path>
  Given <setup>
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "Summarise"
  Then the request for "/faq.txt" that <recorder> records holds no "Accept-Encoding" header

  Examples:
    | path                        | setup                                                                                     | recorder                         |
    | a direct connection         | the WebFetch proxy opt-in is not given                                                    | the page server                  |
    | through the proxy           | the application gives the WebFetch proxy opt-in and HTTP_PROXY names a forwarding test proxy | the forwarding test proxy        |
```
WebFetch decodes no content coding, so it asks for none (C001-ADR-009 point 3; C001-IF-012 §10
"Content coding").

### C001-REQ-0632 — Decode text content by byte-order mark, declared charset or UTF-8
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the WebFetch tool accepts retrieved content as text under C001-REQ-0618, THE WebFetch tool SHALL decode the body with the encoding of its UTF-8, UTF-16LE or UTF-16BE byte-order mark when the body starts with one, otherwise with the encoding that the `charset` parameter of the `Content-Type` header names in the WHATWG Encoding Standard, a label that the standard maps to its `replacement` encoding counting as naming no encoding, and otherwise as UTF-8, without reading an HTML `<meta charset>` declaration.
- **Rationale:** Q-webfetchcharset-01 (20-plan questions-log Round 4, "Decode with encoding_rs"): pages that declare a legacy charset such as `windows-1252` or `Shift_JIS` would otherwise show replacement characters. Open sub-case O-2 of `20-plan/10-strategy.md` §4.2, decided by P-01 in Q-webfetchcharset-02 (10-spec questions-log Round 11, "UTF-8, BOM wins, no meta"): no `charset` parameter, or a label that the WHATWG Encoding Standard does not define, gives UTF-8; a byte-order mark wins over the label; `<meta charset>` is not read. A label that the standard maps to its `replacement` encoding (for example `iso-2022-kr` or `hz-gb-2312`) also gives UTF-8, as in step 2 of the character-encoding procedure of C001-IF-012 §10: the replacement encoding decodes a non-empty body to a single U+FFFD, which leaves nothing to answer from. This refines Q-webfetchcharset-02, whose label lookup now runs without the replacement encoding, and is presented to P-01 at the G2 re-approval (critic CR-24). This is the WHATWG decode order that the C001-T-003 check found in `encoding_rs` (`docs/dependencies.md`, C001-ADR-009 section). Labels follow the standard's label table, so `iso-8859-1` decodes as `windows-1252`. Decoding happens after the size cap (C001-REQ-0630) and before the HTML conversion (C001-REQ-0608); C001-IF-012 §10 gives the procedure.
- **Parity:** Browsers also read an HTML `<meta charset>` declaration; the WebFetch tool does not (Q-webfetchcharset-02). RC-18 does not state Claude Code's decoding; the parity notes record any difference the opt-in differential oracle (C001-DEC-003) finds.
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0632.1

#### C001-AC-0632.1 — Accepted text is decoded by its byte-order mark, else by the header's charset label, a label of the replacement encoding counting as none, else as UTF-8, and an HTML meta declaration is not read
```gherkin
Scenario Outline: C001-TS-0677 — A body declared as <label> is decoded with that charset
  Given the page server serves "http://docs.example.test/enc" with the media type "<type>" and the body bytes <bytes>
  When the model calls WebFetch with url "http://docs.example.test/enc" and prompt "Summarise"
  Then the tool result is not an error result
  And the secondary request recorded by the mock server contains "<text>"

  Examples:
    | label        | type                              | bytes                             | text    |
    | windows-1252 | text/plain; charset=windows-1252  | 63 61 66 E9 20 80                 | café €  |
    | ISO-8859-1   | text/plain; charset=ISO-8859-1    | 63 61 66 E9 20 80                 | café €  |
    | Latin1       | text/plain; charset=Latin1        | 63 61 66 E9                       | café    |
    | Shift_JIS    | text/plain; charset=Shift_JIS     | 93 FA 96 7B                       | 日本    |
    | EUC-KR       | text/plain; charset=EUC-KR        | C7 D1 B1 B9                       | 한국    |
    | utf-8        | text/plain; charset=utf-8         | 63 61 66 C3 A9                    | café    |
    | windows-1252 | text/html; charset=windows-1252   | 3C 70 3E 63 61 66 E9 3C 2F 70 3E  | café    |
```
Labels follow the WHATWG Encoding Standard: `ISO-8859-1` and `Latin1` decode as `windows-1252`,
so byte `80` becomes "€" (C001-IF-012 §10 "Character encoding" step 1). The last row is the HTML
page `<p>café</p>` in `windows-1252`, decoded before the conversion of C001-REQ-0608.

```gherkin
Scenario Outline: C001-TS-0678 — A body with <case> is decoded as UTF-8
  Given the page server serves "http://docs.example.test/enc" with the media type "<type>" and the body bytes <bytes>
  When the model calls WebFetch with url "http://docs.example.test/enc" and prompt "Summarise"
  Then the tool result is not an error result
  And the secondary request recorded by the mock server contains <text>

  Examples:
    | case                                         | type                              | bytes           | text                                   |
    | no charset label                             | text/plain                        | 63 61 66 C3 A9  | "café"                                 |
    | no charset label and a windows-1252 byte     | text/plain                        | 63 61 66 E9     | "caf" followed by U+FFFD, and not "café" |
    | an unknown label                             | text/plain; charset=x-klingon     | 63 61 66 C3 A9  | "café"                                 |
    | a label that maps to the replacement encoding | text/plain; charset=iso-2022-kr  | 63 61 66 C3 A9  | "café"                                 |
    | another label of the replacement encoding    | text/plain; charset=hz-gb-2312   | 63 61 66 C3 A9  | "café", and not a lone U+FFFD          |
```
Open sub-case O-2, decided by P-01 in Q-webfetchcharset-02 (questions-log Round 11, "UTF-8, BOM
wins, no meta"): no label or an unknown label gives UTF-8. A label that the standard maps to its
`replacement` encoding counts as naming no encoding and also gives UTF-8 (C001-REQ-0632, critic
CR-24); decoded with the replacement encoding, the body would become a single U+FFFD.

```gherkin
Scenario Outline: C001-TS-0679 — A <bom> byte-order mark wins over the label <label>
  Given the page server serves "http://docs.example.test/enc" with the media type "text/plain<label>" and the body bytes <bytes>
  When the model calls WebFetch with url "http://docs.example.test/enc" and prompt "Summarise"
  Then the secondary request recorded by the mock server contains "<text>"
  And it contains no U+FEFF and <not>

  Examples:
    | bom      | label                   | bytes                     | text | not                         |
    | UTF-8    | ; charset=windows-1252  | EF BB BF 63 61 66 C3 A9   | café | not the text "ï»¿" or "Ã©"  |
    | UTF-16LE | ; charset=utf-8         | FF FE 68 00 69 00         | hi   | no U+FFFD                   |
    | UTF-16BE | ; charset=Shift_JIS     | FE FF 00 68 00 69         | hi   | no U+FFFD                   |
    | UTF-8    | (none)                  | EF BB BF 68 69            | hi   | no U+FFFD                   |
```
In the label column, "(none)" means that the media type is `text/plain` without parameters. The
mark is removed after it has chosen the encoding (C001-IF-012 §10 "Character encoding" step 3).

```gherkin
Scenario Outline: C001-TS-0680 — An HTML <declaration> declaration is not read
  Given the page server serves "http://docs.example.test/page" with the media type "<type>" and the body <body>
  When the model calls WebFetch with url "http://docs.example.test/page" and prompt "Summarise"
  Then the secondary request recorded by the mock server contains <text>

  Examples:
    | declaration         | type                             | body                                                                                                 | text                                         |
    | meta charset        | text/html                        | the ASCII text <meta charset="windows-1252"><p>caf, the byte E9, then </p>                           | "caf" followed by U+FFFD, and not "café"     |
    | meta http-equiv     | text/html                        | the ASCII text <meta http-equiv="Content-Type" content="text/html; charset=Shift_JIS"><p>, the bytes 93 FA, then </p> | two U+FFFD, and not "日"                     |
    | meta charset        | text/html; charset=windows-1252  | the ASCII text <meta charset="utf-8"><p>caf, the byte E9, then </p>                                  | "café"                                       |
```
Without a header label the body decodes as UTF-8 whatever the page declares; with a header label
the label decides (Q-webfetchcharset-02).

### C001-REQ-0633 — Decode invalid byte sequences as U+FFFD
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the body of content decoded under C001-REQ-0632 holds a byte sequence that is not valid in the encoding chosen there, THEN THE WebFetch tool SHALL put the replacement character U+FFFD in place of that sequence in the decoded text.
- **Rationale:** Q-webfetchcharset-01 (invalid sequences become U+FFFD; C001-T-100 Targets). A page with a few broken bytes stays readable instead of failing the call; the WHATWG decode algorithm replaces malformed sequences the same way (`docs/dependencies.md`, C001-ADR-009 section).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0633.1

#### C001-AC-0633.1 — Each byte sequence that is invalid in the chosen encoding becomes U+FFFD, and the call does not fail
```gherkin
Scenario Outline: C001-TS-0681 — The invalid bytes <bytes> under <type> become U+FFFD
  Given the page server serves "http://docs.example.test/enc" with the media type "<type>" and the body bytes <bytes>
  When the model calls WebFetch with url "http://docs.example.test/enc" and prompt "Summarise"
  Then the tool result is not an error result
  And the secondary request recorded by the mock server contains <text>

  Examples:
    | type                           | bytes        | text                                         |
    | text/plain; charset=utf-8      | 61 FF FE 62  | "a" followed by U+FFFD, U+FFFD and "b"       |
    | text/plain; charset=utf-8      | 61 C3 28     | "a" followed by U+FFFD and "("               |
    | text/plain                     | 61 E2 82     | "a" followed by exactly one U+FFFD at the end |
    | text/plain; charset=Shift_JIS  | 61 93        | "a" followed by exactly one U+FFFD at the end |
```
Row 3 is a truncated three-byte sequence and row 4 a lone Shift_JIS lead byte at the end of the
body: each counts as one invalid sequence. Content without a `Content-Type` header is accepted
only as valid UTF-8 and is not decoded (TS-0660).

### C001-REQ-0619 — Reuse a page fetched in the last 15 minutes
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE an allowed WebFetch call names a URL that the runtime process retrieved less than 15 minutes earlier, THE WebFetch tool SHALL reuse the retrieved content without a new page request.
- **Rationale:** RC-18 (15-minute cache). The call still passes the permission engine (C001-REQ-0602).
- **Stories:** C001-US-0601
- **Priority:** Could
- **Acceptance:** C001-AC-0619.1

#### C001-AC-0619.1 — A page retrieved less than 15 minutes earlier is reused without a new request
```gherkin
@test-clock
Scenario: C001-TS-0638 — Reuse a page fetched 1 minute earlier
  Given an allowed WebFetch call retrieved "http://docs.example.test/faq.txt" and the clock then advanced by 1 minute
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "Again?"
  Then the page server has recorded exactly one request for that URL
  And the mock server records a secondary request for the second call that contains the page text
```

```gherkin
@test-clock
Scenario: C001-TS-0639 — A page fetched 15 minutes earlier is retrieved again
  Given an allowed WebFetch call retrieved "http://docs.example.test/faq.txt" and the clock then advanced by 15 minutes
  When the model calls WebFetch with url "http://docs.example.test/faq.txt" and prompt "Again?"
  Then the page server has recorded two requests for that URL
```

```gherkin
Scenario: C001-TS-0640 — A cached page still needs approval
  Given the query options hold no WebFetch rule and a permission callback that allows the first call and denies the second
  And the first WebFetch call retrieved "http://docs.example.test/faq.txt" with "The answer is 42."
  When the model calls WebFetch for "http://docs.example.test/faq.txt" a second time, within 1 minute
  Then the second tool result is an error result that reports the denial
  And the second tool result does not contain "42"
```

### C001-REQ-0628 — Connect page requests directly by default
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the application has not given the WebFetch proxy opt-in, THE WebFetch tool SHALL send each page request over a direct connection to an address checked per C001-REQ-0612, without using a proxy that `HTTPS_PROXY` or `HTTP_PROXY` names.
- **Rationale:** Q-proxy-01 (questions-log Round 8, "Proxy only by opt-in"; critic CR-5). A proxy resolves the host name itself, so the resolved-address check and address pinning of C001-REQ-0612 hold only on a direct connection. The model layer still honours the proxy variables for Messages API requests, secondary requests included (C001-IF-014 §2). Where only a proxy reaches the internet, WebFetch needs the opt-in (C001-REQ-0629).
- **Parity:** Proxy use of Claude Code's WebFetch is not stated in RC-18; CHG-001 connects directly unless the application opts in. Not checked against the oracle in CHG-001.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0628.1

#### C001-AC-0628.1 — Without the WebFetch proxy opt-in, page requests connect directly to a checked address and never through a proxy
```gherkin
Scenario Outline: C001-TS-0661 — Direct connection although the proxy variables are set, for <scheme>
  Given the name-resolution override resolves "docs.example.test" to 192.0.2.10
  And the page server serves "<scheme>://docs.example.test/page" as text/plain with "direct ok", over TLS with a certificate the test trusts for the https row
  And HTTP_PROXY and HTTPS_PROXY name the recording proxy by its "http://127.0.0.1:<port>" URL and NO_PROXY does not list "docs.example.test"
  When the model calls WebFetch with url "<scheme>://docs.example.test/page" and prompt "Summarise"
  Then the test connector records exactly one connection attempt for the call, to 192.0.2.10 with the host name "docs.example.test"
  And the page server records the request
  And the recording proxy records 0 requests
  And the secondary request recorded by the mock server contains "direct ok"
  And no item of the query stream and no tool result carries the proxy-value configuration error (ERR-CFG-021)

  Examples:
    | scheme |
    | http   |
    | https  |
```
Without the opt-in, page requests ignore the proxy variables, but the proxy value check still runs
on them at session start, whether or not the opt-in is given: an unsupported value fails the start
of the query (C001-REQ-0239, C001-TS-02085), not a WebFetch call (C001-IF-014 §2, Q-proxyscheme-02).

```gherkin
Scenario: C001-TS-0662 — A configured proxy does not switch off the resolved-address check
  Given HTTP_PROXY names a forwarding test proxy
  And the name-resolution override resolves "loop.example.test" to 127.0.0.1
  When the model calls WebFetch with url "http://loop.example.test:8080/" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the forwarding test proxy records 0 requests and the test connector records 0 connection attempts for the call
```

```gherkin
Scenario: C001-TS-0663 — The secondary request still uses the model layer's proxy
  Given HTTPS_PROXY names a forwarding test proxy and the base URL is "https://api.example.test", which NO_PROXY does not list
  And the forwarding test proxy forwards requests for "api.example.test" to the mock server and the page server serves "http://docs.example.test/page" as text/plain with "ok"
  When the model calls WebFetch with url "http://docs.example.test/page" and prompt "Summarise"
  Then the forwarding test proxy records the secondary Messages API request for "api.example.test"
  And it records no request for "docs.example.test", which the page server receives over a direct connection
```

### C001-REQ-0629 — Use the proxy variables for page requests by opt-in
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the application gives the WebFetch proxy opt-in, THE WebFetch tool SHALL send each page request through the proxy that `HTTPS_PROXY` names for an `https` URL or `HTTP_PROXY` names for an `http` URL, except for a host that `NO_PROXY` lists.
- **Rationale:** Q-proxy-01 (questions-log Round 8, "Proxy only by opt-in": direct by default; an explicit option enables the proxy, with the weaker check documented). Through a proxy, C001-REQ-0612 checks the literal host only, because the proxy resolves the name; a host name that resolves to a loopback, unspecified or link-local address or to one of the two cloud metadata addresses is then not refused. C001-IF-001 documents this with the option and C001-IF-012 §10 gives the check order. A host that `NO_PROXY` lists, or a URL scheme whose variable is unset or empty, gets the direct connection of C001-REQ-0628 with the full check. The variables are read like the model layer's (C001-IF-014 §2). The CLI app gives the opt-in when the environment variable `OXIGENT_WEBFETCH_PROXY` is non-empty (C001-REQ-1247; Q-proxycli-01, questions-log Round 9). No page request goes through a proxy whose value is not an `http` or `https` URL (C001-REQ-0634); on the WebFetch path such a value gives the proxy-value configuration error of C001-IF-014 §2, not `network_failure` (Q-proxyscheme-02, 20-plan questions-log Round 6; C001-IF-012 §10).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0629.1

#### C001-AC-0629.1 — With the WebFetch proxy opt-in, page requests go through the proxy of their scheme, except for NO_PROXY hosts, with the literal-host check only
```gherkin
Scenario Outline: C001-TS-0664 — The proxy of the URL's scheme carries the page request: <scheme>, <form>
  Given the application gives the WebFetch proxy opt-in
  And HTTPS_PROXY names the forwarding test proxy P1 and HTTP_PROXY names the forwarding test proxy P2, each by <form>
  And the page server serves "<scheme>://docs.example.test/page" as text/plain with "proxied ok"
  When the model calls WebFetch with url "<scheme>://docs.example.test/page" and prompt "Summarise"
  Then <proxy> records <record>
  And <other> records 0 requests
  And the test connector records no connection attempt to an address of "docs.example.test"
  And the secondary request recorded by the mock server contains "proxied ok"
  And the tool result carries neither the proxy-value configuration error (ERR-CFG-021) nor the kind network_failure (ERR-TOOL-020)

  Examples:
    | scheme | form                                                         | proxy | record                                          | other |
    | http   | its "http://127.0.0.1:<port>" URL                            | P2    | one request for "http://docs.example.test/page" | P1    |
    | https  | its "http://127.0.0.1:<port>" URL                            | P1    | one CONNECT to "docs.example.test:443"          | P2    |
    | http   | an upper-case "HTTP" scheme, user information and the path "/" | P2  | one request for "http://docs.example.test/page" | P1    |
```
Each form passes the proxy value check of C001-IF-014 §2 ("Accepted"), so the opt-in path selects
the proxy; a value that fails the check is C001-REQ-0634 (TS-0682, TS-0683).

```gherkin
Scenario Outline: C001-TS-0665 — Direct connection with the full check when <case>
  Given the application gives the WebFetch proxy opt-in
  And <proxy setup>
  And the name-resolution override resolves "docs.example.test" to 192.0.2.10 and "loop.example.test" to 127.0.0.1
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the forwarding test proxy records 0 requests
  And <outcome>
  And no item of the query stream and no tool result carries the proxy-value configuration error (ERR-CFG-021) or the kind network_failure (ERR-TOOL-020)

  Examples:
    | case                                     | proxy setup                                                               | url                                 | outcome                                                                                       |
    | NO_PROXY lists the host                  | HTTP_PROXY names a forwarding test proxy and NO_PROXY is "docs.example.test" | http://docs.example.test/page      | the test connector records one connection attempt, to 192.0.2.10, and the page server records the request |
    | NO_PROXY lists a host resolving to loopback | HTTP_PROXY names a forwarding test proxy and NO_PROXY is "loop.example.test" | http://loop.example.test:8080/     | the tool result is an error result of kind url_rejected (ERR-TOOL-023)                        |
    | the scheme's variable is unset           | HTTPS_PROXY names a forwarding test proxy and HTTP_PROXY is unset          | http://docs.example.test/page       | the test connector records one connection attempt, to 192.0.2.10, and the page server records the request |
    | the scheme's variable is empty           | HTTPS_PROXY names a forwarding test proxy and HTTP_PROXY is ""             | http://docs.example.test/page       | the test connector records one connection attempt, to 192.0.2.10, and the page server records the request |
```
An empty value counts as not set and is not checked (C001-IF-014 §2 "Checked values"), so the
last row connects directly instead of failing with ERR-CFG-021.

```gherkin
Scenario Outline: C001-TS-0666 — Literal hosts are still refused through the proxy: <url>
  Given the application gives the WebFetch proxy opt-in
  And HTTP_PROXY names a forwarding test proxy
  When the model calls WebFetch with url "<url>" and prompt "Summarise"
  Then the tool result is an error result of kind url_rejected (ERR-TOOL-023)
  And the forwarding test proxy records 0 requests

  Examples:
    | url                                        |
    | http://localhost:8080/                     |
    | http://127.0.0.1:8080/                     |
    | http://2130706433:8080/                    |
    | http://[::1]:8080/                         |
    | http://intranet:8080/                      |
    | http://0.0.0.0:8080/                       |
    | http://169.254.169.254/latest/meta-data/   |
    | http://[fd00:ec2::254]/latest/meta-data/   |
    | http://100.100.100.200/latest/meta-data/   |
```

```gherkin
Scenario: C001-TS-0667 — Through the proxy a host name is not resolved by the runtime (documented weaker check)
  Given the application gives the WebFetch proxy opt-in
  And HTTP_PROXY names a forwarding test proxy that forwards every request to the page server
  And the name-resolution override would resolve "loop.example.test" to 127.0.0.1 and records each lookup
  When the model calls WebFetch with url "http://loop.example.test/page" and prompt "Summarise"
  Then the forwarding test proxy records one request for "http://loop.example.test/page"
  And the name-resolution override records no lookup of "loop.example.test" and the test connector records no connection attempt to 127.0.0.1
```
The weaker check of TS-0667 is the documented consequence of the opt-in (C001-REQ-0629 rationale,
C001-IF-001); the resolved-address check holds only on a direct connection (TS-0662, TS-0665).

```gherkin
Scenario Outline: C001-TS-0693 — A proxy that <failure> gives the proxy failure text without its credentials
  Given the application gives the WebFetch proxy opt-in
  And <variable> holds an "http" URL with the user name "u-canary", the password "s3cret", the host 127.0.0.1 and the port of <proxy>
  And the mock server ends the turn with a text reply after the tool result
  When the model calls WebFetch with url "<scheme>://docs.example.test/page" and prompt "Summarise"
  Then the tool result is an error result of kind network_failure (ERR-TOOL-020) whose text starts with "Fetch failed: proxy 127.0.0.1: "
  And neither the tool result, nor any item of the query stream, nor any request recorded by the mock server contains "s3cret" or "u-canary"
  And the page server records no request and the mock server records no secondary request

  Examples:
    | failure                         | variable    | proxy                                                      | scheme |
    | refuses the connection          | HTTP_PROXY  | a closed port where nothing listens                        | http   |
    | answers CONNECT with status 407 | HTTPS_PROXY | a test proxy that answers every CONNECT with status 407    | https  |
```
Each URL passes the proxy value check of C001-IF-014 §2, so the failure is the proxy's, not
ERR-CFG-021. `<cause>` is free text; the scenario checks the ratified prefix of ERR-TOOL-020
(`<host>` without port or user information; Q-ratifycode-01) and that the proxy credentials reach
neither the model nor the application (C001-NFR-003; critic CR-50).

### C001-REQ-0634 — Send no page request through a proxy whose value is not an http or https URL
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the application gives the WebFetch proxy opt-in, THE WebFetch tool SHALL NOT send a page request to, or open a connection to, a proxy that a proxy variable of C001-IF-014 §2 names with a non-empty value that is not an absolute URL with the scheme `http` or `https`, a value without a scheme included.
- **Rationale:** Q-proxyscheme-02 (20-plan questions-log Round 6, "Same config error everywhere"): one check in the proxy rule function that WebFetch shares with the model layer (C001-ADR-001, amendment of 2026-11-29), so one input has one outcome. That check fails the start (C001-REQ-0239) or the turn (C001-REQ-0240) before any WebFetch call of it runs, so no run reaches the WebFetch path with such a value. The requirement therefore states the guarantee that a run can observe: no page request and no connection reach such a proxy (critic CR-29). The outcome on the WebFetch path itself, the configuration error ERR-CFG-021 and never `network_failure`, is fixed in C001-IF-012 §10 and C001-IF-014 §2 and checked below the system boundary. C001-ADR-009 point 4 gave `network_failure` naming the proxy for this case; it is superseded on this point (architect follow-up of C001-T-100). A value without a scheme is treated the same (O-3, Q-proxyscheme-03, 10-spec questions-log Round 11). The value is never shown, because it can carry credentials (C001-NFR-003).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0634.1

#### C001-AC-0634.1 — With the WebFetch proxy opt-in, no page request and no connection reaches a proxy whose variable holds a value that is not an http or https URL
```gherkin
Scenario: C001-TS-0683 — With the proxy opt-in, an unsupported value fails the query before any WebFetch call
  Given the application gives the WebFetch proxy opt-in and HTTPS_PROXY is the canary proxy URL
  And the mock server would request a WebFetch call for "https://docs.example.test/page" in its first response
  When the application starts the query
  Then the first item of the query stream is the typed configuration error (code ERR-CFG-021) naming "HTTPS_PROXY"
  And the mock server records no request, the test connector records no connection attempt and the page server records no request
  And no tool result of kind network_failure (ERR-TOOL-020) appears and no message contains "s3cret"
```
TS-0683 verifies C001-REQ-0634 at the system boundary: the proxy value check fails the start
(C001-REQ-0239), so no page request and no connection reach the proxy. A value that a turn-start
reload introduces fails that turn the same way (C001-REQ-0240, TS-02090).

```gherkin
@unit
Scenario Outline: C001-TS-0682 — The WebFetch proxy path refuses <variable> holding <value>
  Given the recording connector of C001-IF-012 §10 is installed
  And a merged environment in which <variable> is <value> and no other proxy variable is set
  When the WebFetch page-request path selects the proxy for a page request to "<scheme>://docs.example.test/page" with the proxy opt-in, through the proxy rule function of C001-IF-014 §2
  Then it returns the configuration error ERR-CFG-021 with the message "<variable>: the value is not an http or https URL"
  And neither its Display text nor its Debug output contains <hidden>
  And the recording connector records no name lookup and no connection attempt, and no error result of kind network_failure (ERR-TOOL-020) is produced

  Examples:
    | scheme | variable    | value                  | hidden                       |
    | https  | HTTPS_PROXY | the canary proxy URL   | "s3cret" or "127.0.0.1:1080" |
    | http   | HTTP_PROXY  | "proxy.local:3128"     | "proxy.local"                |
    | https  | https_proxy | "ftp://proxy.local"    | "proxy.local"                |
```
Below the system boundary (critic CR-29): an end-to-end run cannot reach this path, because the
same check runs on the same merged values at session start (C001-REQ-0239) and at the first
request of a turn after a reload (C001-REQ-0240), so the query or the turn fails before any
WebFetch call meets the value (C001-IF-014 §2 "Where it runs", case 3). TS-0682 is the unit test of
that case 3, the shared-function rule of Q-proxyscheme-02; it backs C001-REQ-0634 but does not
verify it at the boundary, which TS-0683 does. A refactoring that keeps the outcome may rename the
function TS-0682 names. The second row is the O-3 case (Q-proxyscheme-03); C001-ADR-009 point 4,
which gave `network_failure` here, is superseded on this point (Q-proxyscheme-02).

### C001-REQ-0620 — Return result titles and URLs for a query
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a WebSearch call, THE WebSearch tool SHALL return the title and URL of each result of a secondary Messages API request that carries the call's `query` and the server-side web search tool, ignoring every web search error of that request's response when the response holds at least one search result.
- **Rationale:** RC-19 (Anthropic's web search backend through the Messages API; titles and URLs only); C001-AS-04; design note at the top of this file. Results and web search errors in one response: Q-websearcherr-01 (10-spec questions-log Round 22, critic CR-43), so a model that tries a ninth search after the limit of C001-REQ-0621 keeps the results of the first eight; a web search error without any search result is C001-REQ-0625.
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0620.1

#### C001-AC-0620.1 — WebSearch returns the title and URL of each result of its secondary request
```gherkin
Scenario: C001-TS-0641 — Search with two results
  Given the mock server answers the secondary search request with two web search results: "Tokio" at "https://tokio.rs/" and "async-std" at "https://async.rs/", each with encrypted content
  When the model calls WebSearch with query "rust async runtime"
  Then the mock server records one secondary request that contains "rust async runtime" and declares the server-side web search tool
  And the tool result lists "Tokio" with "https://tokio.rs/" and "async-std" with "https://async.rs/"
  And the tool result contains none of the encrypted content
```

```gherkin
Scenario: C001-TS-0642 — Search with no results
  Given the mock server answers the secondary search request with a web search result block that holds no result
  When the model calls WebSearch with query "zzqqxx-no-hit"
  Then the tool result lists no title and no URL
  And the tool result is not an error result
```

```gherkin
Scenario Outline: C001-TS-0689 — A search request that fails by <failure> is a network_failure
  Given the mock server answers the secondary search request with <answer>
  And the mock server ends the turn with a text reply after the tool result
  When the model calls WebSearch with query "rust async runtime"
  Then the tool result is an error result of kind network_failure (ERR-TOOL-020) whose text starts with "<text>"
  And the query ends with a result message of subtype success

  Examples:
    | failure            | answer                                                          | text                                    |
    | HTTP 500           | status 500 on every attempt                                     | The search request failed (HTTP 500):   |
    | HTTP 403           | status 403 and a permission_error                               | The search request failed (HTTP 403):   |
    | a reset connection | a connection reset before any response header, on every attempt | The search request failed:              |
```
Only an HTTP 400 answer is an API rejection of the tool (`server_tool_unavailable`, C001-REQ-0625,
TS-0690); every other failure of the search request is `network_failure`, ratified as built
(Q-ratifycode-01; C001-IF-012 §11), and so is a response whose error blocks come without any search
result (TS-0690; Q-websearcherr-01).

```gherkin
Scenario: C001-TS-0692 — The search request declares the pinned web search tool version
  When the model calls WebSearch with query "rust async runtime"
  Then the secondary request recorded by the mock server declares exactly one server-side tool
  And that tool's type is "web_search_20250305" and its name is "web_search"
```
The tool version is pinned (Q-ratifycode-01; C001-IF-014 §6, C001-IF-012 §11): a change of the
declared type fails TS-0692 (critic CR-50).

### C001-REQ-0621 — Limit backend searches per call
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE WebSearch tool SHALL limit the server-side web search tool of its request to at most 8 searches.
- **Rationale:** RC-19 (up to eight backend searches per call). One approved call covers the searches of its one request.
- **Stories:** C001-US-0602
- **Priority:** Should
- **Acceptance:** C001-AC-0621.1

#### C001-AC-0621.1 — The server-side search is limited to 8 searches per call
```gherkin
Scenario: C001-TS-0643 — Search limit in the secondary request
  When the model calls WebSearch with query "rust async runtime"
  Then the server-side web search tool declared in the secondary request carries a maximum of 8 uses
```

### C001-REQ-0622 — Pass the domain filter
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE a WebSearch call lists allowed domains or blocked domains, THE WebSearch tool SHALL pass that list to the server-side web search tool of its request.
- **Rationale:** RC-19 (`allowed_domains` or `blocked_domains`).
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0622.1

#### C001-AC-0622.1 — Allowed or blocked domains are passed to the server-side search
```gherkin
Scenario Outline: C001-TS-0644 — Domain filter in the secondary request
  When the model calls WebSearch with query "serde derive"<filter>
  Then the server-side web search tool declared in the secondary request carries <declared>

  Examples:
    | filter                                         | declared                                              |
    | , allowed_domains ["docs.rs", "crates.io"]     | the allowed domains "docs.rs" and "crates.io" only    |
    | , blocked_domains ["pinterest.com"]            | the blocked domain "pinterest.com" only               |
    |                                                | neither allowed nor blocked domains                   |
```

### C001-REQ-0623 — Refuse both domain lists together
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a WebSearch call lists both allowed domains and blocked domains, THEN THE WebSearch tool SHALL return an error result without sending a request.
- **Rationale:** RC-19 (allowed or blocked domains, not both).
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0623.1

#### C001-AC-0623.1 — Both domain lists together are refused without a request
```gherkin
Scenario: C001-TS-0645 — Allowed and blocked domains in one call
  When the model calls WebSearch with query "serde derive", allowed_domains ["docs.rs"] and blocked_domains ["pinterest.com"]
  Then the tool result is an error result
  And the mock server records no secondary request
```

### C001-REQ-0624 — Cap searches per turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF 200 WebSearch calls of the current turn have already sent a request, THEN THE WebSearch tool SHALL return an error result for each further WebSearch call of that turn without sending a request.
- **Rationale:** RC-19 (cap of 200 calls, applied per turn in `-p` and the SDK).
- **Parity:** Claude Code's interactive per-session cap with hourly refill (RC-19) is not reproduced; the SDK and the CLI app both apply the per-turn cap.
- **Stories:** C001-US-0602
- **Priority:** Should
- **Acceptance:** C001-AC-0624.1

#### C001-AC-0624.1 — After 200 searches in a turn, further WebSearch calls of the turn are refused
```gherkin
Scenario: C001-TS-0646 — 201 searches in one model response
  When one model response of a turn calls WebSearch 201 times with distinct queries
  Then the mock server records exactly 200 secondary search requests
  And exactly one of the 201 tool results is an error result, and it sent no request
```

```gherkin
Scenario: C001-TS-0647 — The cap starts again in the next turn
  Given the previous turn of the Client session sent 200 WebSearch requests
  When the model calls WebSearch with query "next turn" in the following turn
  Then the mock server records a secondary search request for "next turn"
  And the tool result is not an error result
```

### C001-REQ-0625 — Report a rejected or failed server-side search
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the Messages API rejects the server-side web search tool for the account or the model, or the response of the WebSearch tool's secondary request holds a web search error and no search result, THEN THE WebSearch tool SHALL return an error result that states the cause the API reported, which for a web search error is its `error_code`.
- **Rationale:** C001-AS-04 (server-side search may be unavailable to an account); RC-19 (not available on every provider and model). No client-side search provider is part of CHG-001. A web search error gives an error result only when no search result arrived (Q-websearcherr-01, 10-spec questions-log Round 22, critic CR-43; otherwise C001-REQ-0620). Error kinds and texts of the two causes: C001-IF-012 §11.
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0625.1

#### C001-AC-0625.1 — An API rejection of the server-side search, or a web search error without any search result, gives an error result with the stated cause
```gherkin
Scenario Outline: C001-TS-0648 — Server-side search unavailable
  Given the mock server answers the secondary search request with status 400 and the error message "<message>"
  And the mock server ends the turn with a text reply after the tool result
  When the model calls WebSearch with query "rust async runtime"
  Then the tool result is an error result that contains "<message>"
  And the query ends with a result message of subtype success

  Examples:
    | message                                              |
    | web search is not enabled for this organization      |
    | this model does not support the web search tool      |
```

```gherkin
Scenario Outline: C001-TS-0690 — A search answer with <case> gives <outcome kind>
  Given the mock server answers the secondary search request with <answer>
  When the model calls WebSearch with query "rust async runtime"
  Then the tool result <outcome>

  Examples:
    | case                                   | answer                                                                                                                                                                                                  | outcome kind      | outcome                                                                                                                                              |
    | HTTP 400                               | status 400 and the error message "web search is not enabled for this organization"                                                                                                                     | an API rejection  | is an error result of kind server_tool_unavailable (ERR-TOOL-025) with the text "Web search is unavailable: web search is not enabled for this organization" |
    | an error block only                    | status 200 and one web_search_tool_result block holding an error with the error_code "unavailable"                                                                                                     | a search failure  | is an error result of kind network_failure (ERR-TOOL-020) with the text "The search failed: unavailable" and is not of kind server_tool_unavailable |
    | an empty result block and two error blocks | status 200, a web_search_tool_result block holding no result, then a web_search_tool_result block holding an error with the error_code "too_many_requests", then one holding an error with the error_code "max_uses_exceeded" | a search failure  | is an error result of kind network_failure (ERR-TOOL-020) with the text "The search failed: too_many_requests" and is not of kind server_tool_unavailable |
    | results, then an error block           | status 200, a web_search_tool_result block holding "Tokio" at "https://tokio.rs/" and "async-std" at "https://async.rs/", then a web_search_tool_result block holding an error with the error_code "max_uses_exceeded" | the results       | is not an error result, lists "Tokio" with "https://tokio.rs/" and "async-std" with "https://async.rs/", and does not contain "max_uses_exceeded"     |
    | an error block, then results           | status 200, a web_search_tool_result block holding an error with the error_code "too_many_requests", then a web_search_tool_result block holding "Tokio" at "https://tokio.rs/"                       | the results       | is not an error result, lists "Tokio" with "https://tokio.rs/", and does not contain "too_many_requests"                                            |
```
Q-websearcherr-01 (Round 22 of the 10-spec questions log; critic CR-43) amends Q-ratifycode-01 for
WebSearch: when at least one result block of the response holds a result, the results are returned
and the error blocks are ignored, in either order (rows 4 and 5); an error result naming the
`error_code` of the first error block comes only when no search result arrived (rows 2 and 3).
`max_uses_exceeded` is reachable by design after the 8 searches of C001-REQ-0621. Kinds and texts:
C001-IF-012 §11 "Error blocks" and "Failures of the request"; `server_tool_unavailable`
(ERR-TOOL-025) is the HTTP 400 rejection only (row 1), an error block without any search result is
`network_failure` (ERR-TOOL-020).

### C001-REQ-0626 — Search with the model of the query
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE WebSearch tool SHALL send its request with the model in effect for the query (C001-US-0203).
- **Rationale:** RC-19 (server-side search needs a model that supports it; the query's model is the one the developer chose).
- **Open items:** RC-19 does not state which model Claude Code uses for the search request; the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0602
- **Priority:** Should
- **Acceptance:** C001-AC-0626.1

#### C001-AC-0626.1 — The search request uses the model in effect for the query
```gherkin
Scenario: C001-TS-0649 — Model of the search request
  Given the query's model option is the alias "sonnet"
  When the model calls WebSearch with query "rust async runtime"
  Then the secondary request recorded by the mock server names the same model ID as the agent-loop requests
```

```gherkin
@oracle
Scenario: C001-TS-0650 — Compare the search request's model with Claude Code
  When the runtime and Claude Code 2.1.332 each run a WebSearch call with the same query model
  Then the parity notes record the model each one used for the search request
```

### C001-REQ-0627 — Count web-tool requests in the run's usage
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL add the token usage of every secondary Messages API request of the WebFetch and WebSearch tools, and the number of server-side web searches they ran, to the usage and cost reported for the run.
- **Rationale:** C001-US-0207 (usage includes web-search requests; per-model breakdown); RC-05. Ratified as built (Q-ratifycode-01, 10-spec questions-log Round 18): the session records the usage of each secondary request and reports it in the result of the turn in which the call ran (C001-REQ-0230 to C001-REQ-0232); the same session-level record numbers the turns that scope the search cap of C001-REQ-0624.
- **Stories:** C001-US-0601, C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0627.1

#### C001-AC-0627.1 — Secondary request tokens and server-side searches are counted in the run's usage and cost
```gherkin
Scenario: C001-TS-0651 — Usage of a turn with one WebFetch and one WebSearch
  Given the query's model is M and the model table maps "haiku" to H
  And the mock server reports for the two agent-loop requests 1000 input and 100 output tokens each, on model M
  And it reports for the WebFetch secondary request 500 input and 50 output tokens, on model H
  And it reports for the WebSearch secondary request 300 input and 40 output tokens and 3 web search requests, on model M
  When the turn ends
  Then the result message reports 2800 input tokens and 290 output tokens in total
  And the per-model usage reports 2300 input and 240 output tokens for M and 500 input and 50 output tokens for H
  And the result message reports 3 web search requests
  And the cost estimate includes the cost of the H tokens and of the 3 web search requests
```

```gherkin
Scenario: C001-TS-0691 — Secondary usage counts in the result of the turn in which the call ran
  Given a Client session on model M whose turn 1 ended after one agent-loop request with 1000 input and 100 output tokens and no web call, its result reporting 1000 input tokens, 100 output tokens and no web search request
  And the mock server scripts for turn 2 two agent-loop requests with 1000 input and 100 output tokens each, on model M, the first calling WebSearch, and a secondary search request reporting 300 input and 40 output tokens and 2 web search requests, on model M
  When the developer sends the user message "Search"
  Then the turn 2 result reports 2300 input tokens, 240 output tokens and 2 web search requests
```
The session records the usage of each secondary request and reports it in the result of the turn
in which the call ran, ratified as built (Q-ratifycode-01; C001-REQ-0627 rationale).

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
