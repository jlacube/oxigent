---
capability: model-client-and-auth
inventory_only: false
updated: 2026-12-09
---
# CAP-model-client-and-auth — Living specification

## Requirements

### C001-REQ-0201 — Send an API key in the x-api-key header
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the selected credential is an API key, THE SDK SHALL send it in the `x-api-key` header of every Messages API request.
- **Rationale:** F-03 kept in part (C001-DEC-005); RC-01 and RC-34 header use. The key appears in no log, `Debug` output or diagnostic record (NFR-D-03); TLS through rustls only (NFR-D-04).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0201.1

#### C001-AC-0201.1 — An API-key credential is sent in x-api-key on every request
```gherkin
@mock-http
Scenario: C001-TS-02001 — Both requests of a tool round carry the key
  Given the API-key option "sk-test-canary-1" and a session whose response 1 is a tool call and response 2 a successful response
  When the developer runs query() with the prompt "Use the tool"
  Then both requests recorded by the mock server carry the header "x-api-key: sk-test-canary-1"
  And neither request carries an "Authorization" header
```
```gherkin
Scenario: C001-TS-02002 — The key is absent from Debug output of the options
  Given options built with the API-key option "sk-test-canary-1"
  When the test formats the options with "{:?}"
  Then the output contains neither "sk-test-canary-1" nor any 8-character substring of it
```

### C001-REQ-0202 — Send a bearer token in the Authorization header
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the selected credential is a bearer token, THE SDK SHALL send it as `Authorization: Bearer <token>` in every Messages API request.
- **Rationale:** RC-01, RC-34 (gateway bearer token); NFR-D-03.
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0202.1

#### C001-AC-0202.1 — A bearer-token credential is sent as Authorization: Bearer on every request
```gherkin
@mock-http
Scenario: C001-TS-02003 — Gateway bearer token
  Given the bearer-token option "tok-canary-2" and a session of two requests
  When the developer runs query() with the prompt "Use the tool"
  Then both requests carry the header "Authorization: Bearer tok-canary-2"
  And neither request carries an "x-api-key" header
```

### C001-REQ-0203 — Select the credential by a fixed precedence
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL take the credential of a session from the first of these sources that is set to a non-empty value: the bearer-token option, the API-key option, the key-helper option, the `ANTHROPIC_AUTH_TOKEN` environment variable, the `ANTHROPIC_API_KEY` environment variable, the `apiKeyHelper` settings key (C001-CAP-08), a source set to the empty string counting as not set.
- **Rationale:** RC-34 order (bearer token, then API key, then key helper), applied first to options set in code and then to the environment and settings. An empty value cannot authenticate, so selection moves on to the next source instead of sending a request that the API refuses with HTTP 401 (Q-credempty-01, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). Resolver: C001-COMP-010; options: C001-IF-001 §5. `query()` reads settings files only from the sources the caller lists (Q-settingsdefault-01); an `apiKeyHelper` from a shared project file applies only after workspace trust (C001-DEC-009, C001-US-0805).
- **Parity note:** The reference has no credential options and reads only the environment and settings (F-03); here options set in code come first. `CLAUDE_CODE_OAUTH_TOKEN`, Claude Code's credential store and cloud-provider selection are not credential sources (C001-CON-06, C001-NG-03; RC-35 later).
- **Stories:** C001-US-0201, C001-US-0202
- **Priority:** Must
- **Acceptance:** C001-AC-0203.1

#### C001-AC-0203.1 — The first set source in the fixed order supplies the credential
```gherkin
@mock-http
Scenario Outline: C001-TS-02004 — With <sources> set, <winner> is used
  Given exactly these credential sources are set: <sources>
  When the developer runs query() with the prompt "Hi"
  Then the request carries <header>

  Examples:
    | sources                                                                                  | winner                 | header                                  |
    | bearer option "b1", API-key option "k1", ANTHROPIC_AUTH_TOKEN "t1", ANTHROPIC_API_KEY "e1" | the bearer option      | "Authorization: Bearer b1"              |
    | API-key option "k1", key-helper option printing "h1", ANTHROPIC_AUTH_TOKEN "t1"           | the API-key option     | "x-api-key: k1"                         |
    | key-helper option printing "h1", ANTHROPIC_AUTH_TOKEN "t1", ANTHROPIC_API_KEY "e1"        | the key-helper option  | "x-api-key: h1"                         |
    | ANTHROPIC_AUTH_TOKEN "t1", ANTHROPIC_API_KEY "e1", settings apiKeyHelper printing "s1"    | ANTHROPIC_AUTH_TOKEN   | "Authorization: Bearer t1"              |
    | ANTHROPIC_API_KEY "e1", settings apiKeyHelper printing "s1"                                | ANTHROPIC_API_KEY      | "x-api-key: e1"                         |
    | settings apiKeyHelper printing "s1" in the listed user settings source                    | the apiKeyHelper key   | "x-api-key: s1"                         |
```
```gherkin
@mock-http
Scenario: C001-TS-02005 — An apiKeyHelper from an untrusted project file is not used
  Given the only credential source is an apiKeyHelper printing "p1" in the project settings file of a workspace that is not trusted
  And the project settings source is listed
  When the developer runs query() with the prompt "Hi"
  Then the start fails with the typed missing-credential error
  And the helper did not run and the mock server received no request
```
```gherkin
@mock-http
Scenario: C001-TS-02006 — Settings files are not read unless a source is listed
  Given a user settings file with an apiKeyHelper printing "s1" and no settings source listed in the options
  When the developer runs query() with the prompt "Hi"
  Then the start fails with the typed missing-credential error and the helper did not run
```
```gherkin
@mock-http
Scenario: C001-TS-02007 — Claude Code credentials are not a source
  Given only the environment variable CLAUDE_CODE_OAUTH_TOKEN "oauth-1" is set
  When the developer runs query() with the prompt "Hi"
  Then the start fails with the typed missing-credential error
  And the mock server received no request
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02068 — An empty <empty> is skipped in favour of <winner>
  Given exactly these credential sources are set: <sources>
  When the developer runs query() with the prompt "Hi"
  Then the request carries <header>
  And the init message's credential source names <winner>

  Examples:
    | empty                | sources                                                        | winner                | header                     |
    | bearer-token option  | bearer option "", API-key option "k1"                          | the API-key option    | "x-api-key: k1"            |
    | API-key option       | API-key option "", ANTHROPIC_AUTH_TOKEN "t1"                   | ANTHROPIC_AUTH_TOKEN  | "Authorization: Bearer t1" |
    | ANTHROPIC_AUTH_TOKEN | ANTHROPIC_AUTH_TOKEN "", ANTHROPIC_API_KEY "e1"                | ANTHROPIC_API_KEY     | "x-api-key: e1"            |
    | ANTHROPIC_API_KEY    | ANTHROPIC_API_KEY "", settings apiKeyHelper printing "s1" in the listed user settings source | the apiKeyHelper key | "x-api-key: s1" |
```

### C001-REQ-0204 — Send requests to the configured base URL
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE a base URL is set through the base-URL option or the `ANTHROPIC_BASE_URL` environment variable, THE SDK SHALL send every Messages API request to that base URL instead of `https://api.anthropic.com`, the option taking precedence over the variable, a source set to the empty string counting as not set.
- **Rationale:** F-03, RC-01, RC-34 (gateways). The base URL is an endpoint the user configures (constitution, Forbidden technologies). The empty-string rule is the one of C001-REQ-0203, so an exported but empty variable leaves the default in place (Q-baseurl-02, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). Invalid values: C001-REQ-0236 (option), C001-REQ-0237 (variable).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0204.1

#### C001-AC-0204.1 — Requests go to the base-URL option, else ANTHROPIC_BASE_URL, else api.anthropic.com
```gherkin
@mock-http
Scenario Outline: C001-TS-02008 — Base URL from <source>
  Given the base-URL option <option> and ANTHROPIC_BASE_URL <env>
  When the developer runs query() with the prompt "Hi"
  Then the request reaches <target>

  Examples:
    | source        | option                     | env                        | target                                  |
    | the option    | "http://127.0.0.1:<port1>" | unset                      | the mock server on port1                |
    | the variable  | unset                      | "http://127.0.0.1:<port2>" | the mock server on port2                |
    | both          | "http://127.0.0.1:<port1>" | "http://127.0.0.1:<port2>" | the mock server on port1 only           |
```
```gherkin
Scenario: C001-TS-02009 — Without a base URL the default host is used
  Given no base-URL option, ANTHROPIC_BASE_URL unset and HTTPS_PROXY pointing to a recording proxy that refuses every request
  When the developer runs query() with the prompt "Hi"
  Then the recording proxy received a CONNECT request for "api.anthropic.com:443"
```
```gherkin
@mock-http
Scenario: C001-TS-02010 — A base URL with a path prefix keeps the prefix
  Given the base-URL option "http://127.0.0.1:<port>/gateway"
  When the developer runs query() with the prompt "Hi"
  Then the mock server received the request on the path "/gateway/v1/messages"
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02075 — An empty <empty> counts as not set
  Given the base-URL option <option> and ANTHROPIC_BASE_URL <env>, and HTTPS_PROXY pointing to a recording proxy that refuses every request
  When the developer runs query() with the prompt "Hi"
  Then the request reaches <target>

  Examples:
    | empty                | option                     | env                        | target                                                        |
    | base-URL option      | ""                         | "http://127.0.0.1:<port2>" | the mock server on port2                                      |
    | ANTHROPIC_BASE_URL   | unset                      | ""                         | the recording proxy as a CONNECT request for "api.anthropic.com:443" |
```

### C001-REQ-0236 — Reject an invalid base-URL option
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets the base-URL option to a non-empty value that is not an absolute URL with the scheme `http` or `https`, THEN THE SDK SHALL reject the options with a typed configuration error that names the rejected URL with its user info shown as `***@`.
- **Rationale:** Constitution Principle 5; story C001-US-0110 (invalid configurations are rejected before the first model request). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-016 ([errors.md](../../50-interfaces/errors.md) §1). An empty option counts as not set (C001-REQ-0204). The user info is a secret (C001-NFR-003) and is masked by the rule of [errors.md](../../50-interfaces/errors.md) "URLs in texts", which also covers a value that is no valid URL; the rest of the URL is shown as it is (Q-dod017obs-01, 10-spec questions-log Round 57, "Fix both"; observation O1 of the C001-DOD-017 review).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0236.1

#### C001-AC-0236.1 — A non-empty base-URL option that is not an absolute http or https URL is a typed configuration error naming the URL with its user info shown as `***@`
```gherkin
@mock-http
Scenario Outline: C001-TS-02076 — Base-URL option "<url>" is rejected
  Given an options builder with valid settings otherwise
  When the developer builds the options with the base-URL option "<url>"
  Then building returns the typed configuration error (code ERR-CFG-016) naming "<shown>"
  And the Display and Debug texts of the error hold "@" only as part of "***@"
  And the mock server received no request

  Examples:
    | url                                  | shown                                |
    | 127.0.0.1:8080                       | 127.0.0.1:8080                       |
    | /v1                                  | /v1                                  |
    | ftp://gateway.local                  | ftp://gateway.local                  |
    | file:///tmp/socket                   | file:///tmp/socket                   |
    | http//missing-colon                  | http//missing-colon                  |
    | ftp://u:p@gateway.local              | ftp://***@gateway.local              |
    | u:p@gateway.local:8080               | ***@gateway.local:8080               |
    | file://user:p@ss@host/tmp/socket     | file://***@host/tmp/socket           |
    | http//u:p@gateway.local              | ***@gateway.local                    |
    | ftp://u:p w@gateway.local            | ftp://***@gateway.local              |
    | u:p@gateway.local/v1?next=https://x  | ***@gateway.local/v1?next=https://x  |
```
The last six rows carry user info, which the error shows as `***@` (C001-NFR-003;
[errors.md](../../50-interfaces/errors.md) "URLs in texts", rule 1): the part replaced starts after
a leading `<scheme>://`, or at the value's first character when the value does not start with one
(`http//`, a `://` later in the value), and runs to the value's last `@`, white space included.
The space row uses `ftp` so that its scheme rejects it whatever the URL parser does with a space
in the user info (a WHATWG parser percent-encodes it and accepts the `https` form).
```gherkin
Scenario Outline: C001-TS-02077 — Base-URL option "<url>" is accepted
  Given an options builder with valid settings otherwise
  When the developer builds the options with the base-URL option "<url>"
  Then building succeeds

  Examples:
    | url                              |
    | http://127.0.0.1:8080            |
    | https://gateway.example.com/llm  |
    | HTTPS://GATEWAY.EXAMPLE.COM      |
```

