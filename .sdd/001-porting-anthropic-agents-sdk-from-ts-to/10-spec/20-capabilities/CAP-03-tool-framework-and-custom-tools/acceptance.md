---
id: "C001-CAP-03"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Tool framework and custom tools"
---
# C001-CAP-03 — Acceptance criteria and scenarios

Requirements: [requirements.md](requirements.md). TS IDs of this capability use the block
`C001-TS-03001`–`C001-TS-03999`.

**Test conventions** (apply to every scenario unless the scenario says otherwise):

- `@mock-model` — the session runs against the mock model client, the test seam of C001-DEC-003,
  as described in the CAP-01 acceptance conventions (scripted responses, recorded requests).
  "Request n" is the n-th model request it received; the response after the scripted tool calls
  is text "Done" with stop reason "end_turn".
- `@oracle` — opt-in differential scenario against Claude Code CLI 2.1.332 (C001-DEC-003), outside
  the default CI run; its outcome is recorded as a match or as a parity note (DOD-G-07).
- Fixture custom tool `lookup_order`: description "Looks up an order", input schema
  `{"type":"object","properties":{"order_id":{"type":"string"}},"required":["order_id"]}`, not
  declared read-only; its handler counts its runs and returns the text "Order <order_id>".
  Fixture tools `ro_sleep` (declared read-only) and `rw_sleep` (not declared read-only) wait the
  given milliseconds and record their start and end times. Unless a scenario says otherwise, an
  allow rule approves each fixture tool, the permission mode is `default`, and session
  persistence is on.
- Character counts are counts of Unicode scalar values (requirements preamble).

## C001-REQ-0301 — Offer registered custom tools to the model

#### C001-AC-0301.1 — A registered custom tool's name, description and schema are in every request
```gherkin
@mock-model
Scenario: C001-TS-03001 — Tool registered on the query options
  Given "lookup_order" is implemented through the Tool trait and registered on the options of a query() whose response 1 is a "lookup_order" call
  When the developer runs the query with the prompt "Find order 7"
  Then requests 1 and 2 each list a tool definition named "lookup_order" with the description "Looks up an order"
  And its input schema equals the registered schema as JSON
```
```gherkin
@mock-model
Scenario: C001-TS-03002 — Tool registered on a Client
  Given "lookup_order" is registered on a Client session
  When the developer sends the user messages "First" and, after the first result, "Second"
  Then the requests of both turns list the tool definition "lookup_order"
```
```gherkin
@mock-model
Scenario: C001-TS-03044 — Tool declared with the tool() closure constructor
  Given a custom tool "add" built with the tool() closure constructor, the description "Adds two numbers", the input schema {"type":"object","properties":{"a":{"type":"number"},"b":{"type":"number"}},"required":["a","b"]} and a closure returning the sum as text
  And it is registered on the options of a query() whose response 1 is an "add" call with input {"a": 2, "b": 3}
  When the developer runs the query with the prompt "Add 2 and 3"
  Then request 1 lists a tool definition named "add" with the description "Adds two numbers" and that input schema
  And request 2 holds a tool result for the "add" call with the text "5"
```

## C001-REQ-0302 — Validate custom tool names

#### C001-AC-0302.1 — Invalid, duplicate or built-in names are a typed configuration error naming the tool
```gherkin
Scenario Outline: C001-TS-03003 — Tool name "<name>" is rejected
  Given an options builder with valid settings otherwise
  When the developer registers <registration> and builds the options
  Then building returns the typed configuration error with code <code> naming "<name>"

  Examples:
    | name                                                              | registration                                   | code        |
    |                                                                   | a custom tool with the empty name              | ERR-CFG-006 |
    | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa | a custom tool with this 65-character name      | ERR-CFG-006 |
    | has space                                                         | a custom tool with this name                   | ERR-CFG-006 |
    | dot.name                                                          | a custom tool with this name                   | ERR-CFG-006 |
    | café                                                              | a custom tool with this name                   | ERR-CFG-006 |
    | lookup_order                                                      | two custom tools with this name                | ERR-CFG-007 |
    | Read                                                              | a custom tool with this name                   | ERR-CFG-008 |
    | Bash                                                              | a custom tool with this name                   | ERR-CFG-008 |
```
```gherkin
Scenario Outline: C001-TS-03004 — Tool name "<name>" is accepted
  Given an options builder with valid settings otherwise
  When the developer registers a custom tool named "<name>" and builds the options
  Then building succeeds

  Examples:
    | name                                                             |
    | x                                                                |
    | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa |
    | a-b_C9                                                           |
    | read                                                             |
```

## C001-REQ-0303 — Validate custom tool input schemas

