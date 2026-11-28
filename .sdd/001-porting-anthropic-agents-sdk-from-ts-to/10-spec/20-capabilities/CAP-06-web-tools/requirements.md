---
id: "C001-CAP-06"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Web tools"
---
# C001-CAP-06 — Requirements

Stories: [stories.md](stories.md). Network-call rule: C001-DEC-006, constitution v3 (Forbidden
technologies, user-initiated network calls) and C001-CON-05. Modes, rule evaluation, the permission
callback and the denial when no callback is registered belong to C001-CAP-07; which settings count
as user configuration (workspace trust) belongs to C001-US-0805. Parity notes (DOD-G-07) record every
**Parity** line below against `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332
(C001-DEC-007, C001-DEC-008). Terms used below (WebFetch tool, WebSearch tool, secondary request,
page request, agent-loop request, server-side web search tool, server-side web fetch tool,
link-local address, WebFetch proxy opt-in) belong in `40-domain/glossary-delta.md`; ask outcome is
defined with C001-CAP-07. The **WebFetch proxy opt-in** is the explicit application option that
lets page requests use the proxy variables `HTTPS_PROXY`, `HTTP_PROXY` and `NO_PROXY`
(C001-REQ-0629; option shape in C001-IF-001); a **link-local address** is one of 169.254.0.0/16 or
fe80::/10 (C001-REQ-0612). The size of WebFetch and
WebSearch results is bounded by C001-REQ-0321. Conventions and texts: C001-IF-012 §10 and §11;
component C001-COMP-013.

**Execution design settled here** (C001-US-0601 and C001-US-0602 left it to this step): both web
tools are client-declared tools that the runtime executes only after the permission engine allows the
call (C001-REQ-0601, C001-REQ-0602). WebFetch retrieves the page from the user's machine and answers
through a secondary Messages API request (C001-REQ-0606), as Claude Code does (RC-18). WebSearch runs
one secondary Messages API request that carries Anthropic's server-side web search tool
(C001-REQ-0620), the only search backend (RC-19, C001-AS-04). The server-side `web_fetch` tool is not
used in CHG-001: whether it is a beta API is not established (RK-12 and scope.md §5 allow a beta
feature only with a fallback, and that fallback would be the client-side fetch), it is unavailable on
Amazon Bedrock (RC-18, relevant to RC-35), and it drops Claude Code's observable fetch rules
(C001-DEC-008). A server-side variant is additive behind the same tool later (constitution
Principle 6).

## Approval of every web call (C001-US-0603)

### C001-REQ-0601 — Never declare server-side web tools in agent-loop requests
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT declare the Messages API server-side web search tool or web fetch tool in the requests of the agent loop.
- **Rationale:** C001-DEC-006 (every call passes the permission engine before it happens). A server-side tool declared in the agent-loop request runs on Anthropic's side with no client-side permission check (RC-18, RC-19). The secondary requests of C001-REQ-0606 and C001-REQ-0620 are sent only after approval and are not agent-loop requests.
- **Stories:** C001-US-0603, C001-US-0601, C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0601.1

### C001-REQ-0602 — No network request before approval
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL NOT send a network request for a WebFetch or WebSearch call before the permission engine has allowed that call.
- **Rationale:** C001-DEC-006; constitution v3 (a model-requested call counts as user-initiated only after approval); C001-CON-05. Approval sources (prompt answer, user-configured rule, the user-selected `bypassPermissions` mode) are defined in C001-CAP-07 (C001-REQ-0704, C001-REQ-0706, Q-acceptedits-01).
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0602.1

### C001-REQ-0603 — Ask when no user configuration decides a web call
- **Pattern:** state-driven
- **Statement:** WHILE no permission rule and no permission mode set by the user resolves a WebFetch or WebSearch call, THE permission engine SHALL give that call the ask outcome.
- **Rationale:** C001-DEC-006 refinement (Q-webperm-01: default ask, no built-in allow default, no preapproved domain list); constitution v3 (a built-in default or preapproved list shipped by the SDK is not user approval). Allow rules and a default mode from an untrusted shared project file are not user configuration (C001-US-0805). In the SDK the ask outcome goes to the permission callback (C001-US-0706) and, with no callback, the call is denied (C001-REQ-0703); the CLI app prompts (C001-US-1204). Of the permission modes, only `bypassPermissions` resolves a web call without a rule (C001-REQ-0706); `acceptEdits` approves file edits only (C001-REQ-0704, Q-acceptedits-01), and `dontAsk` turns the ask outcome into a denial (C001-REQ-0705).
- **Parity:** Claude Code 2.1.332 lets WebFetch reach a preapproved documentation-domain list without a prompt (RC-18). CHG-001 ships no such list.
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0603.1

### C001-REQ-0604 — Match a domain rule on the exact host
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine evaluates a rule `WebFetch(domain:<host>)` against a WebFetch call, THE permission engine SHALL match the rule only when the host of the call's URL equals `<host>`, compared without regard to letter case.
- **Rationale:** RC-18 (permission rule `WebFetch(domain:example.com)`). Rule syntax and evaluation order are C001-US-0703.
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0604.1

### C001-REQ-0605 — Match a wildcard domain rule on subdomains
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine evaluates a rule `WebFetch(domain:*.<host>)` against a WebFetch call, THE permission engine SHALL match the rule only when the host of the call's URL ends with `.<host>`, compared without regard to letter case.
- **Rationale:** RC-18 (`*.example.com` form).
- **Open items:** RC-18 does not state whether `*.example.com` also matches `example.com`; this requirement says no, the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0603
- **Priority:** Must
- **Acceptance:** C001-AC-0605.1

## WebFetch (C001-US-0601)

### C001-REQ-0606 — Answer a prompt about a fetched page
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a WebFetch call, THE WebFetch tool SHALL return, as the tool result, the answer of a secondary Messages API request that receives the call's `prompt` and the content the runtime retrieved from the call's `url`.
- **Rationale:** RC-18 (client-side fetch, then a separate model call answers the question about the page); design note at the top of this file. The secondary request's instructions are written from scratch (C001-CON-07). TLS through rustls only (NFR-D-04).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0606.1

### C001-REQ-0607 — Use the haiku alias for the secondary request
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL send its secondary request with the model alias `haiku`, resolved per C001-US-0203.
- **Rationale:** RC-18 (the `web-fetch` subagent uses the Haiku alias by default). The alias resolves through the model table (C001-IF-015); secondary request form: C001-IF-012 §10.
- **Parity:** RC-18 names Haiku as Claude Code's default for this request; CHG-001 offers no option to choose another model (C001-IF-012 §10). Such an option is additive in a later release (constitution Principle 6).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0607.1

### C001-REQ-0608 — Convert HTML to Markdown
- **Pattern:** event-driven
- **Statement:** WHEN the content retrieved for a WebFetch call has the media type `text/html`, THE WebFetch tool SHALL convert it to Markdown before the secondary request.
- **Rationale:** RC-18 (`Accept` prefers Markdown; the model reads Markdown).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0608.1

### C001-REQ-0609 — Cap the content passed to the secondary request
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL pass at most the first 100 000 characters of the retrieved, converted content to the secondary request.
- **Rationale:** RC-18 (first 100 000 characters).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0609.1

### C001-REQ-0610 — Prefer Markdown in the request
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL send each page request with an `Accept` header that lists `text/markdown` before `text/html`.
- **Rationale:** RC-18 (`Accept` prefers Markdown).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0610.1

### C001-REQ-0611 — Identify the app in the User-Agent
- **Pattern:** ubiquitous
- **Statement:** THE WebFetch tool SHALL send each page request with a `User-Agent` header that starts with `oxigent/` followed by the version of the runtime.
- **Rationale:** RC-18 (a dedicated `User-Agent`); name family `oxigent` (Q-names-02); C001-CON-08 (no "Claude Code" in names).
- **Parity:** Claude Code's `User-Agent` starts with `Claude-User` (RC-18); CHG-001 does not present itself as an Anthropic agent.
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0611.1

### C001-REQ-0612 — Refuse local, link-local, cloud metadata and dotless hosts
- **Pattern:** unwanted-behaviour
- **Statement:** IF the host of a WebFetch call's URL is `localhost`, a host name without a dot, a loopback address (127.0.0.0/8 in dotted, integer, octal or hexadecimal IPv4 notation, `::1`, or an IPv4-mapped IPv6 form of 127.0.0.0/8), an unspecified address (`0.0.0.0`, `::`) [ASSUMPTION: Q-loopback-01], a link-local address (169.254.0.0/16 in any of these IPv4 notations, fe80::/10, or an IPv4-mapped IPv6 form of 169.254.0.0/16) [ASSUMPTION: Q-webfetch-01], one of the two cloud metadata addresses `fd00:ec2::254` (in any IPv6 notation) and `100.100.100.200` (in any of these IPv4 notations or its IPv4-mapped IPv6 form), or, when the page request connects directly (C001-REQ-0628), a host name with at least one resolved address of these kinds, THEN THE WebFetch tool SHALL return an error result without sending a page request.
- **Rationale:** RC-18 (refuses `localhost` and dotless hosts). The checks run after approval (C001-REQ-0602), so the name lookup is no unapproved network call. On a direct connection the page request connects only to the addresses checked, so a second name lookup cannot bypass the check; through a proxy, which resolves the name itself, only the literal host is checked (C001-REQ-0629, Q-proxy-01). Cloud metadata endpoints hand out credentials in answer to a GET without headers. 169.254.169.254 lies in the link-local range. AWS's IPv6 endpoint `fd00:ec2::254` (in fc00::/7) and Alibaba Cloud's `100.100.100.200` (in the shared address space 100.64.0.0/10) lie outside it, so they are refused as two single addresses (Q-webfetch-02, answered by P-01 in questions-log Round 10, "Refuse the two"; critic CR-21). All of these are refused after a bare `WebFetch` allow rule and in `bypassPermissions` too. The rest of fc00::/7 and of 100.64.0.0/10 stays reachable after approval (Q-webfetch-02, Round 10), and so do private-network (RFC 1918) hosts (Q-webfetch-01: intranet hosts reachable after approval). Each followed redirect target is checked again (C001-REQ-0614). Kind `url_rejected` (ERR-TOOL-023); check order in C001-IF-012 §10.
- **Parity:** Claude Code refuses `localhost` and dotless hosts (RC-18); CHG-001 also refuses loopback, unspecified and link-local addresses and the two cloud metadata addresses in every spelling and, on a direct connection, host names that resolve to them, closing the same local-access and credential path.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0612.1

### C001-REQ-0613 — Refuse URLs other than HTTP and HTTPS
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `url` of a WebFetch call is not an absolute URL with the scheme `http` or `https`, THEN THE WebFetch tool SHALL return an error result without sending a request.
- **Rationale:** RC-18 (web pages); keeps `file:` and other schemes out of the network tool.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0613.1

### C001-REQ-0614 — Follow a redirect within the same host
- **Pattern:** event-driven
- **Statement:** WHEN a page request is answered with a redirect to a URL whose host equals the requested host or differs from it only by an added or removed leading `www.`, and the call has followed fewer than 10 redirects, THE WebFetch tool SHALL follow the redirect after checking the new URL per C001-REQ-0612 and C001-REQ-0613.
- **Rationale:** RC-18 (follows redirects only when the host changes by no more than `www.`). At most 10 hops (C001-IF-012 §10) bound a redirect loop; a further redirect is a failure (C001-REQ-0617). The `www.` variant is another host name and may resolve elsewhere, hence the new check.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0614.1

### C001-REQ-0615 — Report a redirect to another host
- **Pattern:** unwanted-behaviour
- **Statement:** IF a page request is answered with a redirect to any other host, THEN THE WebFetch tool SHALL return a result that states the redirect target URL without requesting it.
- **Rationale:** RC-18 (redirect rule). A fetch of the new URL is a new WebFetch call that passes the permission engine again (C001-REQ-0602).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0615.1

### C001-REQ-0616 — Abort a download after five minutes
- **Pattern:** unwanted-behaviour
- **Statement:** IF the response to a page request has not been received in full 300 s after the request was sent, THEN THE WebFetch tool SHALL abort the request and return an error result that states the 300 s deadline.
- **Rationale:** RC-18 (five-minute download deadline).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0616.1

### C001-REQ-0617 — Report a failed fetch or secondary request
- **Pattern:** unwanted-behaviour
- **Statement:** IF a page request fails, is answered with a further same-host redirect after the call has followed 10 redirects (C001-REQ-0614), is answered with an HTTP status of 400 or above, or the secondary request fails, THEN THE WebFetch tool SHALL return an error result that names the failure and, when there is one, the HTTP status code.
- **Rationale:** RC-18; tool failures reach the model as error results and do not fail the query (F-14, C001-US-0109). Kinds `network_failure` and `http_status` (ERR-TOOL-020, ERR-TOOL-021).
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0617.1

### C001-REQ-0618 — Refuse content that is not text
- **Pattern:** unwanted-behaviour
- **Statement:** IF the content retrieved for a WebFetch call has a media type, compared without its parameters and without regard to letter case, other than `text/*`, `application/json`, `application/xml`, `application/xhtml+xml` or a type with the structured-syntax suffix `+json` or `+xml`, or has no `Content-Type` header and is not valid UTF-8 or contains a NUL byte, THEN THE WebFetch tool SHALL return an error result that names the media type, or states that none was given [ASSUMPTION: Q-webmedia-01].
- **Rationale:** RC-18 (the tool returns an answer about page text); binary forms such as PDF and images are outside C001-US-0601. Structured-syntax suffixes (RFC 6839) mark JSON and XML text, for example `application/ld+json` and `application/atom+xml`. Content without a `Content-Type` that passes the test goes on as plain text (C001-REQ-0606); the NUL-byte test mirrors the Read tool's binary test (C001-REQ-0411). Kind `unsupported_media_type` (ERR-TOOL-022).
- **Open items:** RC-18 does not state Claude Code's handling of non-text media types; the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0618.1

### C001-REQ-0619 — Reuse a page fetched in the last 15 minutes
- **Pattern:** optional-feature
- **Statement:** WHERE an allowed WebFetch call names a URL that the runtime process retrieved less than 15 minutes earlier, THE WebFetch tool SHALL reuse the retrieved content without a new page request.
- **Rationale:** RC-18 (15-minute cache). The call still passes the permission engine (C001-REQ-0602).
- **Stories:** C001-US-0601
- **Priority:** Could
- **Acceptance:** C001-AC-0619.1

### C001-REQ-0628 — Connect page requests directly by default
- **Pattern:** state-driven
- **Statement:** WHILE the application has not given the WebFetch proxy opt-in, THE WebFetch tool SHALL send each page request over a direct connection to an address checked per C001-REQ-0612, without using a proxy that `HTTPS_PROXY` or `HTTP_PROXY` names.
- **Rationale:** Q-proxy-01 (questions-log Round 8, "Proxy only by opt-in"; critic CR-5). A proxy resolves the host name itself, so the resolved-address check and address pinning of C001-REQ-0612 hold only on a direct connection. The model layer still honours the proxy variables for Messages API requests, secondary requests included (C001-IF-014 §2). Where only a proxy reaches the internet, WebFetch needs the opt-in (C001-REQ-0629).
- **Parity:** Proxy use of Claude Code's WebFetch is not stated in RC-18; CHG-001 connects directly unless the application opts in. Not checked against the oracle in CHG-001.
- **Stories:** C001-US-0601
- **Priority:** Must
- **Acceptance:** C001-AC-0628.1

### C001-REQ-0629 — Use the proxy variables for page requests by opt-in
- **Pattern:** optional-feature
- **Statement:** WHERE the application gives the WebFetch proxy opt-in, THE WebFetch tool SHALL send each page request through the proxy that `HTTPS_PROXY` names for an `https` URL or `HTTP_PROXY` names for an `http` URL, except for a host that `NO_PROXY` lists.
- **Rationale:** Q-proxy-01 (questions-log Round 8, "Proxy only by opt-in": direct by default; an explicit option enables the proxy, with the weaker check documented). Through a proxy, C001-REQ-0612 checks the literal host only, because the proxy resolves the name; a host name that resolves to a loopback, unspecified or link-local address or to one of the two cloud metadata addresses is then not refused. C001-IF-001 documents this with the option and C001-IF-012 §10 gives the check order. A host that `NO_PROXY` lists, or a URL scheme whose variable is unset or empty, gets the direct connection of C001-REQ-0628 with the full check. The variables are read like the model layer's (C001-IF-014 §2). The CLI app gives the opt-in when the environment variable `OXIGENT_WEBFETCH_PROXY` is non-empty (C001-REQ-1247; Q-proxycli-01, questions-log Round 9).
- **Stories:** C001-US-0601
- **Priority:** Should
- **Acceptance:** C001-AC-0629.1

## WebSearch (C001-US-0602)

### C001-REQ-0620 — Return result titles and URLs for a query
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a WebSearch call, THE WebSearch tool SHALL return the title and URL of each result of a secondary Messages API request that carries the call's `query` and the server-side web search tool.
- **Rationale:** RC-19 (Anthropic's web search backend through the Messages API; titles and URLs only); C001-AS-04; design note at the top of this file.
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0620.1

### C001-REQ-0621 — Limit backend searches per call
- **Pattern:** ubiquitous
- **Statement:** THE WebSearch tool SHALL limit the server-side web search tool of its request to at most 8 searches.
- **Rationale:** RC-19 (up to eight backend searches per call). One approved call covers the searches of its one request.
- **Stories:** C001-US-0602
- **Priority:** Should
- **Acceptance:** C001-AC-0621.1

### C001-REQ-0622 — Pass the domain filter
- **Pattern:** optional-feature
- **Statement:** WHERE a WebSearch call lists allowed domains or blocked domains, THE WebSearch tool SHALL pass that list to the server-side web search tool of its request.
- **Rationale:** RC-19 (`allowed_domains` or `blocked_domains`).
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0622.1

### C001-REQ-0623 — Refuse both domain lists together
- **Pattern:** unwanted-behaviour
- **Statement:** IF a WebSearch call lists both allowed domains and blocked domains, THEN THE WebSearch tool SHALL return an error result without sending a request.
- **Rationale:** RC-19 (allowed or blocked domains, not both).
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0623.1

### C001-REQ-0624 — Cap searches per turn
- **Pattern:** unwanted-behaviour
- **Statement:** IF 200 WebSearch calls of the current turn have already sent a request, THEN THE WebSearch tool SHALL return an error result for each further WebSearch call of that turn without sending a request.
- **Rationale:** RC-19 (cap of 200 calls, applied per turn in `-p` and the SDK).
- **Parity:** Claude Code's interactive per-session cap with hourly refill (RC-19) is not reproduced; the SDK and the CLI app both apply the per-turn cap.
- **Stories:** C001-US-0602
- **Priority:** Should
- **Acceptance:** C001-AC-0624.1

### C001-REQ-0625 — Report unavailable server-side search
- **Pattern:** unwanted-behaviour
- **Statement:** IF the Messages API rejects the server-side web search tool for the account or the model, THEN THE WebSearch tool SHALL return an error result that states the cause the API reported.
- **Rationale:** C001-AS-04 (server-side search may be unavailable to an account); RC-19 (not available on every provider and model). No client-side search provider is part of CHG-001.
- **Stories:** C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0625.1

### C001-REQ-0626 — Search with the model of the query
- **Pattern:** ubiquitous
- **Statement:** THE WebSearch tool SHALL send its request with the model in effect for the query (C001-US-0203).
- **Rationale:** RC-19 (server-side search needs a model that supports it; the query's model is the one the developer chose).
- **Open items:** RC-19 does not state which model Claude Code uses for the search request; the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0602
- **Priority:** Should
- **Acceptance:** C001-AC-0626.1

## Usage of web-tool requests (C001-US-0601, C001-US-0602)

### C001-REQ-0627 — Count web-tool requests in the run's usage
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL add the token usage of every secondary Messages API request of the WebFetch and WebSearch tools, and the number of server-side web searches they ran, to the usage and cost reported for the run.
- **Rationale:** C001-US-0207 (usage includes web-search requests; per-model breakdown); RC-05.
- **Stories:** C001-US-0601, C001-US-0602
- **Priority:** Must
- **Acceptance:** C001-AC-0627.1