### C001-REQ-0237 — Fail the start on an invalid ANTHROPIC_BASE_URL
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF no base-URL option is set and the `ANTHROPIC_BASE_URL` environment variable holds a non-empty value that is not an absolute URL with the scheme `http` or `https` when a query or `Client` session starts, THEN THE SDK SHALL fail the start with a typed configuration error that names the rejected URL with its user info shown as `***@`, without sending a Messages API request.
- **Rationale:** Constitution Principle 5. The variable is read when the session starts, not by `OptionsBuilder::build`, so the error surfaces from `Client::connect` or as the first item of a `Query` (C001-IF-001 §3); code ERR-CFG-016 ([errors.md](../../50-interfaces/errors.md) §1). Failing instead of falling back to `https://api.anthropic.com` keeps a credential selected for a gateway from reaching another host (Q-baseurl-01, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). The variable can come from the applied `env` settings key (C001-REQ-0815); with the option set it is not read (C001-REQ-0204). User info masked as for C001-REQ-0236 (C001-NFR-003; Q-dod017obs-01, 10-spec questions-log Round 57).
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0237.1

#### C001-AC-0237.1 — With no option set, an invalid non-empty ANTHROPIC_BASE_URL fails the start with the configuration error naming the URL, its user info shown as `***@`, and sends nothing
```gherkin
@mock-http
Scenario Outline: C001-TS-02078 — ANTHROPIC_BASE_URL "<url>" fails the <entry> start
  Given no base-URL option and ANTHROPIC_BASE_URL "<url>"
  When the developer <entry_action>
  Then <surface> is the typed configuration error (code ERR-CFG-016) naming "<shown>"
  And the Display and Debug texts of the error hold "@" only as part of "***@"
  And no Messages API request was sent to any host

  Examples:
    | url                                 | shown                               | entry  | entry_action                                | surface                               |
    | gateway.local:8080                  | gateway.local:8080                  | query  | runs query() with the prompt "Hi"           | the first item of the query stream    |
    | ftp://gateway.local                 | ftp://gateway.local                 | Client | opens a Client session with Client::connect | the error returned by connecting      |
    | u:p@gateway.local:8080              | ***@gateway.local:8080              | query  | runs query() with the prompt "Hi"           | the first item of the query stream    |
    | ftp://u:p@gateway.local             | ftp://***@gateway.local             | Client | opens a Client session with Client::connect | the error returned by connecting      |
    | u:p@gateway.local/v1?next=https://x | ***@gateway.local/v1?next=https://x | Client | opens a Client session with Client::connect | the error returned by connecting      |
```
The last three rows carry user info, shown as `***@` as in C001-TS-02076 (C001-NFR-003).
```gherkin
@mock-http
Scenario: C001-TS-02079 — An invalid variable is not read when the option is set
  Given the base-URL option "http://127.0.0.1:<port1>" and ANTHROPIC_BASE_URL "not a url"
  When the developer runs query() with the prompt "Hi"
  Then the request reaches the mock server on port1
  And the result message has subtype "success"
```
```gherkin
@mock-http
Scenario: C001-TS-02080 — An invalid value applied through the env settings key fails the start
  Given no base-URL option, the listed user settings source holding "env": {"ANTHROPIC_BASE_URL": "gateway.local"}, and the variable unset in the process
  When the developer runs query() with the prompt "Hi"
  Then the first item of the query stream is the typed configuration error (code ERR-CFG-016) naming "gateway.local"
  And no Messages API request was sent to any host
```

### C001-REQ-0239 — Fail the start on a proxy variable that is not an http or https URL
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF `HTTP_PROXY`, `HTTPS_PROXY`, `http_proxy` or `https_proxy` holds a non-empty value that is not an absolute URL with the scheme `http` or `https`, a value without a scheme such as `proxy.local:3128` included, when a query or `Client` session starts, THEN THE SDK SHALL fail the start with the proxy-value configuration error of C001-IF-014 §2 that names the variable without its value, without sending a Messages API request.
- **Rationale:** Q-proxyscheme-01 (20-plan questions-log Round 5, "Config error at start"): under C001-IF-014 §7 the failed proxy connection would otherwise count as a connection failure and be retried up to 10 times (C001-REQ-0221, C001-REQ-0223). No request is sent, so nothing is retried and no API retry message appears (C001-REQ-0222). The value is never shown, because a proxy URL can carry credentials in its user information (C001-NFR-003). A value without a scheme gives the same error, matching the absolute-URL rule of C001-REQ-0237: open sub-case O-3 of `20-plan/10-strategy.md` §4.2, decided by P-01 in Q-proxyscheme-03 (10-spec questions-log Round 11, "Configuration error"). The values come from the host process environment merged with the applied `env` settings key (C001-REQ-0815; C001-IF-014 §2). The error surfaces from `Client::connect` or as the first item of a `Query`, as for C001-REQ-0237 (C001-IF-001 §3); its code is the proxy-value row of [errors.md](../../50-interfaces/errors.md) §1. One check in the proxy rule function that the model layer shares with WebFetch's opt-in path produces it (Q-proxyscheme-02; C001-ADR-001, amendment of 2026-11-29); after a turn-start reload: C001-REQ-0240; on the WebFetch path: C001-REQ-0634.
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0239.1

#### C001-AC-0239.1 — A non-empty proxy variable that is not an absolute http or https URL, a scheme-less value included, fails the start with ERR-CFG-021 naming the variable without its value, and nothing is sent
```gherkin
@mock-http
Scenario Outline: C001-TS-02085 — <variable> holding a socks5 URL fails the start
  Given <variable> is the canary proxy URL and the other three proxy variables are unset
  When the developer runs query() with the prompt "Hi"
  Then the first item of the query stream is the typed configuration error (code ERR-CFG-021) with the message "<variable>: the value is not an http or https URL"
  And the error names the variable without its value
  And the mock server received no request, the listener on 127.0.0.1:1080 recorded no connection and the stream yields no API retry message

  Examples:
    | variable    |
    | HTTPS_PROXY |
    | HTTP_PROXY  |
    | https_proxy |
    | http_proxy  |
```
The `HTTPS_PROXY` and `https_proxy` rows also show that the check runs although the mock's `http`
base URL would not use these variables (C001-IF-014 §2 "Where it runs", case 1).
```gherkin
@mock-http
Scenario Outline: C001-TS-02086 — HTTPS_PROXY "<value>" fails the <entry> start
  Given HTTPS_PROXY is "<value>" and the other three proxy variables are unset
  When the developer <entry_action>
  Then <surface> is the typed configuration error (code ERR-CFG-021) naming "HTTPS_PROXY"
  And neither its Display text nor its Debug output contains "<value>"
  And the mock server received no request

  Examples:
    | value                      | entry  | entry_action                                | surface                            |
    | proxy.local:3128           | query  | runs query() with the prompt "Hi"           | the first item of the query stream |
    | proxy.local:3128           | Client | opens a Client session with Client::connect | the error returned by connecting   |
    | 127.0.0.1:3128             | query  | runs query() with the prompt "Hi"           | the first item of the query stream |
    | socks5h://proxy.local:1080 | query  | runs query() with the prompt "Hi"           | the first item of the query stream |
    | ftp://proxy.local          | Client | opens a Client session with Client::connect | the error returned by connecting   |
    | not a url                  | query  | runs query() with the prompt "Hi"           | the first item of the query stream |
```
The first three rows are values without a scheme: open sub-case O-3, decided by P-01 in
Q-proxyscheme-03 (questions-log Round 11, "Configuration error").
```gherkin
@mock-http
Scenario Outline: C001-TS-02087 — With <set> the error names <named>
  Given exactly these proxy variables are set: <set>
  When the developer runs query() with the prompt "Hi"
  Then the first item of the query stream is the typed configuration error (code ERR-CFG-021) naming "<named>"
  And the mock server received no request

  Examples: one variable of each name
    | set                                                     | named       |
    | NO_PROXY "*" and HTTP_PROXY "proxy.local:3128"          | HTTP_PROXY  |
    | https_proxy "proxy.local:3128" and HTTP_PROXY "ftp://b.local" | https_proxy |

  @unix
  Examples: an upper-case and a lower-case variable of one name
    | set                                                                      | named       |
    | HTTPS_PROXY "socks5://a.local:1080" and https_proxy "http://127.0.0.1:3128" | HTTPS_PROXY |
    | HTTP_PROXY "http://127.0.0.1:3128" and http_proxy "socks5://c.local:1080"   | http_proxy  |
```
The error names the first rejected variable in the order `HTTPS_PROXY`, `https_proxy`,
`HTTP_PROXY`, `http_proxy`, also one that its lower-case counterpart hides, and `NO_PROXY` does
not exempt a value from the check (C001-IF-014 §2 "Checked values").
```gherkin
@mock-http
Scenario: C001-TS-02088 — A proxy value applied through the env settings key fails the start
  Given the listed user settings source holds "env": {"HTTPS_PROXY": "proxy.local:3128"} and no proxy variable is set in the process
  When the developer runs query() with the prompt "Hi"
  Then the first item of the query stream is the typed configuration error (code ERR-CFG-021) naming "HTTPS_PROXY"
  And no Messages API request was sent to any host
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02089 — HTTPS_PROXY <value> passes the check
  Given HTTPS_PROXY is <value> and the other three proxy variables are unset
  When the developer runs query() with the prompt "Hi"
  Then the mock server received the request
  And the result message has subtype "success"

  Examples:
    | value                               |
    | "http://127.0.0.1:3128"             |
    | "HTTPS://proxy.example.test"        |
    | an http URL of proxy.local:3128 with user information and the path "/" |
    | ""                                  |
```
An empty value counts as not set and is not checked; the mock's `http` base URL does not use
`HTTPS_PROXY`, so the request reaches the mock server directly.

### C001-REQ-0240 — Fail a turn on a proxy value that a turn-start reload introduces
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a turn starts after the turn-start reload of C001-REQ-0836 has given `HTTP_PROXY`, `HTTPS_PROXY`, `http_proxy` or `https_proxy` a non-empty value that is not an absolute URL with the scheme `http` or `https`, a value without a scheme included, THE SDK SHALL fail that turn with the proxy-value configuration error of C001-IF-014 §2 that names the variable without its value, without sending a Messages API request in that turn.
- **Rationale:** Q-proxyscheme-02 (20-plan questions-log Round 6, "Same config error everywhere"): the check of C001-REQ-0239 runs at every evaluation of the shared proxy rule function, so a value that appears after the session started gives the same error instead of a retried connection failure (C001-IF-014 §7). The turn-start reload re-applies the proxy variables of the `env` settings key (C001-REQ-0836, split from C001-REQ-0834 by critic CR-31; Q-proxyreload-01, 10-spec questions-log Round 13, "Re-apply proxy vars"), so a settings file edited during a session can introduce such a value. C001-ADR-001 (point 4 and its amendment of 2026-11-29) rebuilds the model client when a turn-start reload changes the merged proxy variables. O-3 as in C001-REQ-0239 (Q-proxyscheme-03). Priority follows C001-REQ-0836, on whose reload this requirement depends.
- **Stories:** C001-US-0201
- **Priority:** Could
- **Acceptance:** C001-AC-0240.1

