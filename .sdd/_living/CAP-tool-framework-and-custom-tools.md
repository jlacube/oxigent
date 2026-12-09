---
capability: tool-framework-and-custom-tools
inventory_only: false
updated: 2026-12-09
---
# CAP-tool-framework-and-custom-tools — Living specification

## Requirements

### C001-REQ-0301 — Offer registered custom tools to the model
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the developer registers a custom tool with a name, a description, a JSON Schema for its input and an async handler on a query's options or on a `Client`, THE SDK SHALL include the tool's name, description and input schema in the tool definitions of every model request of the session.
- **Rationale:** F-11 kept in part through the RC-10 tool trait (C001-DEC-005). Declared through the `Tool` trait or the `tool()` closure constructor (C001-IF-001 §7), following the C001-OA-002 design points; the closure form settles C001-AS-03. Tool framework: C001-COMP-004.
- **Stories:** C001-US-0301
- **Priority:** Must
- **Acceptance:** C001-AC-0301.1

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

### C001-REQ-0302 — Validate custom tool names
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a custom tool's name does not match `^[a-zA-Z0-9_-]{1,64}$`, equals the name of another registered custom tool, or equals a built-in tool name of C001-REQ-0317, THEN THE SDK SHALL reject the options with a typed configuration error that names the tool.
- **Rationale:** Tool names are the exact strings used in permission rules (C001-R-003 §B), so they are unique; the pattern is the Messages API tool-name rule recorded in C001-IF-012 §2 and C001-IF-014 §3, re-checked at the opt-in oracle run (C001-AS-01). Codes ERR-CFG-006 to ERR-CFG-008 ([errors.md](../../50-interfaces/errors.md) §1).
- **Parity note:** The reference exposes custom tools as `mcp__<server>__<tool>` through an in-process MCP server (F-11); here a custom tool keeps its bare name. The MCP form is later (RC-37).
- **Stories:** C001-US-0301
- **Priority:** Must
- **Acceptance:** C001-AC-0302.1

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

### C001-REQ-0303 — Validate custom tool input schemas
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a custom tool's input schema is not a JSON object whose top-level `type` is `object`, has a `$schema` value other than the JSON Schema 2020-12 or draft-07 meta-schema URI, or does not compile under its dialect (2020-12 when `$schema` is absent), THEN THE SDK SHALL reject the options with a typed configuration error that names the tool.
- **Rationale:** RC-10 (registry of named tools with JSON-Schema input); constitution Principle 5. Dialect rules, meta-schema URIs and the handling of unknown keywords: C001-IF-012 §2; draft-07 is accepted for schemas generated by older tools. Code ERR-CFG-009 ([errors.md](../../50-interfaces/errors.md) §1). Call input is validated in the same dialect (C001-REQ-0304). Two further rejections with the same code come from C001-ADR-004, recorded under Q-specrev-01 (20-plan questions-log Round 4): an external `$ref` (item 5, C001-REQ-0325) and a pattern that needs look-around or backreferences (item 6, C001-REQ-0326).
- **Parity note:** The reference drops a tool whose schema it cannot convert and emits the warning `CLAUDE_SDK_MCP_TOOL_SCHEMA_UNCONVERTIBLE` (F-11); here the options are rejected.
- **Stories:** C001-US-0301
- **Priority:** Must
- **Acceptance:** C001-AC-0303.1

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

### C001-REQ-0325 — Reject an external schema reference without fetching it
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a custom tool's input schema holds a `$ref` whose target lies outside that schema (an external `$ref`, C001-IF-012 §2), THEN THE SDK SHALL reject the options with a typed configuration error that names the tool, without a network request or a file read for that reference.
- **Rationale:** C001-ADR-004 item 5, recorded under Q-specrev-01 (20-plan questions-log Round 4): `$ref` values resolve in memory only, and no validator performs network or file access. A developer's schema therefore cannot make the SDK open a connection that no user approved (C001-NFR-006, C001-CON-05) or read a local file. Code ERR-CFG-009 ([errors.md](../../50-interfaces/errors.md) §1), as for C001-REQ-0303.
- **Stories:** C001-US-0301
- **Priority:** Must
- **Acceptance:** C001-AC-0325.1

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

