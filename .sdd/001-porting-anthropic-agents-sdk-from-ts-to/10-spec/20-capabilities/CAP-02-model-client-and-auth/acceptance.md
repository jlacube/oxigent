---
id: "C001-CAP-02"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Model client and authentication"
---
# C001-CAP-02 — Acceptance criteria and scenarios

Requirements: [requirements.md](requirements.md). TS IDs of this capability use the block
`C001-TS-02001`–`C001-TS-02999`.

**Test conventions** (apply to every scenario unless the scenario says otherwise):

- `@mock-http` — the base URL points to a local mock Messages API server. It answers each request
  with a scripted HTTP response (status, headers, server-sent-event body, optional delay or
  connection reset) and records every request it receives (path, headers, JSON body). Waiting
  times run on tokio's paused test clock, so delays are measured in test-clock time.
- `@mock-model` — the session runs against the mock model client, the test seam of C001-DEC-003,
  as described in the CAP-01 acceptance conventions (scripted responses, recorded requests).
- `@oracle` — opt-in differential scenario against Claude Code CLI 2.1.332 (C001-DEC-003), outside
  the default CI run; its outcome is recorded as a match or as a parity note (DOD-G-07).
- Default credential: the API-key option "sk-test-0001"; the environment variables
  `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` and `ANTHROPIC_BASE_URL` are unset; no settings
  source is listed. A "successful response" is HTTP 200 with a text block "Ok" and stop reason
  "end_turn". "Helper" means a key-helper command run through the Bash tool's shell.
- Retry defaults from questions-log Round 5 (Q-retry-01): 10 retries, initial backoff 1 s
  doubling up to 32 s, `retry-after` honoured, header timeout 60 s. A delay "from B ms" means a
  delay of at least B ms and at most the smaller of 1.25 × B ms and the maximum backoff: the
  jitter of up to 25 % stays within the cap (C001-IF-001 §4). With the defaults, a delay whose
  doubled base reaches 32000 ms is therefore exactly 32000 ms.
- `@unix` — the examples run on the Linux and macOS jobs only: they set an upper-case and a
  lower-case environment variable of the same name, which Windows cannot hold at once.
- `@windows-gitbash` — the scenario runs on the Windows job with Git for Windows installed only,
  as in C001-CAP-05. "The runtime process has a console", "the runtime's console list", "the
  console probe", its probe line, `OXI_PROBE`, "read while the probe waits" and "holds no process
  of the tree" are defined in the C001-CAP-05 test conventions
  ([acceptance.md](../CAP-05-bash-tool/acceptance.md), "Console checks").
- `@unit` — the scenario runs as a unit test of the internal function it names, because no
  end-to-end run reaches the behaviour (the note below the scenario says why), as in C001-CAP-06.
- Proxy-value scenarios (C001-REQ-0239, C001-REQ-0240): unless a scenario says otherwise, the four
  proxy variables `HTTPS_PROXY`, `https_proxy`, `HTTP_PROXY` and `http_proxy` and `NO_PROXY` are
  unset, and the base URL is the mock server's `http://127.0.0.1:<port>` URL. A TCP listener on
  `127.0.0.1:1080` records every connection it receives. **The canary proxy URL** is the URL with
  the scheme `socks5`, the host `127.0.0.1`, the port `1080` and user information holding the
  user name `user` and the password `s3cret` (written out only in the test code, never in an
  artifact, so that no secret-like string sits in the spec). "Names the variable without its value"
  means that the error's Display text and its Debug output hold the variable's name as it is set
  and contain neither the rejected value nor the canary `s3cret` (C001-NFR-003).

## C001-REQ-0201 — Send an API key in the x-api-key header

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

## C001-REQ-0202 — Send a bearer token in the Authorization header

#### C001-AC-0202.1 — A bearer-token credential is sent as Authorization: Bearer on every request
```gherkin
@mock-http
Scenario: C001-TS-02003 — Gateway bearer token
  Given the bearer-token option "tok-canary-2" and a session of two requests
  When the developer runs query() with the prompt "Use the tool"
  Then both requests carry the header "Authorization: Bearer tok-canary-2"
  And neither request carries an "x-api-key" header
```

## C001-REQ-0203 — Select the credential by a fixed precedence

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