#### C001-AC-0240.1 — A proxy value that a turn-start reload introduces and that is not an http or https URL fails that turn with ERR-CFG-021 before its first request
```gherkin
@mock-http
Scenario Outline: C001-TS-02090 — A reload that introduces HTTP_PROXY <value> fails that turn
  Given a Client session with the "user" settings source listed, whose user settings file holds no "env" key
  And turn 1 has ended with a result of subtype "success"
  And the user settings file is then rewritten so that its "env" key sets HTTP_PROXY to <value>
  When the developer sends the user message "Next"
  Then the turn 2 result message has subtype "error_during_execution", terminal reason "turn_setup_failed" and an errors list holding "HTTP_PROXY: the value is not an http or https URL"
  And the mock server received exactly 1 request in the session, the request of turn 1
  And the stream yields no API retry message and no message of the stream contains <hidden>

  Examples:
    | value                 | hidden                       |
    | the canary proxy URL  | "s3cret" or "127.0.0.1:1080" |
    | "proxy.local:3128"    | "proxy.local"                |
```
The reload re-applies the proxy variables of the `env` settings key (C001-REQ-0834 as amended
under Q-proxyreload-01, questions-log Round 13); the second row is the O-3 case
(Q-proxyscheme-03).
```gherkin
@mock-http
Scenario: C001-TS-02091 — The session stays open and the next turn checks again
  Given a Client session whose turn 2 failed with the proxy-value configuration error (ERR-CFG-021) after a reload introduced HTTP_PROXY "proxy.local:3128"
  And the user settings file is then rewritten to hold "env": {"HTTP_PROXY": ""}
  When the developer sends the user message "Try again"
  Then the mock server received the turn 3 request
  And the turn 3 result message has subtype "success"
```

### C001-REQ-0205 — Report the credential source
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL name in the init message (C001-REQ-0119) the source of the selected credential as one of the sources listed in C001-REQ-0203.
- **Rationale:** F-03 (`apiKeySource` on the init message).
- **Parity note:** The reference's values are `ANTHROPIC_API_KEY`, `apiKeyHelper`, `/login managed key` and `none` (F-03); here the value set follows C001-REQ-0203 and has no login value.
- **Stories:** C001-US-0201
- **Priority:** Must
- **Acceptance:** C001-AC-0205.1

#### C001-AC-0205.1 — The init message names the source of the selected credential
```gherkin
@mock-http
Scenario Outline: C001-TS-02011 — Init names <source>
  Given the credential comes only from <source>
  When the developer runs query() with the prompt "Hi"
  Then the init message's credential source names <source>
  And the init message does not contain the credential value

  Examples:
    | source                    |
    | the bearer-token option   |
    | the API-key option        |
    | the key-helper option     |
    | ANTHROPIC_AUTH_TOKEN      |
    | ANTHROPIC_API_KEY         |
    | the apiKeyHelper settings key |
```

### C001-REQ-0206 — Fail the start without a credential
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF none of the sources of C001-REQ-0203 is set to a non-empty value when a query or `Client` session starts, THEN THE SDK SHALL fail the start with a typed missing-credential error without sending a Messages API request.
- **Rationale:** Constitution Principle 5; C001-AS-02. An environment variable, option or settings key set to the empty string counts as not set (C001-REQ-0203). `Error::MissingCredential`, code ERR-AUTH-001 ([errors.md](../../50-interfaces/errors.md) §1); surfaced by `Client::connect` or as the first item of a `Query` (C001-IF-001 §3).
- **Parity note:** The reference starts with `apiKeySource: none` and reports the API's authentication failure in band (F-03, F-07); here the start fails with a typed error.
- **Stories:** C001-US-0201, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0206.1

#### C001-AC-0206.1 — No credential source fails the start with the missing-credential error and sends nothing
```gherkin
@mock-http
Scenario: C001-TS-02012 — query() without any credential
  Given no credential source of C001-REQ-0203 is set
  When the developer runs query() with the prompt "Hi"
  Then the first item of the query stream is the typed missing-credential error (Error::MissingCredential, code ERR-AUTH-001)
  And the mock server received no request
```
```gherkin
@mock-http
Scenario: C001-TS-02013 — Client without any credential
  Given no credential source of C001-REQ-0203 is set
  When the developer opens a Client session with Client::connect
  Then connecting returns the typed missing-credential error (code ERR-AUTH-001)
  And the mock server received no request
```
```gherkin
@mock-http
Scenario: C001-TS-02069 — Every source set to the empty string counts as no credential
  Given the bearer-token, API-key and key-helper options and the variables ANTHROPIC_AUTH_TOKEN and ANTHROPIC_API_KEY are all set to ""
  And the listed user settings source holds "apiKeyHelper": ""
  When the developer runs query() with the prompt "Hi"
  Then the first item of the query stream is the typed missing-credential error (code ERR-AUTH-001)
  And no helper ran and the mock server received no request
```

### C001-REQ-0207 — Obtain the API key from the key helper
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the selected credential source is a key helper, THE SDK SHALL run the helper command, with the environment that the Bash tool gives its commands (C001-REQ-0515), before the session's first Messages API request and use its standard output, with leading and trailing whitespace removed, as the API key for that request and the session's later requests.
- **Rationale:** RC-34 item 4 (`apiKeyHelper`). The command runs as a local subprocess through the shell of the Bash tool (C001-CAP-05; Git Bash on Windows, Q-winshell-01; NFR-D-07). Its output is a secret (NFR-D-03). Its environment holds the effective `env` entries, so both the `env` option and the `env` settings key reach the helper (C001-IF-001 §11; critic CR-18). Only the `env` settings key also feeds the environment-derived credential sources and base URL of C001-REQ-0203 and C001-REQ-0204 (C001-REQ-0815); the `env` option does not.
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0207.1
- **Open items:** Claude Code may send the helper value in the `Authorization` header as well; C001-R-003 does not state it, so the opt-in differential oracle checks it (C001-DEC-003).

#### C001-AC-0207.1 — The trimmed helper output is the API key of the session's requests
```gherkin
@mock-http
Scenario: C001-TS-02014 — Helper output with surrounding whitespace
  Given the key-helper option "printf '  key-from-helper\n'" and a session of two requests
  When the developer runs query() with the prompt "Use the tool"
  Then the helper ran exactly once, before request 1
  And both requests carry the header "x-api-key: key-from-helper"
```
```gherkin
@mock-http
Scenario: C001-TS-02015 — The helper runs through Git Bash on Windows
  Given a Windows runner with Git for Windows' Bash and the key-helper option "echo key-win"
  When the developer runs query() with the prompt "Hi"
  Then the request carries the header "x-api-key: key-win"
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02084 — The helper receives the effective env entries from <source>
  Given no API-key option and the key-helper option "printf '%s' \"$HELPER_SECRET\""
  And the runtime process's environment holds HELPER_SECRET=from-process
  And <source> holds HELPER_SECRET=<value>
  When the developer runs query() with the prompt "Hi"
  Then the request carries the header "x-api-key: <value>"

  Examples:
    | source                                                              | value        |
    | the env option                                                      | from-option  |
    | the env key of the user settings file, with the "user" source listed | from-setting |
```
The helper runs with the environment the Bash tool gives its commands (C001-REQ-0515); whether the
`env` option also feeds the environment-derived credential sources is C001-TS-0556.
```gherkin
@oracle
Scenario: C001-TS-02016 — Headers of a helper credential compared with the reference
  Given the SDK and the oracle use the same apiKeyHelper and the same recording gateway as base URL
  When both send one request
  Then the SDK's authentication headers are compared with the oracle's
  And any Authorization header that the oracle sends is recorded as a match or as a parity note
```

### C001-REQ-0208 — Refresh the helper credential after an authentication failure
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API request authenticated with a key-helper credential receives HTTP 401 or 403, THE SDK SHALL rerun the key helper and resend the request with the new value, at most 2 times for that request, without emitting an API retry message.
- **Rationale:** RC-01 (a 401 or 403 on a key-helper credential retries quietly twice first); short-lived keys (story C001-US-0202).
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0208.1

#### C001-AC-0208.1 — A 401 or 403 reruns the helper and resends, at most twice, without retry messages
```gherkin
@mock-http
Scenario Outline: C001-TS-02017 — HTTP <status> with a helper credential is refreshed quietly
  Given a key helper that prints "key-1" on its first run and "key-2" on its second run
  And the mock server answers request 1 with HTTP <status> and request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then the helper ran 2 times and request 2 carries the header "x-api-key: key-2"
  And the stream yields no API retry system message and the result has subtype "success"

  Examples:
    | status |
    | 401    |
    | 403    |
```
```gherkin
@mock-http
Scenario: C001-TS-02018 — Refresh stops after 2 resends
  Given a key-helper credential and the mock server answers every request with HTTP 401
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 3 requests and the helper ran exactly 3 times
  And the result message has terminal reason "api_error" and HTTP status 401
```
```gherkin
@mock-http
Scenario: C001-TS-02019 — A 401 with an API-key option is not refreshed
  Given the API-key option "sk-test-0001" and the mock server answers request 1 with HTTP 401
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 1 request
  And the result message has terminal reason "api_error" and HTTP status 401
```

### C001-REQ-0209 — Warn about a slow key helper
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a key-helper run takes longer than 10 seconds, THE SDK SHALL emit a warning diagnostic (C001-REQ-0151) that names the helper by its credential source (C001-REQ-0205) and contains neither the helper command nor its output.
- **Rationale:** RC-34 item 4 (warning when the helper is slower than 10 s). Q-keyhelpertext-01 (10-spec questions-log Round 17, defect D-009): a command line can carry secrets (NFR-D-03), so the warning names the source, `option:key_helper` or `settings:apiKeyHelper` (C001-IF-003), never the command text; code ERR-DIAG-009 ([errors.md](../../50-interfaces/errors.md) §5).
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0209.1

#### C001-AC-0209.1 — A helper run over 10 seconds gives a warning without the helper output
```gherkin
@mock-http
Scenario Outline: C001-TS-02020 — Helper from <source> taking <seconds> s
  Given diagnostics are enabled and the credential comes only from <source> holding the helper command "sleep <seconds>; echo key-slow-9d1e"
  When the developer runs query() with the prompt "Hi"
  Then the diagnostics receive <warnings> warning with the code "auth.key_helper_slow" (ERR-DIAG-009)
  And <text>
  And no diagnostic record contains "key-slow-9d1e" or "sleep <seconds>"

  Examples:
    | source                        | seconds | warnings | text                                                                                     |
    | the key-helper option         | 11      | 1        | that warning's text is "key helper option:key_helper took longer than 10 s"             |
    | the key-helper option         | 9       | 0        | no diagnostic record names a key helper                                                  |
    | the apiKeyHelper settings key | 11      | 1        | that warning's text is "key helper settings:apiKeyHelper took longer than 10 s"         |
```