#### C001-AC-0303.1 — A schema that is not an object-typed JSON object, names another dialect or does not compile is a typed configuration error naming the tool
```gherkin
Scenario Outline: C001-TS-03005 — Schema <schema> is rejected
  Given an options builder with valid settings otherwise
  When the developer registers the custom tool "bad_tool" with the input schema <schema> and builds the options
  Then building returns the typed configuration error with code ERR-CFG-009 naming "bad_tool"

  Examples:
    | schema                                                                                   |
    | {"type":"string"}                                                                        |
    | {"type":"array"}                                                                         |
    | {"properties":{}}                                                                        |
    | []                                                                                       |
    | true                                                                                     |
    | {"$schema":"http://json-schema.org/draft-04/schema#","type":"object"}                    |
    | {"$schema":"https://example.com/my-schema","type":"object"}                              |
    | {"type":"object","properties":{"a":{"type":7}}}                                          |
    | {"type":"object","properties":{"a":{"type":"string","pattern":"("}}}                     |
    | {"$schema":"http://json-schema.org/draft-07/schema#","type":"object","required":"a"}     |
```
The `"("` row does not compile under any engine. The two further ERR-CFG-009 rejections of
C001-ADR-004 have their own requirements: an external `$ref` (C001-REQ-0325, TS-03050) and a
pattern that needs look-around or a backreference (C001-REQ-0326, TS-03052).
```gherkin
Scenario Outline: C001-TS-03006 — Schema <schema> is accepted
  Given an options builder with valid settings otherwise
  When the developer registers the custom tool "ok_tool" with the input schema <schema> and builds the options
  Then building succeeds

  Examples:
    | schema                                                                                                      |
    | {"type":"object"}                                                                                           |
    | {"$schema":"https://json-schema.org/draft/2020-12/schema","type":"object","$defs":{"id":{"type":"string"}}} |
    | {"$schema":"http://json-schema.org/draft-07/schema#","type":"object","definitions":{"id":{"type":"string"}}} |
    | {"type":"object","x-ui-hint":"compact"}                                                                     |
```
```gherkin
@mock-model
Scenario: C001-TS-03045 — Call input is validated in the schema's draft-07 dialect
  Given the custom tool "tuple_tool" with the input schema {"$schema":"http://json-schema.org/draft-07/schema#","type":"object","properties":{"p":{"type":"array","items":[{"type":"string"},{"type":"number"}]}}}
  And response 1 holds a "tuple_tool" call "toolu_A" with input {"p": ["x", 1]} and a "tuple_tool" call "toolu_B" with input {"p": [1, "x"]}
  When the developer runs query() with the prompt "Use the tuple tool"
  Then the "tuple_tool" handler ran once, for "toolu_A"
  And request 2 holds an error tool result for "toolu_B" that describes the validation failure
```
```gherkin
@oracle
Scenario: C001-TS-03046 — A 64-character tool name and a draft-07 schema are accepted by the real API
  Given the SDK runs against the real Messages API with a custom tool whose name has 64 characters and whose input schema uses the draft-07 meta-schema URI
  When the developer runs query() with the prompt "Hi"
  Then the request is answered with HTTP 200
  And the SDK's real-API outcome is recorded in the parity notes with the statement "no oracle counterpart"
```
Claude Code offers custom tools only through MCP servers, so TS-03046 has no oracle side to
compare with. It keeps the `@oracle` tag because it needs an API key and runs in the opt-in oracle
job, outside the default CI run.

## C001-REQ-0325 — Reject an external schema reference without fetching it

#### C001-AC-0325.1 — A schema with an external $ref is a typed configuration error naming the tool, and the reference is neither fetched nor read
```gherkin
Scenario Outline: C001-TS-03050 — External reference "<ref>" is rejected without being fetched or read
  Given an options builder with valid settings otherwise and the recording connector of C001-IF-012 §10 installed
  And <target>
  When the developer registers the custom tool "ref_tool" with the input schema {"type":"object","properties":{"a":{"$ref":"<ref>"}}} and builds the options
  Then building returns the typed configuration error with code ERR-CFG-009 naming "ref_tool", whose reason names "<ref>"
  And the recording connector records no name lookup and no connection attempt

  Examples:
    | ref                                  | target                                                                                                   |
    | https://schemas.example.test/a.json  | the connector's name table maps "schemas.example.test" to a page server that serves {"type":"string"} for "/a.json" |
    | http://schemas.example.test/a.json   | the connector's name table maps "schemas.example.test" to a page server that serves {"type":"string"} for "/a.json" |
    | file:///<T>/a.json                   | the file "<T>/a.json" exists and holds {"type":"string"}                                                 |
    | file:///<T>/missing.json             | no file "<T>/missing.json" exists                                                                        |
    | other.json#/$defs/a                  | the process's current directory holds the file "other.json" with {"$defs":{"a":{"type":"string"}}}       |
```
`<T>` is a fresh temporary directory, written as an absolute path in the URI. The page server of
rows 1 and 2 records no request; rows 3 and 4 give the same error whether or not the file exists,
which shows that the file is not read (C001-IF-012 §2 "References").
```gherkin
Scenario Outline: C001-TS-03051 — A reference <kind> resolves in memory
  Given an options builder with valid settings otherwise and the recording connector of C001-IF-012 §10 installed
  When the developer registers the custom tool "ref_tool" with the input schema <schema> and builds the options
  Then building succeeds
  And the recording connector records no name lookup and no connection attempt

  Examples:
    | kind                             | schema                                                                                                                                   |
    | to $defs                         | {"type":"object","$defs":{"id":{"type":"string"}},"properties":{"a":{"$ref":"#/$defs/id"}}}                                             |
    | to definitions in draft-07       | {"$schema":"http://json-schema.org/draft-07/schema#","type":"object","definitions":{"id":{"type":"string"}},"properties":{"a":{"$ref":"#/definitions/id"}}} |
    | to an anchor                     | {"type":"object","$defs":{"id":{"$anchor":"idref","type":"string"}},"properties":{"a":{"$ref":"#idref"}}}                               |
    | to an embedded resource by its https $id | {"type":"object","$defs":{"id":{"$id":"https://schemas.example.test/id","type":"string"}},"properties":{"a":{"$ref":"https://schemas.example.test/id"}}} |
```
The last row names an `https` URI that the document itself defines, so it is no external `$ref`
and opens no connection.