## C001-REQ-0204 — Send requests to the configured base URL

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

## C001-REQ-0236 — Reject an invalid base-URL option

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

## C001-REQ-0237 — Fail the start on an invalid ANTHROPIC_BASE_URL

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

## C001-REQ-0239 — Fail the start on a proxy variable that is not an http or https URL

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

## C001-REQ-0240 — Fail a turn on a proxy value that a turn-start reload introduces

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

## C001-REQ-0205 — Report the credential source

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

## C001-REQ-0206 — Fail the start without a credential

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

## C001-REQ-0207 — Obtain the API key from the key helper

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

## C001-REQ-0208 — Refresh the helper credential after an authentication failure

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

## C001-REQ-0209 — Warn about a slow key helper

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

## C001-REQ-0210 — End the turn after repeated helper failures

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

## C001-REQ-0242 — Keep key-helper runs off the console of the runtime process on Windows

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

## C001-REQ-0243 — End a key-helper run on interrupt or cancel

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

## C001-REQ-0211 — Resolve model aliases through the model table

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

## C001-REQ-0212 — Use the release's default model

#### C001-AC-0212.1 — Without a model the table's default model is used
```gherkin
@mock-http
Scenario: C001-TS-02025 — No model set
  Given no model option is set
  When the developer runs query() with the prompt "Hi"
  Then the request's model field equals the default model ID named by the release's model table
  And the init message reports that model ID
```

## C001-REQ-0213 — Validate fallback models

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

## C001-REQ-0214 — Fall back after a refusal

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

## C001-REQ-0215 — Fall back after persistent overload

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

## C001-REQ-0216 — Send the configured thinking mode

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

## C001-REQ-0238 — Reject a thinking budget below 1024 tokens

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

## C001-REQ-0217 — Default to adaptive thinking where the model offers it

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

## C001-REQ-0218 — Send the configured effort level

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

## C001-REQ-0219 — Leave out unsupported thinking or effort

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

## C001-REQ-0220 — Return thinking blocks unchanged within a turn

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

## C001-REQ-0221 — Retry transient Messages API failures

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

## C001-REQ-0222 — Report each retry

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

## C001-REQ-0223 — Apply the retry policy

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

## C001-REQ-0224 — Report a failed request in an assistant message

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

## C001-REQ-0225 — End the turn after a failed request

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

## C001-REQ-0226 — Do not retry after content was emitted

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

## C001-REQ-0241 — Follow no redirect of a Messages API request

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

## C001-REQ-0227 — Keep the request prefix stable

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

## C001-REQ-0228 — Mark cache breakpoints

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

## C001-REQ-0229 — Use the 5-minute cache lifetime

#### C001-AC-0229.1 — Every breakpoint requests the 5-minute lifetime
```gherkin
@mock-http
Scenario: C001-TS-02058 — No marker asks for a longer lifetime
  Given a session of three requests
  When the developer runs query() with the prompt "Use tools twice"
  Then every cache-control marker of every request requests the 5-minute lifetime
  And no marker requests the 1-hour lifetime
```

## C001-REQ-0230 — Report the turn's token usage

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

## C001-REQ-0231 — Report usage and cost per model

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

## C001-REQ-0232 — Estimate the cost of a session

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

## C001-REQ-0233 — Count each model response once

#### C001-AC-0233.1 — Usage of a response counts once however many assistant messages share its ID
```gherkin
@mock-model
Scenario: C001-TS-02065 — Three assistant messages, one usage
  Given response 1 has API message ID "msg_01", three content blocks and usage input 100, output 20, and stop reason "end_turn"
  When the developer runs query() with the prompt "Answer"
  Then the stream yields 3 assistant messages carrying "msg_01"
  And the result usage is input 100 and output 20, and the total cost equals the cost of input 100 and output 20
```

## C001-REQ-0234 — Handle a model without a price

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