### C001-REQ-0210 — End the turn after repeated helper failures
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the key helper exits with a non-zero status or prints no output on 3 consecutive attempts before a turn's first model request, THEN THE SDK SHALL end the turn with a result message of subtype `error_during_execution` and terminal reason `turn_setup_failed` whose errors list reports the helper failure without the helper's output.
- **Rationale:** RC-34 item 4 (failure after three attempts); C001-REQ-0145. A helper that fails while refreshing after HTTP 401 or 403 leaves that failure in place (C001-REQ-0224).
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0210.1

#### C001-AC-0210.1 — Three failed helper attempts before the first request end the turn with turn_setup_failed
```gherkin
@mock-http
Scenario Outline: C001-TS-02021 — The helper <failure> on 3 attempts
  Given a key-helper option that <failure> and writes "helper-secret-4b7c" to standard error on every run
  When the developer runs query() with the prompt "Hi"
  Then the helper ran exactly 3 times and the mock server received no request
  And the result message has subtype "error_during_execution", terminal reason "turn_setup_failed" and an errors list reporting the helper failure
  And no message of the stream contains "helper-secret-4b7c"

  Examples:
    | failure                    |
    | exits with status 1        |
    | prints no output and exits with status 0 |
```
```gherkin
@mock-http
Scenario: C001-TS-02022 — Two failures followed by a success
  Given a key helper that exits with status 1 on runs 1 and 2 and prints "key-3" on run 3
  When the developer runs query() with the prompt "Hi"
  Then request 1 carries the header "x-api-key: key-3"
  And the result message has subtype "success"
```

### C001-REQ-0242 — Keep key-helper runs off the console of the runtime process on Windows
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE the runtime runs on Windows, THE SDK SHALL start each run of the key helper so that no process of the run's process tree is attached to the console of the runtime process.
- **Rationale:** Q-winconsole-01 (10-spec questions-log Round 53, "All three"): the rule that C001-REQ-0532 sets for Bash commands holds for every Git Bash start of the runtime, against defect D-057, the outside cause of defect D-052. The key helper runs through the shell of the Bash tool, Git Bash on Windows (C001-REQ-0207), so a run attached to that console can take a key typed while it runs. Every run is concerned: the first run of C001-REQ-0207, the reruns after HTTP 401 or 403 of C001-REQ-0208 and the attempts of C001-REQ-0210. Unchanged: the helper's environment (C001-REQ-0207), its standard output taken as the API key, and the slow-helper warning (C001-REQ-0209). A runtime process without a console meets the rule as it is, and a process of the run that attaches itself to that console through the Windows console API is outside the rule, as for C001-REQ-0532. A helper program that prompts at the console itself, for example a password prompt that reads `CONIN$`, then waits on a console that receives no input until an interrupt or cancel ends the run (C001-REQ-0243; C001-IF-012 §9 "Console on Windows", item 5). The mechanism is shared with C001-REQ-0532 and fixed in 20-plan (C001-IF-012 §9, C001-COMP-016). Priority follows C001-REQ-0207, on whose helper runs this requirement depends.
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0242.1

#### C001-AC-0242.1 — On Windows, no process of any key-helper run is attached to the console of the runtime process, and the helper's output still gives the key
```gherkin
@mock-http @windows-gitbash
Scenario Outline: C001-TS-02100 — No process of a key-helper run joins the runtime's console: <run>
  Given the runtime process has a console
  And the env option sets OXI_LOG to a fresh file path in Git Bash drive form without spaces
  And no API-key option and the key-helper option "$OXI_PROBE 1500 >> $OXI_LOG; <tail>"
  And <server>
  When the developer runs query() with the prompt "Hi"
  Then the helper ran exactly <n> times and the file at OXI_LOG holds <n> probe lines, none of whose console lists holds the runtime process's ID
  And the runtime's console list, read while each probe waits, holds no process of that run's tree
  And <outcome>

  Examples:
    | run                                    | tail           | server                                                                                     | n | outcome                                                                                                   |
    | the first run (C001-REQ-0207)          | printf key-win | the mock server answers request 1 with a successful response                               | 1 | request 1 carries the header "x-api-key: key-win"                                                         |
    | a rerun after HTTP 401 (C001-REQ-0208) | printf key-win | the mock server answers request 1 with HTTP 401 and request 2 with a successful response   | 2 | request 2 carries the header "x-api-key: key-win" and the result message has subtype "success"           |
    | three failed attempts (C001-REQ-0210)  | exit 1         | the mock server answers every request with a successful response                           | 3 | the mock server received no request and the result message has terminal reason "turn_setup_failed"        |
```
The probe writes its line to the file, so the helper's standard output holds only the key (row 1
and 2) or nothing (row 3), as C001-REQ-0207 and C001-REQ-0210 read it. The race that D-057 names
is not scripted; its evidence is the 20-plan count of Q-winconsole-02 (C001-AC-0532.1 note).

### C001-REQ-0243 — End a key-helper run on interrupt or cancel
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer interrupts a turn of a `Client` session, or cancels a query or a `Client` session, while a key-helper run of that turn is in progress, THE SDK SHALL terminate every process of the run's process tree before it ends the turn, ending an interrupted turn with a result message of subtype `error_during_execution` and terminal reason `turn_setup_failed` when the run started before the turn's first model request, or `aborted_streaming` when the run is a rerun of C001-REQ-0208.
- **Rationale:** Q-helperinterrupt-01 (10-spec questions-log Round 54, "Interrupt ends it"; critic CR-142). On Windows a helper program that reads the console itself waits on a console that receives no input (C001-REQ-0242; C001-IF-012 §9 "Console on Windows", item 5), and a key-helper run has no time limit (Q-helpertimeout-01; C001-REQ-0209 only warns), so an interrupt or cancel is what ends such a run; the rule holds on every platform. Every run is concerned: the first run of C001-REQ-0207, the attempts of C001-REQ-0210 and the reruns of C001-REQ-0208. The tree stops as the tree of a Bash command does (C001-REQ-0518; C001-IF-012 §9 "Process tree"). Before the turn's first model request the interrupt ends the turn's setup: no model request is sent, no further attempt of C001-REQ-0210 follows, and the turn's user message is added neither to the history nor to the transcript, as for every `turn_setup_failed` turn (C001-REQ-0145; [state-machines.md](../../40-domain/state-machines.md) §1). A rerun of C001-REQ-0208 belongs to the model request in progress, which C001-REQ-0208 resends, so the turn is still in state `Requesting`; no tool call runs, so of the two terminal reasons that an interrupt of C001-REQ-0137 gives (C001-IF-001 §14) `aborted_streaming` applies. A cancel emits no result message and ends the stream with the cancellation error (C001-REQ-0140). The latency bound of C001-NFR-002 covers Bash commands only. Priority follows C001-REQ-0207, on whose helper runs this requirement depends.
- **Stories:** C001-US-0202
- **Priority:** Should
- **Acceptance:** C001-AC-0243.1

#### C001-AC-0243.1 — An interrupt or cancel during a key-helper run terminates the run's process tree before the turn ends; an interrupted turn ends with turn_setup_failed before the first request and with aborted_streaming during a rerun, and a cancel ends the stream with the cancellation error
```gherkin
@mock-http
Scenario Outline: C001-TS-02101 — An interrupt during a key-helper run before the first request ends the turn's setup: <case>
  Given a Client session with no API-key option and a key helper that <helper>
  And the mock server answers every request with a successful response
  And the developer has sent the user message "Hi" and run <n> of the helper has started its sleep
  And the test has recorded the operating-system process IDs of run <n>'s shell and its child processes
  When the developer interrupts the turn
  Then none of the recorded processes exists when the turn's result message is yielded
  And the result message has subtype "error_during_execution" and terminal reason "turn_setup_failed"
  And the helper ran exactly <n> times and the mock server received no request

  Examples:
    | case                                                              | helper                                                                    | n |
    | the first run waits                                               | runs "sleep 60; printf key-a"                                             | 1 |
    | the second attempt waits after a failed first one (C001-REQ-0210) | exits with status 1 on run 1 and runs "sleep 60; printf key-a" on run 2   | 2 |
    | the run ignores termination requests                              | runs "trap '' TERM HUP INT; nohup sleep 60 & sleep 60; printf key-a"      | 1 |
```

```gherkin
@mock-http
Scenario Outline: C001-TS-02102 — An interrupt during the key-helper rerun after HTTP <status> ends the turn with aborted_streaming
  Given a Client session with no API-key option and a key helper that prints "key-1" on run 1 and runs "sleep 60; printf key-2" on later runs
  And the mock server answers request 1 with HTTP <status> and every later request with a successful response
  And the developer has sent the user message "Hi" and run 2 of the helper has started its sleep
  And the test has recorded the operating-system process IDs of run 2's shell and its child processes
  When the developer interrupts the turn
  Then none of the recorded processes exists when the turn's result message is yielded
  And the result message has subtype "error_during_execution" and terminal reason "aborted_streaming"
  And the helper ran exactly 2 times and the mock server received exactly 1 request

  Examples:
    | status |
    | 401    |
    | 403    |
```

```gherkin
@mock-http
Scenario Outline: C001-TS-02103 — A cancel during a key-helper run ends the stream with the cancellation error: <case>
  Given no API-key option and a key helper that <helper>
  And the mock server answers request 1 with <answer> and every later request with a successful response
  And <start>, and run <n> of the helper has started its sleep
  And the test has recorded the operating-system process IDs of run <n>'s shell and its child processes
  When the developer cancels <target>
  Then none of the recorded processes exists when the stream yields the cancellation error
  And the last item of the stream is the typed cancellation error (Error::Cancelled) and the stream holds no result message
  And the helper ran exactly <n> times and the mock server received <requests>

  Examples:
    | case                                             | helper                                                                     | answer                | start                                                  | n | target      | requests          |
    | a query during the first run                     | runs "sleep 60; printf key-a" on every run                                 | a successful response | the developer has run query() with the prompt "Hi"     | 1 | the query   | no request        |
    | a Client session during the rerun after HTTP 401 | prints "key-1" on run 1 and runs "sleep 60; printf key-2" on later runs    | HTTP 401              | a Client session has sent the user message "Hi"        | 2 | the session | exactly 1 request |
```
"Run n has started its sleep" means that the test has seen the sleep process of that run. The
scenarios are not tagged: the rule holds on every platform, and on Windows the helper runs in Git
Bash (C001-REQ-0207). The 60 s sleep stands for a helper that waits on its console with no input
on Windows (C001-REQ-0242), which is not scripted. Row 3 of TS-02101 is the case of C001-TS-0535
for a helper run.

### C001-REQ-0211 — Resolve model aliases through the model table
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL send as the model of each Messages API request the model ID that the release's model table maps the configured value to, or the configured value unchanged when the table does not list it as an alias.
- **Rationale:** F-09 (`model`, alias or full ID); RC-06 (aliases resolve per provider and move between releases); RK-10 (capability table keyed by model ID). A gateway model ID passes through unchanged.
- **Stories:** C001-US-0203
- **Priority:** Must
- **Acceptance:** C001-AC-0211.1

#### C001-AC-0211.1 — Aliases map to the table's model ID; other values pass unchanged
```gherkin
@mock-http
Scenario: C001-TS-02023 — Every alias of the model table resolves
  Given the release's model table
  When the developer runs one query() per alias of the table with that alias as the model
  Then each request's model field equals the model ID that the table maps the alias to
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02024 — Non-alias value "<value>" passes unchanged
  Given the model option "<value>"
  When the developer runs query() with the prompt "Hi"
  Then the request's model field is "<value>"

  Examples:
    | value                        |
    | a full model ID of the table |
    | my-gateway/model-x           |
```