## C001-REQ-0326 — Reject a schema pattern that needs look-around or backreferences

#### C001-AC-0326.1 — A pattern or patternProperties key with look-around or a backreference is a typed configuration error naming the tool and the regular expression
```gherkin
Scenario Outline: C001-TS-03052 — A <construct> in <place> is rejected
  Given an options builder with valid settings otherwise
  When the developer registers the custom tool "pat_tool" with the input schema <schema> and builds the options
  Then building returns the typed configuration error with code ERR-CFG-009 naming "pat_tool", whose reason names the regular expression <regex>

  Examples:
    | construct             | place                  | regex          | schema                                                                         |
    | look-ahead            | a pattern              | (?=a)b         | {"type":"object","properties":{"s":{"type":"string","pattern":"(?=a)b"}}}      |
    | negative look-ahead   | a pattern              | (?!a)b         | {"type":"object","properties":{"s":{"type":"string","pattern":"(?!a)b"}}}      |
    | look-behind           | a pattern              | (?<=a)b        | {"type":"object","properties":{"s":{"type":"string","pattern":"(?<=a)b"}}}     |
    | negative look-behind  | a pattern              | (?<!a)b        | {"type":"object","properties":{"s":{"type":"string","pattern":"(?<!a)b"}}}     |
    | numbered backreference | a pattern             | (a)\1          | {"type":"object","properties":{"s":{"type":"string","pattern":"(a)\\1"}}}      |
    | named backreference   | a pattern              | (?<n>a)\k<n>   | {"type":"object","properties":{"s":{"type":"string","pattern":"(?<n>a)\\k<n>"}}} |
    | look-ahead            | a patternProperties key | ^(?=x)        | {"type":"object","patternProperties":{"^(?=x)":{"type":"string"}}}             |
```
The regex column gives each regular expression as it reads after JSON unescaping.
```gherkin
Scenario Outline: C001-TS-03053 — The regular expression <regex> without look-around or backreference is accepted
  Given an options builder with valid settings otherwise
  When the developer registers the custom tool "pat_tool" with a string property "s" whose pattern is the regular expression <regex> and builds the options
  Then building succeeds

  Examples:
    | regex            |
    | ^[a-z]+$         |
    | ^\d{3}-\d{4}$    |
    | ^(?:ab)+$        |
    | ^\(\?=x\)$       |
```
The last row writes the characters of a look-ahead as escaped literals, which the engine accepts.
```gherkin
@mock-model
Scenario: C001-TS-03054 — A nested-quantifier pattern checks a hostile input in linear time
  Given the custom tool "pat_tool" with a string property "s" whose pattern is the regular expression ^(a+)+$
  And response 1 holds a "pat_tool" call whose input "s" is 100 000 characters "a" followed by "!"
  When the developer runs query() with the prompt "Use the tool"
  Then request 2 holds an error tool result for that call that describes the validation failure, and the "pat_tool" handler did not run
  And request 2 was sent less than 1 s after response 1 was complete
```
A backtracking engine needs exponential time for this input; the linear-time engine of
C001-REQ-0326 bounds it (C001-ADR-004 item 6).

## C001-REQ-0304 — Reject tool input that fails its schema