## C001-REQ-0235 — Reject an inconsistent retry policy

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

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-0201 | TS-02001 | n/a: one header form | n/a: no limit value | TS-02019 | n/a | n/a: header per request | TS-02002 |
| C001-REQ-0202 | TS-02003 | n/a: one header form | n/a: no limit value | n/a: failure handling is C001-REQ-0224 | n/a | n/a: header per request | n/a: secrecy is C001-NFR-003 |
| C001-REQ-0203 | TS-02004 | TS-02006, TS-02068 | TS-02004, TS-02068 | TS-02007 | TS-02005 | n/a: selected once per session | TS-02007 |
| C001-REQ-0204 | TS-02008 | TS-02009 | TS-02010, TS-02075 | n/a: unreachable base URL is C001-REQ-0221; invalid values are C001-REQ-0236 and C001-REQ-0237 | n/a | n/a: fixed per session | n/a: the URL is user-configured (constitution, Forbidden technologies) |
| C001-REQ-0236 | TS-02076 | TS-02077 | TS-02077 | TS-02076 | n/a | n/a: options are built once | TS-02076 |
| C001-REQ-0237 | TS-02078 | TS-02080 | TS-02079 | TS-02078 | n/a | n/a: checked once at start | TS-02080 |
| C001-REQ-0239 | TS-02085 | TS-02086, TS-02088 | TS-02087, TS-02089 | TS-02085, TS-02086 | n/a | n/a: checked once at start | TS-02085, TS-02087, TS-02088 |
| C001-REQ-0240 | TS-02090 | TS-02091 | TS-02090 | TS-02090 | n/a | n/a: checked at the first request of a turn; the turns of a session run one at a time | TS-02090 |
| C001-REQ-0205 | TS-02011 | TS-02011 | n/a: closed value set | n/a: no credential is C001-REQ-0206 | n/a | n/a: one init per session | TS-02011 |
| C001-REQ-0206 | TS-02012 | TS-02013 | TS-02069 | TS-02012 | n/a | n/a: checked once at start | TS-02007 |
| C001-REQ-0207 | TS-02014 | TS-02015, TS-02084 | TS-02014 | TS-02021 | TS-02005 | n/a: helper runs once per session | TS-02016 |
| C001-REQ-0208 | TS-02017 | TS-02019 | TS-02018 | TS-02018 | n/a | n/a: sequential resends | n/a: helper output is a local command's |
| C001-REQ-0209 | TS-02020 | TS-02020 | TS-02020 | n/a: helper failure is C001-REQ-0210 | n/a | n/a: helper runs once per attempt | TS-02020 |
| C001-REQ-0210 | TS-02021 | TS-02022 | TS-02022 | TS-02021 | n/a | n/a: sequential attempts | TS-02021 |
| C001-REQ-0242 | TS-02100 | TS-02100 | TS-02100 | TS-02100 | n/a | n/a: helper runs are sequential | n/a: a process of the run that attaches itself to the runtime's console through the Windows console API is outside the rule (C001-REQ-0242); the key race of D-057 is counted in 20-plan (Q-winconsole-02) |
| C001-REQ-0243 | TS-02101 | TS-02102, TS-02103 | TS-02101, TS-02102 | TS-02101, TS-02102, TS-02103 | n/a | n/a: helper runs are sequential; a repeated cancel is C001-REQ-0140 | TS-02101 |
| C001-REQ-0211 | TS-02023 | TS-02024 | TS-02024 | n/a: every value is accepted | n/a | n/a: pure mapping | n/a: model IDs are the developer's |
| C001-REQ-0212 | TS-02025 | n/a: one rule | n/a: no limit value | n/a: no failure path | n/a | n/a: fixed per session | n/a: no external input |
| C001-REQ-0213 | TS-02026 | TS-02027 | TS-02026 | TS-02026 | n/a | n/a: options are built once | n/a: model IDs are the developer's |
| C001-REQ-0214 | TS-02028 | TS-02029 | TS-02029 | n/a: no fallback left is C001-REQ-0109 | n/a | n/a: sequential requests | n/a: refusal is model output |
| C001-REQ-0215 | TS-02030 | TS-02032 | TS-02031 | TS-02032 | n/a | n/a: sequential requests | n/a: status comes from the API |
| C001-REQ-0216 | TS-02033 | TS-02033 | TS-02033 | n/a: unsupported modes are C001-REQ-0219; low budgets are C001-REQ-0238 | n/a | n/a: per request | n/a: typed option values |
| C001-REQ-0238 | TS-02081 | TS-02082 | TS-02081 | TS-02081 | n/a | n/a: options are built once | n/a: settings are the developer's |
| C001-REQ-0217 | TS-02034 | TS-02034 | TS-02034 | n/a: no failure path | n/a | n/a: per request | n/a: no external input |
| C001-REQ-0218 | TS-02035 | n/a: one rule | TS-02035 | n/a: unsupported levels are C001-REQ-0219 | n/a | n/a: per request | n/a: typed option values |
| C001-REQ-0219 | TS-02036 | TS-02037, TS-02095 | TS-02037, TS-02095, TS-02096 | TS-02036, TS-02095 | n/a | n/a: per request | n/a: no external input |
| C001-REQ-0220 | TS-02038 | TS-02039 | TS-02039 | TS-02070 | n/a | n/a: sequential requests | n/a: blocks pass through unchanged |
| C001-REQ-0221 | TS-02040 | TS-02041 | TS-02041, TS-02043 | TS-02042 | n/a | n/a: sequential attempts | TS-02041 |
| C001-REQ-0222 | TS-02044 | TS-02045 | TS-02045 | TS-02045 | n/a | n/a: one message per retry | n/a: no external input |
| C001-REQ-0223 | TS-02046 | TS-02048 | TS-02047, TS-02071, TS-02083 | n/a: invalid policy values are C001-REQ-0235 | n/a | n/a: fixed per session | n/a: settings are the developer's |
| C001-REQ-0224 | TS-02049 | TS-02049 | TS-02049 | TS-02049 | n/a | n/a: one failure per request | TS-02049 |
| C001-REQ-0225 | TS-02050 | TS-02051 | TS-02072 | TS-02050, TS-02072 | n/a | n/a: one result per turn | n/a: error text comes from the API |
| C001-REQ-0226 | TS-02052 | TS-02053 | TS-02053 | TS-02052 | n/a | n/a: single response | n/a: no external input |
| C001-REQ-0241 | TS-02092 | TS-02093, TS-02094 | TS-02092 | TS-02092, TS-02093 | n/a | n/a: a redirect answer ends its request; nothing is resent | TS-02092, TS-02093 |
| C001-REQ-0227 | TS-02054 | TS-02055 | TS-02055 | n/a: no failure path | n/a | n/a: sequential requests | n/a: no external input |
| C001-REQ-0228 | TS-02056 | n/a: one rule | TS-02057 | n/a: no failure path | n/a | n/a: per request | n/a: no external input |
| C001-REQ-0229 | TS-02058 | n/a: one rule | n/a: one value | n/a: no failure path | n/a | n/a: per request | n/a: no external input |
| C001-REQ-0230 | TS-02059 | TS-02060 | TS-02060 | n/a: no failure path | n/a | n/a: one result per turn | n/a: usage comes from the API |
| C001-REQ-0231 | TS-02061 | TS-02062 | TS-02062 | n/a: no failure path | n/a | n/a: one result per turn | n/a: usage comes from the API |
| C001-REQ-0232 | TS-02063 | TS-02064, TS-02098 | TS-02064, TS-02097 | TS-02099; unpriced models are C001-REQ-0234 | n/a | n/a: one session | n/a: usage comes from the API |
| C001-REQ-0233 | TS-02065 | n/a: one rule | TS-02065 | n/a: no failure path | n/a | TS-02065 | n/a: usage comes from the API |
| C001-REQ-0234 | TS-02066 | TS-02067 | TS-02067 | TS-02066 | n/a | n/a: one session | n/a: model IDs are the developer's |
| C001-REQ-0235 | TS-02073 | TS-02074 | TS-02073, TS-02074 | TS-02073 | n/a | n/a: options are built once | n/a: settings are the developer's |

Column authorization: n/a where no cell reason is given, because the model client has no roles
or caller identities; credential selection from untrusted project files (workspace trust,
C001-DEC-009) is the one authorization concern and is covered for C001-REQ-0203 and
C001-REQ-0207. The credential that a redirect could carry to another host is the abuse case of
C001-REQ-0241 (TS-02092, TS-02093).

TS-02096 (`@unit`) appears in the C001-REQ-0219 row as a check below the system boundary; the
boundary outcomes of that requirement are TS-02036, TS-02037 and TS-02095.