### C001-REQ-0212 — Use the release's default model
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets no model, THE SDK SHALL use the default model that the release's model table names.
- **Rationale:** RC-06; the default moves with model releases like the aliases (RK-10).
- **Stories:** C001-US-0203
- **Priority:** Must
- **Acceptance:** C001-AC-0212.1

#### C001-AC-0212.1 — Without a model the table's default model is used
```gherkin
@mock-http
Scenario: C001-TS-02025 — No model set
  Given no model option is set
  When the developer runs query() with the prompt "Hi"
  Then the request's model field equals the default model ID named by the release's model table
  And the init message reports that model ID
```

### C001-REQ-0213 — Validate fallback models
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a fallback model equals the model in use or another fallback model after alias resolution, THEN THE SDK SHALL reject the options with a typed configuration error that names that fallback model.
- **Rationale:** F-09 (a fallback equal to the model is rejected).
- **Parity note:** The reference takes a comma-separated chain in one string (F-09); here the fallback models are an ordered list.
- **Stories:** C001-US-0203, C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0213.1

#### C001-AC-0213.1 — A fallback equal to the model or to another fallback after alias resolution is rejected
```gherkin
Scenario Outline: C001-TS-02026 — Model <model> with fallbacks <fallbacks>
  Given an options builder with valid settings otherwise
  When the developer builds the options with the model <model> and the fallback list <fallbacks>
  Then building returns the typed configuration error naming "<named>"

  Examples:
    | model                     | fallbacks                                   | named                    |
    | "model-a"                 | ["model-a"]                                 | model-a                  |
    | an alias A of the table   | [the full model ID that A maps to]          | that full model ID       |
    | "model-a"                 | ["model-b", "model-b"]                      | model-b                  |
```
```gherkin
Scenario: C001-TS-02027 — Distinct fallbacks are accepted
  Given an options builder with valid settings otherwise
  When the developer builds the options with the model "model-a" and the fallback list ["model-b", "model-c"]
  Then building succeeds
```

### C001-REQ-0214 — Fall back after a refusal
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with stop reason `refusal` and an untried fallback model remains, THE SDK SHALL resend the request to the next untried fallback model and send the session's later model requests to that model.
- **Rationale:** RC-02 (a refusal can be retried on a fallback model); RC-06 (the session stays on the fallback model). With no fallback left, C001-REQ-0109 applies.
- **Parity note:** The reference reports the switch with a `model_refusal_fallback` message (F-32 part outside the slice); here the switch shows in the per-model usage (C001-REQ-0231).
- **Stories:** C001-US-0203
- **Priority:** Must
- **Acceptance:** C001-AC-0214.1
- **Open items:** Assistant messages already emitted for the refused response stay in the stream; the reference's `supersedes` field (F-06) is not in the slice.

#### C001-AC-0214.1 — A refusal moves the request and the rest of the session to the next untried fallback
```gherkin
@mock-model
Scenario: C001-TS-02028 — Refusal on the primary model
  Given the model "model-a" with the fallback list ["model-b", "model-c"] in a Client session
  And response 1 is a refusal and response 2 is text "Ok" with stop reason "end_turn"
  When the developer sends the user message "Task"
  Then request 2 names "model-b" and holds the same messages as request 1
  And the next turn's request names "model-b" and the result's per-model usage lists "model-a" and "model-b"
```
```gherkin
@mock-model
Scenario: C001-TS-02029 — Successive refusals walk the fallback list
  Given the model "model-a" with the fallback list ["model-b", "model-c"]
  And responses 1, 2 and 3 are refusals
  When the developer runs query() with the prompt "Task"
  Then requests 1, 2 and 3 name "model-a", "model-b" and "model-c"
  And the result message has stop reason "refusal"
```

### C001-REQ-0215 — Fall back after persistent overload
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API request fails with HTTP 529 after its last retry and an untried fallback model remains, THE SDK SHALL resend the request to the next untried fallback model and send the session's later model requests to that model.
- **Rationale:** Story C001-US-0203 (a run continues when the primary model is unavailable); retries come first (C001-REQ-0221).
- **Stories:** C001-US-0203, C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0215.1

#### C001-AC-0215.1 — HTTP 529 after the last retry moves the request to the next untried fallback
```gherkin
@mock-http
Scenario: C001-TS-02030 — Persistent 529 on the primary model
  Given a maximum of 2 retries, the model "model-a" and the fallback list ["model-b"]
  And the mock server answers every request for "model-a" with HTTP 529 and the request for "model-b" with a successful response
  When the developer runs query() with the prompt "Task"
  Then requests 1 to 3 name "model-a" and request 4 names "model-b"
  And the stream yields 2 API retry messages and a result with subtype "success"
```
```gherkin
@mock-http
Scenario: C001-TS-02031 — Persistent 503 does not trigger a fallback
  Given a maximum of 2 retries, the model "model-a" and the fallback list ["model-b"]
  And the mock server answers every request with HTTP 503
  When the developer runs query() with the prompt "Task"
  Then no request names "model-b"
  And the result message has terminal reason "api_error" and HTTP status 503
```
```gherkin
@mock-http
Scenario: C001-TS-02032 — Persistent 529 without a fallback
  Given a maximum of 2 retries and no fallback model
  And the mock server answers every request with HTTP 529
  When the developer runs query() with the prompt "Task"
  Then the mock server received exactly 3 requests
  And the result message has terminal reason "api_error" and HTTP status 529
```

### C001-REQ-0216 — Send the configured thinking mode
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets a thinking mode, THE SDK SHALL send that mode in each Messages API request: adaptive, enabled with the configured token budget, or disabled.
- **Rationale:** F-32 kept for thinking (C001-DEC-005). Thinking content reaches the developer as assistant messages (C001-REQ-0121) and thinking deltas (C001-REQ-0123). Option `Thinking` (C001-IF-001 §4); wire form `thinking` (C001-IF-014 §3).
- **Parity note:** The thinking `display` setting of F-32 (`summarized`, `omitted`) is not carried in CHG-001 (C001-IF-001 §4); adding it later is additive (constitution Principle 6).
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0216.1

#### C001-AC-0216.1 — The configured thinking mode is sent in each request
```gherkin
@mock-http
Scenario Outline: C001-TS-02033 — Thinking mode <mode>
  Given a model that the model table marks as offering every thinking mode and the thinking option <mode>
  When the developer runs a two-request query()
  Then both requests carry the thinking parameter <parameter>
  And no thinking parameter carries a "display" field

  Examples:
    | mode                       | parameter                                   |
    | adaptive                   | {"type": "adaptive"}                        |
    | enabled with budget 8000   | {"type": "enabled", "budget_tokens": 8000}  |
    | disabled                   | {"type": "disabled"}                        |
```

### C001-REQ-0238 — Reject a thinking budget below 1024 tokens
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets the enabled thinking mode with a token budget below 1024 tokens, THEN THE SDK SHALL reject the options with a typed configuration error that names the thinking budget.
- **Rationale:** The Messages API refuses an extended-thinking `budget_tokens` below 1024; checking the option moves that failure before the first model request (constitution Principle 5; story C001-US-0110). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-019 ([errors.md](../../50-interfaces/errors.md) §1); wire form C001-IF-014 §3. The check does not depend on the model, so it applies also where C001-REQ-0219 would leave the parameter out. A budget at or above the request's `max_tokens` (C001-IF-014 §3) depends on the model and is left to the API, whose refusal C001-REQ-0224 reports.
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0238.1

#### C001-AC-0238.1 — An enabled thinking mode with a budget below 1024 tokens is a typed configuration error naming the thinking budget
```gherkin
@mock-http
Scenario Outline: C001-TS-02081 — Thinking budget <budget>
  Given an options builder with valid settings otherwise and the model <model>
  When the developer builds the options with the thinking option enabled with budget <budget>
  Then <outcome>

  Examples:
    | model                                                     | budget | outcome                                                                       |
    | a model that the model table marks as offering thinking   | 1023   | building returns the typed configuration error (code ERR-CFG-019) naming the thinking budget |
    | a model that the model table marks as offering thinking   | 0      | building returns the typed configuration error (code ERR-CFG-019) naming the thinking budget |
    | a model that the model table marks as not supporting thinking | 512 | building returns the typed configuration error (code ERR-CFG-019) naming the thinking budget |
    | a model that the model table marks as offering thinking   | 1024   | building succeeds                                                             |
```
```gherkin
@mock-http
Scenario: C001-TS-02082 — A rejected budget is not sent to the API
  Given an options builder with the thinking option enabled with budget 100 and valid settings otherwise
  When the developer builds the options and, on the error, builds again with budget 2048 and runs query() with the prompt "Hi"
  Then the first build returns the typed configuration error (code ERR-CFG-019)
  And the mock server received exactly 1 request, whose thinking parameter is {"type": "enabled", "budget_tokens": 2048}
```

### C001-REQ-0217 — Default to adaptive thinking where the model offers it
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets no thinking mode, THE SDK SHALL request adaptive thinking for a model that the model table marks as offering it, and send no thinking parameter for any other model.
- **Rationale:** F-32 (adaptive is the default on models that offer it); RC-06 (feature detection by model ID).
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0217.1

#### C001-AC-0217.1 — Without a thinking option adaptive is requested only where the table offers it
```gherkin
@mock-http
Scenario Outline: C001-TS-02034 — No thinking option with <model>
  Given no thinking option and the model <model>
  When the developer runs query() with the prompt "Hi"
  Then the request carries <outcome>

  Examples:
    | model                                              | outcome                                |
    | a model the table marks as offering adaptive       | the thinking parameter {"type": "adaptive"} |
    | a model the table lists without adaptive thinking  | no thinking parameter                  |
    | "my-gateway/model-x", absent from the table        | no thinking parameter                  |
```

### C001-REQ-0218 — Send the configured effort level
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets an effort level (`low`, `medium`, `high`, `xhigh` or `max`), THE SDK SHALL send that level in each Messages API request.
- **Rationale:** F-32 (`effort`) kept (C001-DEC-005).
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0218.1

#### C001-AC-0218.1 — The configured effort level is sent in each request
```gherkin
@mock-http
Scenario Outline: C001-TS-02035 — Effort <level>
  Given a model that the model table marks as offering every effort level and the effort option "<level>"
  When the developer runs a two-request query()
  Then both requests carry the effort level "<level>"

  Examples:
    | level  |
    | low    |
    | medium |
    | high   |
    | xhigh  |
    | max    |
```

### C001-REQ-0219 — Leave out unsupported thinking or effort
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the model table marks the configured thinking mode or effort level as unsupported by the model in use, the disabled thinking mode counting as unsupported where the table records that the model rejects it, or that the model accepts it only up to effort level `high` and the request carries the effort level `xhigh` or `max`, THEN THE SDK SHALL leave that parameter out of the request and emit a warning diagnostic that names it.
- **Rationale:** Story C001-US-0204 leaves the response to an unsupported combination to requirements; RC-06. For a model ID absent from the model table the SDK sends the configured parameters unchanged, so a gateway model works without a table entry. The per-model rule for disabled thinking (accepted, rejected, or accepted only up to effort level `high`) is a field of the model table: Q-modeltable-01 (10-spec questions-log Round 18, defect D-002; C001-IF-015). An effort level that this requirement leaves out is not carried by the request, so it does not count against disabled thinking.
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0219.1