### C001-REQ-0326 — Reject a schema pattern that needs look-around or backreferences
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a regular expression of a `pattern` keyword or of a `patternProperties` key in a custom tool's input schema uses look-around or a backreference, THEN THE SDK SHALL reject the options with a typed configuration error that names the tool and that regular expression.
- **Rationale:** C001-ADR-004 item 6, recorded under Q-specrev-01 (20-plan questions-log Round 4): schema patterns run on a linear-time regular-expression engine, so matching model-produced tool input cannot take exponential time; that engine offers neither look-around nor backreferences. The C001-T-003 check found the engine option in the chosen validator (`docs/dependencies.md`, C001-ADR-004 section). Code ERR-CFG-009 ([errors.md](../../50-interfaces/errors.md) §1); the reason names the pattern.
- **Parity note:** JSON Schema patterns are ECMA-262 regular expressions, which allow look-around and backreferences, and the reference runs on a JavaScript engine that supports them; it drops only a schema it cannot convert (F-11). Here a schema with such a pattern is rejected.
- **Stories:** C001-US-0301
- **Priority:** Must
- **Acceptance:** C001-AC-0326.1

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

### C001-REQ-0304 — Reject tool input that fails its schema
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the input of a tool call does not validate against the tool's input schema, THEN THE SDK SHALL answer the call with an error tool result that describes the validation failure, without running the tool.
- **Rationale:** RC-10 (input validated before the handler runs); applies to built-in and custom tools.
- **Stories:** C001-US-0301
- **Priority:** Must
- **Acceptance:** C001-AC-0304.1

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

### C001-REQ-0305 — Run a tool call only after validation and approval
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL run a tool call only after its input has validated against the tool's input schema and the permission engine (C001-CAP-07) has allowed the call.
- **Rationale:** F-11 (custom tools pass the permission engine like built-in tools); RC-24. A denial reaches the model as an error tool result (C001-CAP-07).
- **Stories:** C001-US-0301, C001-US-0102
- **Priority:** Must
- **Acceptance:** C001-AC-0305.1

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

### C001-REQ-0306 — Return a handler's content to the model
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a custom tool handler returns a result, THE SDK SHALL send the model a tool result holding the returned text and image blocks in the returned order, images as base64 data with their media type, with the error flag set when the handler marked the result as an error.
- **Rationale:** F-11 result content (text; base64 images with a MIME type; `isError`). Audio, resource and resource-link content are MCP-bound and later (story C001-US-0302).
- **Stories:** C001-US-0302
- **Priority:** Must
- **Acceptance:** C001-AC-0306.1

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

### C001-REQ-0307 — Turn a handler error into an error result
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a custom tool handler returns an error value, THE SDK SHALL send the model an error tool result whose text is the error's display message.
- **Rationale:** F-11, F-14 (an uncaught handler failure becomes an error result with its message); in Rust the handler returns a `Result` (constitution Principle 5).
- **Stories:** C001-US-0302, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0307.1

#### C001-AC-0307.1 — A handler's error value becomes an error tool result with the error's display text
```gherkin
@mock-model
Scenario: C001-TS-03016 — Handler returns an error
  Given the "lookup_order" handler returns an error whose display message is "database unavailable"
  When the model calls "lookup_order" with input {"order_id": "7"} in response 1
  Then request 2 holds a tool result with the error flag set and the text "database unavailable"
  And the result message has subtype "success"
```

### C001-REQ-0308 — Contain a handler panic
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a custom tool handler panics, THEN THE SDK SHALL send the model an error tool result stating that the tool failed.
- **Rationale:** Constitution Principle 5 (C001-REQ-0146); story C001-US-0302 asks for the behaviour on a handler panic. The turn goes on (C001-REQ-0310).
- **Parity note:** JavaScript has no panic; the nearest reference behaviour is the thrown-exception rule of F-11, which this matches.
- **Stories:** C001-US-0302, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0308.1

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

### C001-REQ-0309 — Save images of an unsupported media type
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a custom tool handler returns an image whose media type is not `image/png`, `image/jpeg`, `image/gif` or `image/webp`, THEN THE SDK SHALL save the image to a file in the session's storage and send a text block holding that file's path in the image's place.
- **Rationale:** F-11 (images of other types are saved to disk and the path is sent as text). Session storage: C001-CAP-09; with persistence off, the location of C001-REQ-0926.
- **Stories:** C001-US-0302
- **Priority:** Should
- **Acceptance:** C001-AC-0309.1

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

### C001-REQ-0310 — Keep the turn going after a tool error
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL NOT end a turn because a tool call ended with an error tool result.
- **Rationale:** F-14 (tool failures do not fail the query); story C001-US-0302 (the model reacts to the failure).
- **Stories:** C001-US-0302, C001-US-0109
- **Priority:** Must
- **Acceptance:** C001-AC-0310.1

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