#### C001-AC-0304.1 — Input that fails the schema gets an error tool result and the tool does not run
```gherkin
@mock-model
Scenario: C001-TS-03007 — Wrong type for a custom tool field
  Given response 1 is the "lookup_order" call "toolu_01" with input {"order_id": 42}
  When the developer runs query() with the prompt "Find order 42"
  Then request 2 holds an error tool result for "toolu_01" whose text names "order_id"
  And the "lookup_order" handler ran 0 times
```
```gherkin
@mock-model
Scenario: C001-TS-03008 — Missing required field of a built-in tool
  Given a file "<cwd>/notes.txt" and response 1 is the Read call "toolu_02" with input {}
  When the developer runs query() with the prompt "Read the notes"
  Then request 2 holds an error tool result for "toolu_02" that describes the missing "file_path"
```
```gherkin
@mock-model
Scenario Outline: C001-TS-03009 — Hostile input <input> is refused without running the tool
  Given response 1 is the "lookup_order" call "toolu_03" with input <input>
  When the developer runs query() with the prompt "Find the order"
  Then request 2 holds an error tool result for "toolu_03"
  And the "lookup_order" handler ran 0 times and the session ends with a result message

  Examples:
    | input                                                     |
    | the JSON string "rm -rf /"                                |
    | an object nested 10 000 levels deep                       |
    | {"order_id": null}                                        |
```

## C001-REQ-0305 — Run a tool call only after validation and approval

#### C001-AC-0305.1 — A call runs only when its input is valid and the permission engine allowed it
```gherkin
@mock-model
Scenario: C001-TS-03010 — Valid and allowed
  Given response 1 is the "lookup_order" call with input {"order_id": "7"}
  When the developer runs query() with the prompt "Find order 7"
  Then the "lookup_order" handler ran exactly once
  And request 2 holds the tool result "Order 7"
```
```gherkin
@mock-model
Scenario: C001-TS-03011 — Valid but denied by a rule
  Given a deny rule "lookup_order" and response 1 is the "lookup_order" call "toolu_04" with input {"order_id": "7"}
  When the developer runs query() with the prompt "Find order 7"
  Then the "lookup_order" handler ran 0 times
  And request 2 holds an error tool result for "toolu_04" and the result message lists a permission denial for "lookup_order"
```
```gherkin
@mock-model
Scenario: C001-TS-03012 — Invalid input never reaches the permission engine
  Given no rule for "lookup_order", a permission callback that counts its calls, and response 1 is a "lookup_order" call with input {"order_id": 42}
  When the developer runs query() with the prompt "Find order 42"
  Then the permission callback was called 0 times and the handler ran 0 times
  And request 2 holds an error tool result describing the validation failure
```
```gherkin
@mock-model
Scenario: C001-TS-03013 — Denied at the prompt
  Given no rule for "lookup_order", a permission callback that denies every call, and response 1 is a "lookup_order" call with input {"order_id": "7"}
  When the developer runs query() with the prompt "Find order 7"
  Then the permission callback was called once and the handler ran 0 times
```

## C001-REQ-0306 — Return a handler's content to the model

#### C001-AC-0306.1 — The handler's text and image blocks reach the model in order, with the error flag when marked
```gherkin
@mock-model
Scenario: C001-TS-03014 — Text, image, text
  Given the "lookup_order" handler returns the text "Order 7", a base64 image of media type "image/png" with data "iVBORw0KGgoAAAAN", and the text "end"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then request 2 holds a tool result whose content is the text "Order 7", an image with source type "base64", media type "image/png" and data "iVBORw0KGgoAAAAN", and the text "end", in that order
  And the tool result has no error flag set
```
```gherkin
@mock-model
Scenario: C001-TS-03015 — A result marked as an error
  Given the "lookup_order" handler returns the text "Order not found" marked as an error
  When the model calls "lookup_order" with input {"order_id": "999"} in response 1
  Then request 2 holds a tool result with the text "Order not found" and the error flag set
```

## C001-REQ-0307 — Turn a handler error into an error result

#### C001-AC-0307.1 — A handler's error value becomes an error tool result with the error's display text
```gherkin
@mock-model
Scenario: C001-TS-03016 — Handler returns an error
  Given the "lookup_order" handler returns an error whose display message is "database unavailable"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then request 2 holds a tool result with the error flag set and the text "database unavailable"
  And the result message has subtype "success"
```

## C001-REQ-0308 — Contain a handler panic

#### C001-AC-0308.1 — A panicking handler gives an error tool result stating the tool failed
```gherkin
@mock-model
Scenario: C001-TS-03017 — Handler panics
  Given the "lookup_order" handler panics with the message "boom"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then request 2 holds a tool result with the error flag set that states the tool "lookup_order" failed
  And the result message has subtype "success" and the test process is still running
```
```gherkin
@mock-model
Scenario: C001-TS-03018 — A panic does not disturb a concurrent call
  Given a read-only custom tool "ro_boom" whose handler panics, and response 1 holds the calls "ro_boom" and "ro_sleep" waiting 100 ms
  When the developer runs query() with the prompt "Run both"
  Then request 2 holds an error tool result for "ro_boom" and the normal tool result of "ro_sleep"
```

## C001-REQ-0309 — Save images of an unsupported media type