#### C001-AC-0219.1 — A parameter the table marks unsupported is left out with a warning naming it
```gherkin
@mock-http
Scenario Outline: C001-TS-02036 — Unsupported <parameter>
  Given diagnostics are enabled and a model that the model table marks as not supporting <setting>
  When the developer runs query() with <setting> configured
  Then the request carries no <parameter> parameter
  And the diagnostics receive a warning naming <parameter>

  Examples:
    | setting                 | parameter |
    | the effort level "max"  | effort    |
    | adaptive thinking       | thinking  |
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02095 — Disabled thinking on a model whose table entry says <rule>, effort <effort>
  Given diagnostics are enabled, the thinking mode disabled, the effort option "<effort>" and a model whose model-table entry offers every effort level and has thinking.disabled <rule>
  When the developer runs query() with the prompt "Hi"
  Then the request carries <thinking>
  And the request carries the effort level "<effort>"
  And the diagnostics receive <warnings> warning with the code "model.unsupported_parameter" (ERR-DIAG-010) naming the thinking parameter

  Examples:
    | rule                 | effort | thinking                                  | warnings |
    | "accepted"           | max    | the thinking parameter {"type": "disabled"} | 0        |
    | absent               | max    | the thinking parameter {"type": "disabled"} | 0        |
    | "rejected"           | low    | no thinking parameter                     | 1        |
    | "up_to_effort_high"  | high   | the thinking parameter {"type": "disabled"} | 0        |
    | "up_to_effort_high"  | xhigh  | no thinking parameter                     | 1        |
    | "up_to_effort_high"  | max    | no thinking parameter                     | 1        |
```
```gherkin
@unit
Scenario: C001-TS-02096 — An effort level left out does not count against disabled thinking
  Given a model table valid against C001-IF-015 that the test builds in place of the release table, whose entry for the model in use has thinking.disabled "up_to_effort_high" and the effort levels ["low", "medium", "high"]
  And the thinking mode disabled and the effort option "max"
  When the test calls the request assembly function of C001-COMP-002 for that model with that table
  Then the assembled request carries no effort parameter
  And the assembled request carries the thinking parameter {"type": "disabled"}
  And request assembly returns one left-out parameter with the code "model.unsupported_parameter" naming the effort parameter, and none naming the thinking parameter
```
Below the system boundary (critic CR-58): an end-to-end run cannot reach this case, because no
model of the release table has this entry and `query()` takes no other table (D-015,
Q-ts02096level-01). The left-out parameter in the last step is the entry that request assembly
returns, not the warning diagnostic of C001-REQ-0219; the emission of a left-out parameter as a
warning diagnostic is shown at the boundary by TS-02036 and TS-02095. A refactoring that keeps the
outcome may rename the function TS-02096 names.
```gherkin
@mock-http
Scenario: C001-TS-02037 — A model absent from the table gets the parameters unchanged
  Given diagnostics are enabled, the model "my-gateway/model-x" absent from the table, the effort "high" and the thinking mode adaptive
  When the developer runs query() with the prompt "Hi"
  Then the request carries the effort level "high" and the thinking parameter {"type": "adaptive"}
  And the diagnostics receive no warning about effort or thinking
```

### C001-REQ-0220 — Return thinking blocks unchanged within a turn
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** state-driven
- **Statement:** WHILE a turn continues after tool calls, THE SDK SHALL send the thinking and redacted-thinking blocks of the turn's earlier model responses back to the model unchanged, signatures included.
- **Rationale:** Messages API rule for extended thinking with tool use ("preserving thinking blocks"), recorded in C001-IF-014 §3 and re-checked at the opt-in oracle run (C001-DEC-003); RC-06.
- **Stories:** C001-US-0204
- **Priority:** Should
- **Acceptance:** C001-AC-0220.1

#### C001-AC-0220.1 — Thinking blocks of earlier responses of the turn are sent back byte-identical
```gherkin
@mock-model
Scenario: C001-TS-02038 — Thinking block with signature after a tool round
  Given response 1 holds a thinking block with text "I should echo" and signature "sig-abc" followed by a tool call
  And response 2 is text "Done" with stop reason "end_turn"
  When the developer runs query() with the prompt "Echo"
  Then the assistant message in request 2 holds the thinking block with text "I should echo" and signature "sig-abc" byte-identical, before the tool call
```
```gherkin
@mock-model
Scenario: C001-TS-02039 — Thinking blocks of two rounds are both returned
  Given responses 1 and 2 each hold a thinking block with a distinct signature and a tool call, and response 3 is text "Done"
  When the developer runs query() with the prompt "Echo twice"
  Then request 3 holds both thinking blocks byte-identical in their original assistant messages
```
```gherkin
@oracle
Scenario: C001-TS-02070 — The real API accepts the returned thinking blocks
  Given the SDK runs against the real Messages API with a model that the model table marks as offering thinking, thinking enabled with budget 2048 and the custom tool "echo"
  When the developer runs query() with a prompt that makes the model think and then call "echo"
  Then the request after the tool round is answered with HTTP 200, not with an "invalid_request_error" about thinking blocks
  And the outcome is recorded as a match or as a parity note against the oracle's run of the same prompt
```

### C001-REQ-0221 — Retry transient Messages API failures
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API request fails with HTTP 429, an HTTP status from 500 to 599, a retryable stream error event (C001-IF-014 §7), a connection failure or no response headers within the header timeout, before the SDK has emitted an assistant message of that response, THE SDK SHALL resend the request, up to the maximum number of retries (C001-REQ-0223), after an exponential-backoff delay (C001-IF-001 §4) of at least the duration of the response's `retry-after` header when that header holds a number of seconds or an HTTP date, that duration counting as at most 60 s.
- **Rationale:** RC-01 (rate limit, overload, server error and a missing-headers timeout are retry causes; streaming over server-sent events). HTTP 529 is the overload status. The 60 s ceiling keeps a server-supplied value from stalling an unattended run while never retrying earlier than 60 s when the server asks for longer; a `retry-after` value in another form is ignored (Q-retryafter-01, confirmed by P-01, Q-assumptions-01, 10-spec Round 12). Classification: C001-IF-014 §7, [errors.md](../../50-interfaces/errors.md) §3; component C001-COMP-002.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0221.1

#### C001-AC-0221.1 — Transient failures before any assistant message are retried with backoff and retry-after
```gherkin
@mock-http
Scenario Outline: C001-TS-02040 — <failure> is retried
  Given the mock server answers request 1 with <failure> and request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 2 requests with identical JSON bodies
  And the result message has subtype "success"

  Examples:
    | failure                                         |
    | HTTP 429                                        |
    | HTTP 500                                        |
    | HTTP 529                                        |
    | a connection reset before the status line       |
    | no response headers within the 60 s header timeout |
    | HTTP 200 whose event stream holds message_start and then an error event of type "overloaded_error" |
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02041 — retry-after "<value>" sets the delay floor
  Given the mock server answers request 1 with HTTP 429 and the header "retry-after: <value>", and request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then request 2 was sent <timing> of test-clock time after response 1

  Examples:
    | value                                                    | timing                              |
    | 3                                                        | at least 3 s                        |
    | an HTTP date 5 s after the response's Date header        | at least 5 s                        |
    | 60                                                       | at least 60 s                       |
    | 120                                                      | at least 60 s and at most 75 s      |
    | soon                                                     | from 1000 ms                        |
```
```gherkin
@mock-http
Scenario: C001-TS-02042 — A non-retryable status is not retried
  Given the mock server answers request 1 with HTTP 400 and the error type "invalid_request_error"
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 1 request and the stream yields no API retry message
```
```gherkin
@mock-http
Scenario: C001-TS-02043 — Headers arriving just inside the timeout are not retried
  Given the mock server sends the response headers of request 1 after 59 s
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 1 request
```

### C001-REQ-0222 — Report each retry
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the SDK schedules a retry of a Messages API request, THE SDK SHALL emit a system message of subtype API retry carrying the attempt number, the maximum number of retries, the delay in milliseconds, the HTTP status when there is one, and the error category.
- **Rationale:** RC-01 (retry event with attempt, `max_retries`, `retry_delay_ms`, `error_status` and error category); F-06 (`SDKAPIRetryMessage`); categories from the F-07 set of assistant-message errors.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0222.1

#### C001-AC-0222.1 — Each scheduled retry emits an API retry message with attempt, maximum, delay, status and category
```gherkin
@mock-http
Scenario: C001-TS-02044 — One retry after HTTP 529
  Given the default retry policy and the mock server answers request 1 with HTTP 529 and request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then the stream yields exactly one system message of subtype API retry before the assistant message "Ok"
  And it carries attempt 1, maximum retries 10, a delay from 1000 ms, HTTP status 529 and the error category that 50-interfaces/errors.md maps HTTP 529 to
```
```gherkin
@mock-http
Scenario: C001-TS-02045 — A connection failure retry has no HTTP status
  Given the mock server resets the connection of request 1 and answers request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then the API retry message carries attempt 1 and no HTTP status
```

### C001-REQ-0223 — Apply the retry policy
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL apply the maximum number of retries, the initial and maximum backoff delays and the header timeout that the developer sets, and otherwise the defaults of 10 retries, an initial backoff delay of 1 s that doubles with each retry, a maximum backoff delay of 32 s and a header timeout of 60 s, the backoff before a retry being the doubled delay increased by a random jitter of up to 25 % and then limited to the maximum backoff delay, so that the jitter never takes the backoff above that maximum.
- **Rationale:** Story C001-US-0205; RC-01 describes the retry behaviour but gives no values; the defaults are the long-run defaults of Q-retry-01 (questions-log Round 5), chosen for unattended runs before a fallback model applies (C001-REQ-0215). Option `RetryPolicy` and the delay formula with jitter: C001-IF-001 §4, which caps the delay after jitter. With the defaults the backoff therefore never exceeds 32 s, and equals 32 s once the doubled delay reaches the maximum (critic CR-9). Only a `retry-after` header can make the delay longer than the maximum backoff (C001-REQ-0221); inconsistent values are rejected by C001-REQ-0235.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0223.1

#### C001-AC-0223.1 — The developer's retry settings apply, otherwise the decided defaults
```gherkin
@mock-http
Scenario: C001-TS-02046 — Default policy under persistent overload
  Given no retry setting and no fallback model, and the mock server answers every request with HTTP 529
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 11 requests
  And the 10 API retry messages report maximum retries 10 and delays from 1000, 2000, 4000, 8000, 16000, 32000, 32000, 32000, 32000 and 32000 ms in that order
```
```gherkin
@mock-http
Scenario: C001-TS-02047 — Default header timeout of 60 s
  Given no retry setting and the mock server sends no response headers for request 1 during 61 s, then answers request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then request 2 was sent after 60 s of test-clock time plus the first backoff delay
```
```gherkin
@mock-http
Scenario: C001-TS-02048 — Developer-set policy
  Given the retry settings: maximum retries 3, initial backoff 200 ms, maximum backoff 500 ms, header timeout 5 s
  And the mock server answers every request with HTTP 500
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 4 requests
  And the API retry messages report maximum retries 3 and delays from 200, 400 and 500 ms in that order
```
```gherkin
@mock-http
Scenario: C001-TS-02071 — A maximum of 0 retries turns retries off
  Given the retry settings: maximum retries 0, initial backoff 1 s, maximum backoff 32 s, header timeout 60 s
  And the mock server answers every request with HTTP 529
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 1 request and the stream yields no API retry message
  And the result message has terminal reason "api_error" and HTTP status 529
```
```gherkin
@mock-http
Scenario: C001-TS-02083 — Jitter never takes the delay above the 32 s maximum
  Given no retry setting and no fallback model, and the mock server answers every request with HTTP 529
  When the developer runs query() with the prompt "Hi" 50 times
  Then in every run, no retry delay exceeds 32000 ms of test-clock time
  And in every run, each of the retry delays 6 to 10 is exactly 32000 ms
  And in every run, retry delay 5 is at least 16000 ms and at most 20000 ms
  And over the 50 runs at least one of the retry delays 1 to 5 exceeds its doubled base of 1000, 2000, 4000, 8000 or 16000 ms
```