### C001-REQ-0311 — Signal cancellation to a running handler
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a turn is interrupted or cancelled, or its session dropped, while a custom tool handler runs, THE SDK SHALL signal cancellation to that handler.
- **Rationale:** RC-09; C001-REQ-0137, C001-REQ-0140, C001-REQ-0141. The signal is `ToolContext::cancelled()` completing, after which the runtime drops the handler's future (C001-IF-001 §7).
- **Stories:** C001-US-0302, C001-US-0108
- **Priority:** Must
- **Acceptance:** C001-AC-0311.1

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

### C001-REQ-0312 — Offer the slice's built-in tools by default
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets no tool selection, THE SDK SHALL make the built-in tools Read, Write, Edit, Glob, Grep, Bash, WebFetch and WebSearch available to the model.
- **Rationale:** F-13 kept for the slice's tools (C001-DEC-005); the web tools are in the default set and every call is permission-gated (C001-DEC-006). An available tool is in the tool definitions sent to the model and in the init message (C001-REQ-0119).
- **Stories:** C001-US-0303
- **Priority:** Must
- **Acceptance:** C001-AC-0312.1

#### C001-AC-0312.1 — Without a tool selection the eight built-in tools are available
```gherkin
@mock-model
Scenario: C001-TS-03025 — Default tool set
  Given no tool selection and the custom tool "lookup_order"
  When the developer runs query() with the prompt "Hi"
  Then the tool definitions of request 1 are exactly Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch and lookup_order
  And the init message lists the same tool names
```

### C001-REQ-0313 — Apply an explicit tool selection
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE the developer sets the tool selection to a list of built-in tool names, THE SDK SHALL make exactly the listed built-in tools available, together with every registered custom tool.
- **Rationale:** F-13 (`tools` sets availability; an empty list removes every built-in tool and leaves custom tools).
- **Stories:** C001-US-0303
- **Priority:** Must
- **Acceptance:** C001-AC-0313.1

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

### C001-REQ-0314 — Reject unknown names in the tool selection
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the tool selection names a tool that is not one of the built-in tools of C001-REQ-0317, THEN THE SDK SHALL reject the options with a typed configuration error that names it.
- **Rationale:** Constitution Principle 5.
- **Parity note:** The reference accepts the names of its other built-in tools (NotebookEdit, Agent, Skill and others, F-13); those tools are later, so their names are rejected here.
- **Stories:** C001-US-0303
- **Priority:** Must
- **Acceptance:** C001-AC-0314.1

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

### C001-REQ-0315 — Keep allow rules from adding tools
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** optional-feature
- **Statement:** WHERE an allow rule names a built-in tool that the tool selection excludes, THE SDK SHALL keep that tool out of the model's tool definitions.
- **Rationale:** F-12, F-13 (availability differs from auto-approval; the allow list is not a whitelist). Removal of a tool by a bare-name deny rule: C001-US-0703.
- **Stories:** C001-US-0303
- **Priority:** Must
- **Acceptance:** C001-AC-0315.1

#### C001-AC-0315.1 — An allow rule for an excluded built-in tool does not make it available
```gherkin
@mock-model
Scenario: C001-TS-03028 — Allow rules for Bash and Write with a Read-only selection
  Given the tool selection ["Read"] and the allow rules "Bash(git status)" and "Write"
  When the developer runs query() with the prompt "Hi"
  Then the tool definitions of request 1 hold Read and no Bash or Write definition
  And the init message lists no Bash or Write tool
```

### C001-REQ-0316 — Answer calls to unavailable tools
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF the model calls a tool that is not available in the session, THEN THE SDK SHALL answer the call with an error tool result that names the tool, without running anything.
- **Rationale:** RC-10; every tool call gets a result (C001-REQ-0105).
- **Stories:** C001-US-0303
- **Priority:** Must
- **Acceptance:** C001-AC-0316.1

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

### C001-REQ-0317 — Use the reference tool names
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL name the built-in tools `Read`, `Write`, `Edit`, `Glob`, `Grep`, `Bash`, `WebFetch` and `WebSearch` in tool definitions, in the init message, in the tool selection and in permission rules.
- **Rationale:** C001-R-003 §B (tool names are the exact strings of permission rules); F-13. Tool behaviour: C001-CAP-04, C001-CAP-05, C001-CAP-06.
- **Stories:** C001-US-0303
- **Priority:** Must
- **Acceptance:** C001-AC-0317.1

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