#### C001-AC-0309.1 — An image of another media type is saved to session storage and replaced by its path
```gherkin
@mock-model
Scenario Outline: C001-TS-03019 — A <media_type> image is saved
  Given the "lookup_order" handler returns one base64 image of media type "<media_type>"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then a file in the session's storage holds the decoded image bytes
  And request 2 holds a tool result with a text block holding that file's path and no image block

  Examples:
    | media_type    |
    | image/bmp     |
    | image/svg+xml |
    | image/tiff    |
```
```gherkin
@mock-model
Scenario: C001-TS-03020 — With persistence off the image goes to the per-query directory
  Given session persistence is off and the "lookup_order" handler returns one base64 image of media type "image/bmp"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then the saved file lies in the per-query temporary directory of C001-REQ-0926
```
```gherkin
@mock-model
Scenario: C001-TS-03021 — A hostile media type cannot place the file elsewhere
  Given the "lookup_order" handler returns one base64 image of media type "image/../../../evil"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then the saved file lies inside the session's storage directory
  And no file was created outside that directory
```

## C001-REQ-0310 — Keep the turn going after a tool error

#### C001-AC-0310.1 — An error tool result does not end the turn
```gherkin
@mock-model
Scenario: C001-TS-03022 — The model sees the error and finishes
  Given the "lookup_order" handler returns an error, response 1 is a "lookup_order" call and response 2 is text "Sorry" with stop reason "end_turn"
  When the developer runs query() with the prompt "Find order 7"
  Then the mock model client received exactly 2 requests
  And the result message has subtype "success", terminal reason "completed" and result text "Sorry"
```
```gherkin
@mock-model
Scenario: C001-TS-03023 — Three failing calls in one response
  Given response 1 holds three "lookup_order" calls whose handler returns an error each time
  When the developer runs query() with the prompt "Find three orders"
  Then request 2 holds 3 error tool results
  And the result message has subtype "success"
```

## C001-REQ-0311 — Signal cancellation to a running handler

#### C001-AC-0311.1 — Interrupt, cancel and drop signal cancellation to a running handler
```gherkin
@mock-model
Scenario Outline: C001-TS-03024 — <event> while a handler runs
  Given a "ro_sleep" call waiting 60 000 ms runs in a Client session, its handler holding a drop guard and awaiting its ToolContext::cancelled() future in a select with the wait
  When <event>
  Then the handler's ToolContext::cancelled() future completes within 1 s
  And the handler's drop guard is dropped after that completion, showing the runtime dropped the handler's future

  Examples:
    | event                                      |
    | the developer interrupts the turn          |
    | the developer cancels the session          |
    | the developer drops the message stream     |
    | the developer drops the Client             |
```

## C001-REQ-0312 — Offer the slice's built-in tools by default

#### C001-AC-0312.1 — Without a tool selection the eight built-in tools are available
```gherkin
@mock-model
Scenario: C001-TS-03025 — Default tool set
  Given no tool selection and the custom tool "lookup_order"
  When the developer runs query() with the prompt "Hi"
  Then the tool definitions of request 1 are exactly Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch and lookup_order
  And the init message lists the same tool names
```

## C001-REQ-0313 — Apply an explicit tool selection

#### C001-AC-0313.1 — An explicit selection gives exactly the listed built-ins plus every custom tool
```gherkin
@mock-model
Scenario Outline: C001-TS-03026 — Selection <selection>
  Given the tool selection <selection> and the custom tool "lookup_order"
  When the developer runs query() with the prompt "Hi"
  Then the tool definitions of request 1 are exactly <tools>

  Examples:
    | selection          | tools                       |
    | ["Read", "Grep"]   | Read, Grep and lookup_order |
    | []                 | lookup_order                |
```

## C001-REQ-0314 — Reject unknown names in the tool selection

#### C001-AC-0314.1 — A selection naming a non-slice tool is a typed configuration error naming it
```gherkin
Scenario Outline: C001-TS-03027 — Selection with "<name>"
  Given an options builder with the custom tool "lookup_order" and valid settings otherwise
  When the developer sets the tool selection ["Read", "<name>"] and builds the options
  Then building returns the typed configuration error naming "<name>"

  Examples:
    | name         |
    | NotebookEdit |
    | Agent        |
    | read         |
    | lookup_order |
```

## C001-REQ-0315 — Keep allow rules from adding tools

#### C001-AC-0315.1 — An allow rule for an excluded built-in tool does not make it available
```gherkin
@mock-model
Scenario: C001-TS-03028 — Allow rules for Bash and Write with a Read-only selection
  Given the tool selection ["Read"] and the allow rules "Bash(git status)" and "Write"
  When the developer runs query() with the prompt "Hi"
  Then the tool definitions of request 1 hold Read and no Bash or Write definition
  And the init message lists no Bash or Write tool
```

## C001-REQ-0316 — Answer calls to unavailable tools