### C001-REQ-0224 — Report a failed request in an assistant message
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Messages API request fails with a non-retryable error, with response data that the SDK cannot parse, or after its last retry, and no fallback model applies (C001-REQ-0215), THEN THE SDK SHALL emit an assistant message whose error field holds the failure's error category.
- **Rationale:** F-07 (`SDKAssistantMessageError`); F-14 (in-band failure channel). Mapping from API error type and HTTP status to category: [errors.md](../../50-interfaces/errors.md) §3 (`AssistantErrorCategory`, C001-IF-002).
- **Parity note:** The categories `oauth_org_not_allowed` and `cloud_credential_error` are not produced (C001-NG-03; RC-35 later).
- **Stories:** C001-US-0205, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0224.1

#### C001-AC-0224.1 — A final request failure emits an assistant message with the error category
```gherkin
@mock-http
Scenario Outline: C001-TS-02049 — <failure> yields an assistant error message
  Given a maximum of 1 retry, no fallback model and the mock server answers with <failure>
  When the developer runs query() with the prompt "Hi"
  Then the stream yields an assistant message whose error field holds the category that 50-interfaces/errors.md maps <failure> to
  And the mock server received <requests> requests

  Examples:
    | failure                                                       | requests |
    | HTTP 400 with error type "invalid_request_error"              | 1        |
    | HTTP 401 for an API-key option                                | 1        |
    | HTTP 200 whose event stream holds the line "data: {not json"  | 1        |
    | HTTP 529 on every request                                     | 2        |
```

### C001-REQ-0225 — End the turn after a failed request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Messages API failure of C001-REQ-0224 ends a turn, THE SDK SHALL end it with a result message of subtype `success`, `is_error` true, terminal reason `api_error`, a result text that describes the failure, and the HTTP status of the failed response when that status is 400 or above, the HTTP status being absent otherwise.
- **Rationale:** F-07 (the `success` shape carries `api_error_status`; `success` does not imply an answer); C001-REQ-0131. A connection failure, a header timeout, response data the SDK cannot parse (also under HTTP 200) and an error event inside a 200 response stream have no error status to report; the error category of the assistant message ([errors.md](../../50-interfaces/errors.md) §3) names them. Field `api_error_status` is optional (C001-IF-002 §5).
- **Stories:** C001-US-0205, C001-US-0106
- **Priority:** Must
- **Acceptance:** C001-AC-0225.1

#### C001-AC-0225.1 — A final request failure ends the turn with success, is_error, api_error, a failure text and the HTTP status
```gherkin
@mock-http
Scenario: C001-TS-02050 — HTTP 400 ends the turn
  Given the mock server answers request 1 with HTTP 400 and the error message "max_tokens: 999999 > 64000"
  When the developer runs query() with the prompt "Hi"
  Then the result message has subtype "success", is_error true, terminal reason "api_error" and HTTP status 400
  And its result text contains "max_tokens: 999999 > 64000"
```
```gherkin
@mock-http
Scenario Outline: C001-TS-02072 — A failure without an error status leaves the HTTP status absent
  Given a maximum of 0 retries, no fallback model and the mock server answers request 1 with <failure>
  When the developer runs query() with the prompt "Hi"
  Then the result message has subtype "success", is_error true and terminal reason "api_error"
  And its result text describes the failure and it carries no HTTP status

  Examples:
    | failure                                                                       |
    | a connection reset before the status line                                     |
    | no response headers within the 60 s header timeout                            |
    | HTTP 200 whose event stream holds the line "data: {not json"                  |
    | HTTP 200 whose event stream holds message_start and then an error event of type "invalid_request_error" |
```
```gherkin
@mock-http
Scenario: C001-TS-02051 — A Client session goes on after an API failure
  Given a Client session whose turn 1 ended with terminal reason "api_error" after HTTP 400
  And the mock server answers the next request with a successful response
  When the developer sends the user message "Try again"
  Then the turn 2 result message has subtype "success" and is_error false
```

### C001-REQ-0226 — Do not retry after content was emitted
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Messages API response fails after the SDK has emitted an assistant message of that response, THEN THE SDK SHALL NOT resend the request.
- **Rationale:** Emitted messages cannot be withdrawn, and the reference's `supersedes` mechanism (F-06) is not in the slice; C001-REQ-0224 and C001-REQ-0225 report the failure. With partial messages on, C001-REQ-0125 closes the cut stream.
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0226.1

#### C001-AC-0226.1 — A response that fails after an assistant message was emitted is not resent
```gherkin
@mock-http
Scenario: C001-TS-02052 — Connection drop after the first complete block
  Given the mock server streams message_start, a complete text block "Partial" with content_block_stop, then resets the connection
  When the developer runs query() with the prompt "Hi"
  Then the stream yields the assistant message "Partial" followed by an assistant message with an error category
  And the mock server received exactly 1 request and the result message has terminal reason "api_error"
```
```gherkin
@mock-http
Scenario: C001-TS-02053 — Connection drop before any complete block is retried
  Given the mock server streams message_start and one content_block_delta for request 1, then resets the connection, and answers request 2 with a successful response
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 2 requests and the result has subtype "success"
```

### C001-REQ-0241 — Follow no redirect of a Messages API request
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Messages API request is answered with an HTTP status from 300 to 399, THEN THE SDK SHALL fail that request, without a retry and without sending a request to the location that the answer names, with a failure that names the HTTP status.
- **Rationale:** Q-apiredirect-01 (10-spec questions-log Round 14, "Never follow"). A followed redirect could carry the credential header of C001-REQ-0201 or C001-REQ-0202 to another host, and the `x-api-key` header is not a standard authorization header that an HTTP client strips on a cross-host redirect (rejected option of Q-apiredirect-01). Not following keeps the credential on the configured base URL (C001-REQ-0204, C001-REQ-0237; C001-NFR-006). A redirect answer is not a retry cause of C001-REQ-0221; retrying it would hide a misconfigured base URL (the other rejected option). The rule covers every Messages API request, the secondary requests of the web tools included (C001-REQ-0606, C001-REQ-0620). An agent-loop request reports the failure through C001-REQ-0224 and C001-REQ-0225, whose result text names the status, while the `api_error_status` field stays absent below 400 (C001-REQ-0225). The redirect policy, the error category and the retry table row belong to C001-IF-014 (C001-ADR-001 verification outcome).
- **Stories:** C001-US-0205
- **Priority:** Must
- **Acceptance:** C001-AC-0241.1

#### C001-AC-0241.1 — A 3xx answer to a Messages API request fails it at once, without a retry, with a failure that names the status, and nothing is sent to the location it names
```gherkin
@mock-http
Scenario Outline: C001-TS-02092 — HTTP <status> with a Location on another server is not followed
  Given the default retry policy of 10 retries
  And a second local server R on another port of 127.0.0.1 records every request and every request header it receives
  And the mock server answers request 1 with HTTP <status> and the header "Location: http://127.0.0.1:<R port>/v1/messages"
  When the developer runs query() with the prompt "Hi"
  Then the result message has subtype "success", is_error true and terminal reason "api_error", and it carries no HTTP status
  And its result text contains "HTTP <status>" and "redirect not followed"
  And the mock server received exactly 1 request and the stream holds no API retry message
  And R received no request, so no request header "x-api-key" holding "sk-test-0001" reached it

  Examples:
    | status |
    | 300    |
    | 301    |
    | 302    |
    | 303    |
    | 307    |
    | 308    |
    | 399    |
```
The failure is ERR-API-009 with category `unknown` (errors.md; C001-IF-014 §2 "Redirects"); the
HTTP status stays absent below 400 (C001-REQ-0225). Rows 300 and 399 are the edges of the range.

```gherkin
@mock-http
Scenario: C001-TS-02093 — A redirect to the same base URL is not followed either, and the bearer token stays with the first request
  Given the API-key option is unset and ANTHROPIC_AUTH_TOKEN is "tok-test-0002"
  And the mock server answers request 1 with HTTP 307 and the header "Location: /v1/messages?retry=1", a path on the same server
  When the developer runs query() with the prompt "Hi"
  Then the mock server received exactly 1 request, the one to "/v1/messages", which carried "Authorization: Bearer tok-test-0002"
  And the assistant message's error field holds the category "unknown"
  And the result message has terminal reason "api_error" and a result text that contains "HTTP 307"
```

```gherkin
@mock-http
Scenario: C001-TS-02094 — A redirect answer to the WebFetch secondary request is not followed
  Given the query options hold the allow rule "WebFetch" and a page "http://docs.example.test/faq.txt" served through the connection-level test seam of C001-CAP-06
  And a second local server R on another port of 127.0.0.1 records every request it receives
  And the mock server plays the agent loop with a WebFetch call for that page and answers the secondary request with HTTP 302 and the header "Location: http://127.0.0.1:<R port>/v1/messages"
  When the developer runs query() with the prompt "Summarise the FAQ"
  Then the WebFetch tool result is an error result that names the HTTP status 302
  And the mock server received exactly 1 secondary request and R received no request
  And the query goes on: the next agent-loop request carries that tool result
```

### C001-REQ-0227 — Keep the request prefix stable
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL place the tool definitions, the system prompt and the project context ahead of the conversation in every Messages API request of a session, byte-identical across requests while the model, the tool set, the system prompt and the effort level stay unchanged.
- **Rationale:** RC-04 (stable content first; exact-prefix matching; a change of tool set, system prompt, model or effort invalidates the cache); RC-02 (the same `tools` array is kept). Project context: C001-CAP-11.
- **Stories:** C001-US-0206
- **Priority:** Should
- **Acceptance:** C001-AC-0227.1

#### C001-AC-0227.1 — Tools, system prompt and project context lead every request, byte-identical while their inputs stay unchanged
```gherkin
@mock-http
Scenario: C001-TS-02054 — Three requests share one prefix
  Given a working directory with a CLAUDE.md file listed as project context and a session of three requests
  When the developer runs query() with the prompt "Use tools twice"
  Then in every request the tool definitions, the system prompt and the project context come before the conversation messages
  And the serialised tool definitions, system prompt and project context are byte-identical across the 3 requests
```
```gherkin
@mock-http
Scenario: C001-TS-02055 — The prefix holds across turns of a Client
  Given a Client session whose turn 1 has ended
  When the developer sends a second user message after 120 s of test-clock time
  Then the prefix of the turn 2 request is byte-identical to the prefix of the turn 1 request
```

### C001-REQ-0228 — Mark cache breakpoints
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL mark each Messages API request with at most 4 cache-control breakpoints, among them one at the end of the stable prefix of C001-REQ-0227 and one at the end of the conversation's last message.
- **Rationale:** RC-04 (explicit breakpoints, up to 4; prefix order tools, system, messages).
- **Stories:** C001-US-0206
- **Priority:** Should
- **Acceptance:** C001-AC-0228.1

#### C001-AC-0228.1 — At most 4 breakpoints, one at the prefix end and one at the last message end
```gherkin
@mock-http
Scenario: C001-TS-02056 — Breakpoints of a three-request session
  Given a session of three requests
  When the developer runs query() with the prompt "Use tools twice"
  Then every request carries at most 4 cache-control markers
  And every request carries one marker on the last block of the stable prefix and one on the last content block of its last message
```
```gherkin
@mock-http
Scenario: C001-TS-02057 — A 40-message conversation stays within 4 markers
  Given a Client session whose conversation holds 40 messages
  When the developer sends the next user message
  Then the request carries at most 4 cache-control markers
```