### C001-REQ-0318 — Run consecutive read-only calls concurrently
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a model response contains more than one tool call, THE SDK SHALL run each group of consecutive read-only calls concurrently and each mutating call on its own, starting each group or call only after the previous one in the response has finished.
- **Rationale:** F-04 (read-only tools run concurrently, mutating tools sequentially); RC-02. Results keep the call order (C001-REQ-0105).
- **Stories:** C001-US-0304
- **Priority:** Should
- **Acceptance:** C001-AC-0318.1
- **Open items:** C001-R-001 documents no cap on concurrent calls; 20-plan may set one.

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

### C001-REQ-0319 — Classify the built-in tools
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL schedule Read, Glob, Grep, WebFetch and WebSearch calls as read-only and Write, Edit and Bash calls as mutating.
- **Rationale:** F-04 (read-only tools run concurrently); a Bash command can change files, so it runs on its own.
- **Stories:** C001-US-0304
- **Priority:** Should
- **Acceptance:** C001-AC-0319.1
- **Open items:** Whether the reference runs read-only Bash commands concurrently is not documented (C001-R-001 F-04); the differential oracle checks it.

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

### C001-REQ-0320 — Schedule custom tools by their read-only declaration
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** ubiquitous
- **Statement:** THE SDK SHALL schedule the calls of a custom tool as read-only only when the developer declared the tool read-only.
- **Rationale:** F-04, F-11 (custom tools run sequentially unless annotated; only the read-only annotation changes scheduling).
- **Stories:** C001-US-0304
- **Priority:** Should
- **Acceptance:** C001-AC-0320.1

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

### C001-REQ-0321 — Spill oversized tool results
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the text of a tool result from a custom tool or from a built-in tool other than Read and Bash exceeds 50,000 characters, THE SDK SHALL save the full text to a spill file in the session's storage and send the model the first 2,000 characters followed by the spill file's path.
- **Rationale:** RC-10 (result size limits with spill to a file and a 2,000-character preview); F-16 (the reference bounds the output of its MCP tools, which carry its custom tools, at 50,000 characters before saving it to a file). Only two built-in tools set their own output limits: Read (C001-REQ-0404 to C001-REQ-0407, C001-REQ-0453) and Bash (C001-REQ-0322). This rule bounds the results of Write, Edit, Glob, Grep, WebFetch and WebSearch, in addition to the Glob cap of C001-REQ-0434 and Grep paging (C001-REQ-0447). Text form: C001-IF-012 §2. Storage: C001-CAP-09; with persistence off, C001-REQ-0926 and C001-REQ-0927.
- **Parity note:** The reference also applies a 25,000-token bound (F-16); here only characters count.
- **Stories:** C001-US-0305
- **Priority:** Should
- **Acceptance:** C001-AC-0321.1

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

### C001-REQ-0322 — Bound Bash output
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN a Bash command's output exceeds 30,000 characters for a command counted as successful, or 10,000 characters for a failed command, THE SDK SHALL save the full output to a spill file in the session's storage and send the model an excerpt of the output's head and tail within that limit followed by the spill file's path.
- **Rationale:** RC-16 (inline limit of 30,000 characters for a valid result and 10,000 for a failure, as a head-and-tail excerpt); RC-10 (larger results saved under the session directory). Which exit statuses count as successful: C001-REQ-0506 (RC-16). Excerpt form: C001-IF-012 §9.
- **Stories:** C001-US-0305
- **Priority:** Should
- **Acceptance:** C001-AC-0322.1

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

### C001-REQ-0323 — Cap a Bash spill file at 64 MiB
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Bash command's output exceeds 64 MiB, THEN THE SDK SHALL truncate its spill file at 64 MiB and state the truncation in the tool result.
- **Rationale:** RC-10 (spilled Bash output truncated at 64 MiB).
- **Stories:** C001-US-0305
- **Priority:** Should
- **Acceptance:** C001-AC-0323.1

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

### C001-REQ-0324 — Let the model read its spill files
- **Source:** CHG-001, archived 2026-12-09
- **Pattern:** event-driven
- **Statement:** WHEN the model calls Read on a spill file of the current session, THE SDK SHALL allow the call unless a deny rule matches it.
- **Rationale:** Story C001-US-0305 (the full output is kept where the model can read it); spill files lie outside the working directory, where a read would otherwise need approval (C001-US-0705). Deny rules keep their precedence (F-12, RC-24). The approval is step 1a of the decision order, after deny rules and before ask rules (C001-REQ-0715), so an ask rule such as `Read` does not apply to it.
- **Stories:** C001-US-0305
- **Priority:** Should
- **Acceptance:** C001-AC-0324.1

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

## History

| ID | Event | Change | Date | Note |
|---|---|---|---|---|