#### C001-AC-0316.1 — A call to an unavailable tool gets an error tool result naming it and runs nothing
```gherkin
@mock-model
Scenario: C001-TS-03029 — Model calls an excluded built-in tool
  Given the tool selection ["Read"] and response 1 is the Bash call "toolu_05" with input {"command": "touch <cwd>/marker"}
  When the developer runs query() with the prompt "Make a marker"
  Then request 2 holds an error tool result for "toolu_05" whose text names "Bash"
  And the file "<cwd>/marker" does not exist
```
```gherkin
@mock-model
Scenario Outline: C001-TS-03030 — Model calls the unknown tool "<name>"
  Given response 1 is a call "toolu_06" of the tool "<name>"
  When the developer runs query() with the prompt "Go"
  Then request 2 holds an error tool result for "toolu_06" whose text names "<name>"
  And the "lookup_order" handler ran 0 times

  Examples:
    | name          |
    | DeleteAll     |
    | lookup_order  |
    | mcp__x__y     |
```

Note for TS-03030: the second row names `lookup_order ` with a trailing space; the
test passes that exact string as the tool name.

## C001-REQ-0317 — Use the reference tool names

#### C001-AC-0317.1 — Built-in tools carry the reference names everywhere
```gherkin
@mock-model
Scenario Outline: C001-TS-03031 — The tool <name> keeps its name
  Given the tool selection ["<name>"] and the allow rule "<name>"
  When the developer runs query() with the prompt "Hi"
  Then building the options succeeds and request 1 lists a tool definition named exactly "<name>"
  And the init message lists "<name>"

  Examples:
    | name      |
    | Read      |
    | Write     |
    | Edit      |
    | Glob      |
    | Grep      |
    | Bash      |
    | WebFetch  |
    | WebSearch |
```

## C001-REQ-0318 — Run consecutive read-only calls concurrently

#### C001-AC-0318.1 — Consecutive read-only calls overlap; mutating calls run alone, in response order
```gherkin
@mock-model
Scenario: C001-TS-03032 — Mixed response of five calls
  Given response 1 holds, in order, "ro_sleep" A, "ro_sleep" B, "rw_sleep" C, "ro_sleep" D and "ro_sleep" E, each waiting 200 ms
  When the developer runs query() with the prompt "Run five"
  Then the run intervals of A and B overlap
  And C starts after A and B have both ended, D and E start after C has ended, and the run intervals of D and E overlap
```
```gherkin
@mock-model
Scenario: C001-TS-03033 — Two consecutive mutating calls never overlap
  Given response 1 holds two "rw_sleep" calls, each waiting 200 ms
  When the developer runs query() with the prompt "Run two"
  Then the second call starts after the first call has ended
```

## C001-REQ-0319 — Classify the built-in tools

#### C001-AC-0319.1 — Read, Glob, Grep, WebFetch and WebSearch run as read-only; Write, Edit and Bash as mutating
```gherkin
@mock-model
Scenario Outline: C001-TS-03034 — Two consecutive <tool> calls
  Given the test harness delays the execution of every built-in tool call by 300 ms and records its start and end times
  And response 1 holds two consecutive approved <tool> calls
  When the developer runs query() with the prompt "Run two"
  Then the run intervals of the two calls <relation>

  Examples:
    | tool      | relation                            |
    | Read      | overlap                             |
    | Glob      | overlap                             |
    | Grep      | overlap                             |
    | WebFetch  | overlap                             |
    | WebSearch | overlap                             |
    | Write     | do not overlap                      |
    | Edit      | do not overlap                      |
    | Bash      | do not overlap                      |
```
```gherkin
@oracle
Scenario: C001-TS-03035 — Read-only Bash scheduling compared with the reference
  Given the SDK and the oracle receive the same prompt that makes the model run "sleep 1 && echo a" and "sleep 1 && echo b" as two Bash calls in one response
  When both runs end
  Then the SDK's wall-clock time for the two calls is compared with the oracle's
  And whether the oracle ran them concurrently is recorded as a match or as a parity note
```

## C001-REQ-0320 — Schedule custom tools by their read-only declaration

#### C001-AC-0320.1 — Only custom tools declared read-only run concurrently
```gherkin
@mock-model
Scenario Outline: C001-TS-03036 — Two calls of a custom tool <declaration>
  Given response 1 holds two consecutive calls of the custom tool "<tool>", each waiting 200 ms
  When the developer runs query() with the prompt "Run two"
  Then the run intervals of the two calls <relation>

  Examples:
    | declaration              | tool     | relation       |
    | declared read-only       | ro_sleep | overlap        |
    | without a declaration    | rw_sleep | do not overlap |
```

## C001-REQ-0321 — Spill oversized tool results