### C001-REQ-0229 — Use the 5-minute cache lifetime
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL request the 5-minute cache lifetime for every cache-control breakpoint.
- **Rationale:** RC-04 (Claude Code uses 5 minutes outside a subscription; subscriptions are excluded by C001-NG-03).
- **Stories:** C001-US-0206
- **Priority:** Should
- **Acceptance:** C001-AC-0229.1
- **Open items:** A 1-hour lifetime switch (F-29 `ENABLE_PROMPT_CACHING_1H`) is not in the slice.

#### C001-AC-0229.1 — Every breakpoint requests the 5-minute lifetime
```gherkin
@mock-http
Scenario: C001-TS-02058 — No marker asks for a longer lifetime
  Given a session of three requests
  When the developer runs query() with the prompt "Use tools twice"
  Then every cache-control marker of every request requests the 5-minute lifetime
  And no marker requests the 1-hour lifetime
```

### C001-REQ-0230 — Report the turn's token usage
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL report in each result message the turn's usage as the sums over the turn's model requests of input tokens, output tokens, cache-read input tokens, cache-creation input tokens and web-search requests.
- **Rationale:** F-29 kept in part (usage in results, C001-DEC-005); RC-05. Compaction requests count (C001-CAP-10).
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0230.1

#### C001-AC-0230.1 — Turn usage is the sum over the turn's requests
```gherkin
@mock-model
Scenario: C001-TS-02059 — Usage of a two-request turn
  Given response 1 reports input 100, output 20, cache read 0, cache creation 50 and 0 web-search requests
  And response 2 reports input 150, output 30, cache read 50, cache creation 0 and 2 web-search requests
  When the developer runs query() with the prompt "Search and answer"
  Then the result usage is input 250, output 50, cache read 50, cache creation 50 and 2 web-search requests
```
```gherkin
@mock-model
Scenario: C001-TS-02060 — Turn 2 reports only its own requests
  Given a Client session whose turn 1 used input 100 and output 20
  And the turn 2 response reports input 300 and output 40
  When the developer sends the user message "Next"
  Then the turn 2 result usage is input 300 and output 40
```

### C001-REQ-0231 — Report usage and cost per model
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL report in each result message, for every model the session has sent requests to, the session's cumulative token and web-search counts of C001-REQ-0230 and the estimated cost in USD for that model.
- **Rationale:** F-29 (`modelUsage`, cumulative, with `costUSD` per model).
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0231.1

#### C001-AC-0231.1 — Per-model usage and cost are cumulative over the session
```gherkin
@mock-model
Scenario: C001-TS-02061 — Two models after a refusal fallback
  Given the model "model-a" with the fallback list ["model-b"], response 1 a refusal with input 100, response 2 a text with input 120
  When the developer runs query() with the prompt "Task"
  Then the result's per-model usage has an entry for "model-a" with input 100 and one for "model-b" with input 120
  And each entry carries its estimated cost in USD
```
```gherkin
@mock-model
Scenario: C001-TS-02062 — Per-model usage accumulates across turns
  Given a Client session whose turn 1 used input 100 on the model in use
  And the turn 2 response reports input 300
  When the developer sends the user message "Next"
  Then the turn 2 result's per-model usage for that model shows input 400
```

### C001-REQ-0232 — Estimate the cost of a session
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL compute the total estimated cost in USD of a session as the sum, over its model requests, of each token count and web-search request count multiplied by the price that the release's model table gives for that model, the input and output prices taken from the price tier that the request's prompt tokens fall in where the table gives price tiers for that model, and the cache-read, cache-write and web-search prices always taken from the model's base prices.
- **Rationale:** RC-05 (client-side estimate from a per-model price table, not the bill); F-29 (`total_cost_usd`). The budget compares this value (C001-REQ-0133). Price tiers by prompt length (for example Haiku 5.5): Q-modeltable-01 (10-spec questions-log Round 18, defect D-002), whose answer gives a tier input and output prices only; tier format C001-IF-015 (critic CR-45). Prompt tokens count cache reads and cache writes and no output tokens, as Anthropic's long-context pricing counts them (glossary, "Prompt tokens").
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0232.1

#### C001-AC-0232.1 — Total cost is the sum of counts times the table's prices
```gherkin
@mock-model
Scenario: C001-TS-02063 — Cost of one priced model
  Given a model M with prices in the release's model table and one response with input 100, output 20, cache read 50, cache creation 50 and 2 web-search requests
  When the developer runs query() with the prompt "Search"
  Then the total estimated cost equals the sum of each count times M's matching price, within 1e-9 USD
```
```gherkin
@mock-model
Scenario: C001-TS-02064 — Total cost over two models is the sum of the per-model costs
  Given a session whose requests went to two priced models after a refusal fallback
  When the turn ends
  Then the total estimated cost equals the sum of the two per-model costs, within 1e-9 USD
```
```gherkin
@mock-model
Scenario Outline: C001-TS-02097 — A request of <prompt> prompt tokens is priced at the <tier> prices
  Given the model "claude-haiku-5-5", whose entry in the release's model table has base prices and one price tier above 100000 prompt tokens (C001-IF-015 "price_tiers")
  And one response with usage input <input>, cache read <cache_read>, cache creation <cache_creation> and output 2000
  When the developer runs query() with the prompt "Summarise"
  Then the total estimated cost equals input <input> × the <tier> input price + output 2000 × the <tier> output price + cache read <cache_read> × the base cache_read price + cache creation <cache_creation> × the base cache_write_5m price, all per million tokens, within 1e-9 USD

  Examples:
    | prompt  | input  | cache_read | cache_creation | tier |
    | 99 999  | 60000  | 20000      | 19999          | base |
    | 100 000 | 60000  | 20000      | 20000          | base |
    | 100 001 | 60000  | 20000      | 20001          | tier |
    | 100 001 | 1000   | 99001      | 0              | tier |
    | 99 000  | 99000  | 0          | 0              | base |
```
```gherkin
@mock-model
Scenario: C001-TS-02098 — Each request of a turn is priced at its own tier
  Given the model "claude-haiku-5-5" with one price tier above 100000 prompt tokens in the release's model table
  And response 1 a tool_use for the "echo" call with usage input 50000 and output 100, and response 2 a text with usage input 150000 and output 100
  When the developer runs query() with the prompt "Read and answer"
  Then the total estimated cost equals the cost of request 1 at the base input and output prices plus the cost of request 2 at the tier's input and output prices, within 1e-9 USD
  And the per-model cost of "claude-haiku-5-5" equals that total
```
```gherkin
Scenario Outline: C001-TS-02099 — A model table <case> is <verdict> by the model-table schema
  Given the release's model table file with <change>
  When the test validates it against C001-IF-015 "model-table.schema.json"
  Then validation <outcome>

  Examples:
    | case                                         | change                                                                                     | verdict  | outcome  |
    | as released                                  | no change                                                                                  | accepted | succeeds |
    | with the review date                         | the top-level field "reviewed": "2026-12-02"                                                | accepted | succeeds |
    | without the review date                      | the top-level field "reviewed" removed                                                      | accepted | succeeds |
    | with a review date in another format         | the top-level field "reviewed": "02/12/2026"                                                | refused  | fails    |
    | with price tiers but no base prices          | a model holding "price_tiers" and no "prices"                                               | refused  | fails    |
    | with a disabled-thinking rule outside the set | a model holding "thinking": {"adaptive": true, "enabled": true, "disabled": "sometimes"}   | refused  | fails    |
```

### C001-REQ-0233 — Count each model response once
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL count the usage of a model response once in the totals of C001-REQ-0230, C001-REQ-0231 and C001-REQ-0232, however many assistant messages carry that response's message ID.
- **Rationale:** F-29 (per-step usage is de-duplicated by message ID); C001-REQ-0121.
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0233.1

#### C001-AC-0233.1 — Usage of a response counts once however many assistant messages share its ID
```gherkin
@mock-model
Scenario: C001-TS-02065 — Three assistant messages, one usage
  Given response 1 has API message ID "msg_01", three content blocks and usage input 100, output 20, and stop reason "end_turn"
  When the developer runs query() with the prompt "Answer"
  Then the stream yields 3 assistant messages carrying "msg_01"
  And the result usage is input 100 and output 20, and the total cost equals the cost of input 100 and output 20
```

### C001-REQ-0234 — Handle a model without a price
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the release's model table has no price for a model that the session sent a request to, THEN THE SDK SHALL count that model's cost as 0 USD and emit a warning diagnostic that names the model.
- **Rationale:** RC-05 (the price table is data that changes with model releases). C001-REQ-0136 keeps a budget from relying on such a model.
- **Stories:** C001-US-0207
- **Priority:** Must
- **Acceptance:** C001-AC-0234.1

#### C001-AC-0234.1 — An unpriced model costs 0 USD and causes a warning naming it
```gherkin
@mock-model
Scenario: C001-TS-02066 — Gateway model without a price
  Given diagnostics are enabled, no budget and the model "gateway-model-x" absent from the model table's prices
  When the developer runs query() with the prompt "Hi"
  Then the per-model cost of "gateway-model-x" and the total estimated cost are 0 USD
  And the diagnostics receive a warning naming "gateway-model-x"
```
```gherkin
@mock-model
Scenario: C001-TS-02067 — A priced model and an unpriced fallback
  Given diagnostics are enabled, no budget, a priced model M and the unpriced fallback "gateway-model-y" used after a refusal
  When the turn ends
  Then the total estimated cost equals the cost of M's requests
  And the diagnostics receive a warning naming "gateway-model-y" and no warning naming M
```

### C001-REQ-0235 — Reject an inconsistent retry policy
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the developer sets a retry policy whose maximum backoff delay is shorter than its initial backoff delay or whose header timeout is 0, THEN THE SDK SHALL reject the options with a typed configuration error that names the retry policy.
- **Rationale:** Constitution Principle 5; story C001-US-0110 (invalid configurations are rejected before the first model request). Check list of `OptionsBuilder::build` (C001-IF-001 §3), code ERR-CFG-018 ([errors.md](../../50-interfaces/errors.md) §1). A maximum of 0 retries is valid and turns retries off.
- **Stories:** C001-US-0205, C001-US-0110
- **Priority:** Must
- **Acceptance:** C001-AC-0235.1

#### C001-AC-0235.1 — A maximum backoff below the initial backoff or a zero header timeout is a typed configuration error naming the retry policy
```gherkin
@mock-http
Scenario Outline: C001-TS-02073 — Retry policy with <defect> is rejected
  Given an options builder with valid settings otherwise
  When the developer builds the options with the retry settings: maximum retries 3, initial backoff <initial>, maximum backoff <maximum>, header timeout <timeout>
  Then building returns the typed configuration error (code ERR-CFG-018) naming the retry policy
  And the mock server received no request

  Examples:
    | defect                               | initial | maximum | timeout |
    | a maximum backoff below the initial  | 2 s     | 1 s     | 60 s    |
    | a maximum backoff 1 ms below         | 1000 ms | 999 ms  | 60 s    |
    | a zero header timeout                | 1 s     | 32 s    | 0 s     |
```
```gherkin
Scenario Outline: C001-TS-02074 — Retry policy at the edge <edge> is accepted
  Given an options builder with valid settings otherwise
  When the developer builds the options with the retry settings: maximum retries <retries>, initial backoff <initial>, maximum backoff <maximum>, header timeout <timeout>
  Then building succeeds

  Examples:
    | edge                          | retries | initial | maximum | timeout |
    | equal backoff delays          | 3       | 1 s     | 1 s     | 60 s    |
    | 0 retries                     | 0       | 1 s     | 32 s    | 60 s    |
    | a 1 ms header timeout         | 3       | 1 s     | 32 s    | 1 ms    |
```

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