#### C001-AC-0321.1 — A result text over 50,000 characters is spilled with a 2,000-character preview and the path
```gherkin
@mock-model
Scenario Outline: C001-TS-03037 — Custom tool result of <length> characters of "<char>"
  Given the "lookup_order" handler returns a text of <length> characters, each "<char>"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then <outcome>

  Examples:
    | length | char | outcome                                                                                                             |
    | 50001  | a    | a spill file in the session's storage holds all 50001 characters and request 2's tool result is the first 2000 characters followed by that file's path |
    | 50000  | a    | request 2's tool result holds all 50000 characters and no spill file exists                                          |
    | 50001  | é    | the spill file holds all 50001 characters and the preview holds exactly the first 2000 characters                    |
```
```gherkin
@mock-model
Scenario: C001-TS-03038 — With persistence off the spill file goes to the per-query directory
  Given session persistence is off and the "lookup_order" handler returns a text of 60000 characters
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then the spill file lies in the per-query temporary directory of C001-REQ-0926
```
```gherkin
@mock-model
Scenario Outline: C001-TS-03047 — A <tool> result of <length> characters
  Given the working directory holds <fixture>
  When the model calls <call> in response 1
  Then <outcome>

  Examples:
    | tool | length | fixture                                                              | call                                                                 | outcome |
    | Grep | 60000  | text files whose lines containing "needle" total 60000 characters in content mode | Grep with pattern "needle", output mode "content" and no head_limit | a spill file in the session's storage holds the full result text and request 2's tool result is its first 2000 characters followed by that file's path |
    | Read | 60000  | the 60000-character ASCII file "big.txt" of 1200 lines (under 256 KB and 25 000 estimated tokens) | Read on "big.txt" with no offset or limit                            | request 2's tool result holds all 1200 lines and no spill file exists |
```

## C001-REQ-0322 — Bound Bash output

#### C001-AC-0322.1 — Bash output over 30,000 (success) or 10,000 (failure) characters is spilled with a head-and-tail excerpt
```gherkin
@mock-model
Scenario Outline: C001-TS-03039 — Bash output of <length> characters with exit status <status>
  Given an allow rule "Bash" and response 1 is a Bash call printing <length> characters and exiting with status <status>
  When the developer runs query() with the prompt "Run it"
  Then <outcome>

  Examples:
    | length | status | outcome                                                                                                                    |
    | 30001  | 0      | a spill file holds the full output and request 2's tool result holds a head-and-tail excerpt of at most 30000 characters followed by the file's path |
    | 30000  | 0      | request 2's tool result holds the full output and no spill file exists                                                       |
    | 10001  | 1      | a spill file holds the full output and request 2's tool result holds a head-and-tail excerpt of at most 10000 characters followed by the file's path |
    | 10000  | 1      | request 2's tool result holds the full output and no spill file exists                                                       |
```
```gherkin
@mock-model
Scenario: C001-TS-03048 — A diff that exits with status 1 uses the success limit
  Given an allow rule "Bash", two files "a.txt" and "b.txt" whose diff output is 20000 characters long
  And response 1 is the Bash call "diff a.txt b.txt", which exits with status 1
  When the developer runs query() with the prompt "Compare"
  Then request 2's tool result holds the full 20000-character output and has no error flag
  And no spill file exists
```

## C001-REQ-0323 — Cap a Bash spill file at 64 MiB

#### C001-AC-0323.1 — Bash output over 64 MiB is truncated at 64 MiB and the truncation is stated
```gherkin
@mock-model
Scenario Outline: C001-TS-03040 — Bash output of <size>
  Given an allow rule "Bash" and response 1 is a Bash call that writes <size> to standard output
  When the developer runs query() with the prompt "Dump it"
  Then the spill file is <file_size> bytes long
  And request 2's tool result <statement>

  Examples:
    | size              | file_size | statement                      |
    | 64 MiB plus 1 KiB | 67108864  | states that the output was truncated |
    | exactly 64 MiB    | 67108864  | states no truncation           |
```

## C001-REQ-0324 — Let the model read its spill files

#### C001-AC-0324.1 — Read of a current-session spill file is allowed unless a deny rule matches
```gherkin
@mock-model
Scenario: C001-TS-03041 — Reading back a spill file without a prompt
  Given permission mode "default", no Read rule, a permission callback that counts its calls, and an earlier tool result spilled to the file P of the current session
  When the model calls Read on P
  Then the permission callback was called 0 times
  And the tool result holds the content of P
```
```gherkin
@mock-model
Scenario: C001-TS-03042 — A deny rule still wins
  Given a deny rule "Read(~/.oxigent/**)" and an earlier tool result spilled to the file P of the current session under "~/.oxigent/"
  When the model calls Read on P
  Then the tool result is an error stating a permission denial
  And the result message lists a permission denial for Read
```
```gherkin
@mock-model
Scenario Outline: C001-TS-03043 — <target> is not auto-allowed
  Given permission mode "default", no Read rule and a permission callback that denies every call
  When the model calls Read on <target>
  Then the permission callback was called once
  And the tool result is an error stating a permission denial

  Examples:
    | target                                                         |
    | a spill file of another session                                |
    | the path "<spill dir of the current session>/../other/x.txt"   |
```
```gherkin
@mock-model
Scenario: C001-TS-03049 — An ask rule does not stop the read-back of a spill file
  Given permission mode "default", the ask rule "Read", a permission callback that counts its calls, and an earlier tool result spilled to the file P of the current session
  When the model calls Read on P
  Then the permission callback was called 0 times
  And the tool result holds the content of P
```
The approval is step 1a of the decision order of C001-REQ-0715: after deny rules (TS-03042),
before ask rules.

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-0301 | TS-03001 | TS-03002, TS-03044 | n/a: no limit value | n/a: invalid tools are C001-REQ-0302 and C001-REQ-0303 | n/a | n/a: fixed per session | n/a: tool definitions are the developer's |
| C001-REQ-0302 | TS-03003 | TS-03004 | TS-03003, TS-03004, TS-03046 | TS-03003 | n/a | TS-03003 | TS-03003 |
| C001-REQ-0303 | TS-03005 | TS-03006, TS-03045 | TS-03006, TS-03046 | TS-03005 | n/a | n/a: options are built once | TS-03005 |
| C001-REQ-0325 | TS-03050 | TS-03051 | TS-03050, TS-03051 | TS-03050 | n/a | n/a: options are built once | TS-03050, TS-03051 |
| C001-REQ-0326 | TS-03052 | TS-03053 | TS-03053 | TS-03052 | n/a | n/a: options are built once | TS-03054 |
| C001-REQ-0304 | TS-03007 | TS-03008 | TS-03009 | TS-03007 | n/a: approval order is C001-REQ-0305 | n/a: per call | TS-03009 |
| C001-REQ-0305 | TS-03010 | TS-03013 | TS-03012 | TS-03012 | TS-03011, TS-03013 | n/a: per call | TS-03012 |
| C001-REQ-0306 | TS-03014 | TS-03015 | TS-03014 | TS-03015 | n/a | n/a: per call | n/a: other media types are C001-REQ-0309 |
| C001-REQ-0307 | TS-03016 | n/a: one rule | n/a: no limit value | TS-03016 | n/a | n/a: per call | n/a: secrets in handler errors are the developer's |
| C001-REQ-0308 | TS-03017 | n/a: one rule | n/a: no limit value | TS-03017 | n/a | TS-03018 | TS-03017 |
| C001-REQ-0309 | TS-03019 | TS-03020 | TS-03019 | n/a: storage failures are C001-REQ-0145 | n/a | n/a: per call | TS-03021 |
| C001-REQ-0310 | TS-03022 | TS-03023 | TS-03023 | TS-03022 | n/a | TS-03018 | n/a: no external input |
| C001-REQ-0311 | TS-03024 | TS-03024 | n/a: timing limit is C001-NFR-002 | n/a: cancellation is the stop path | n/a | n/a: covered by C001-REQ-0137 TS-01072 | n/a: no external input |
| C001-REQ-0312 | TS-03025 | n/a: one rule | n/a: no limit value | n/a: no failure path | n/a: approval is C001-CAP-07 | n/a: fixed per session | n/a: no external input |
| C001-REQ-0313 | TS-03026 | TS-03026 | TS-03026 | n/a: unknown names are C001-REQ-0314 | n/a | n/a: fixed per session | n/a: selection is the developer's |
| C001-REQ-0314 | TS-03027 | TS-03027 | TS-03027 | TS-03027 | n/a | n/a: options are built once | TS-03027 |
| C001-REQ-0315 | TS-03028 | n/a: one rule | n/a: no limit value | n/a: no failure path | TS-03028 | n/a: fixed per session | TS-03028 |
| C001-REQ-0316 | TS-03029 | TS-03030 | TS-03030 | TS-03029 | TS-03029 | n/a: per call | TS-03030 |
| C001-REQ-0317 | TS-03031 | n/a: one rule | n/a: closed name set | n/a: wrong names are C001-REQ-0314 | n/a | n/a: fixed names | n/a: no external input |
| C001-REQ-0318 | TS-03032 | TS-03033 | TS-03033 | n/a: failing calls are C001-REQ-0310 | n/a | TS-03032 | n/a: no external input |
| C001-REQ-0319 | TS-03034 | TS-03035 | n/a: closed tool set | n/a: no failure path | n/a | TS-03034 | n/a: no external input |
| C001-REQ-0320 | TS-03036 | TS-03036 | n/a: two values | n/a: no failure path | n/a | TS-03036 | n/a: declaration is the developer's |
| C001-REQ-0321 | TS-03037 | TS-03038, TS-03047 | TS-03037, TS-03047 | n/a: storage failures are C001-REQ-0145 | n/a | n/a: per call | TS-03037 |
| C001-REQ-0322 | TS-03039 | TS-03048 | TS-03039 | TS-03039 | n/a | n/a: per call | n/a: oversized output is C001-REQ-0323 |
| C001-REQ-0323 | TS-03040 | n/a: one rule | TS-03040 | n/a: no failure path | n/a | n/a: per call | TS-03040 |
| C001-REQ-0324 | TS-03041 | TS-03042, TS-03049 | TS-03043 | TS-03042 | TS-03041, TS-03042, TS-03049 | n/a: per call | TS-03043 |

Column authorization: n/a where no cell reason is given, because the tool framework has no roles;
the permission engine (C001-CAP-07) is the approval authority and appears here where a
requirement depends on it.
