# Parity notes

Differences between oxigent and the reference implementations it ports (constitution
Principle 1, DOD-G-07, C001-CON-03).

| Reference | Version |
|---|---|
| TypeScript Claude Agent SDK (`@anthropic-ai/claude-agent-sdk`) | 0.3.332 |
| Claude Code CLI (oracle for `@oracle` scenarios, C001-DOD-013) | 2.1.332 |

Each section lists, for one capability, the behaviour that differs from the reference or the
outcome of an `@oracle` run. Status is `match` or `parity note`.

## C001-CAP-01 — Query API and agent loop

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0103 | An error result is followed by a thrown error carrying the failure text | The stream ends normally after the result; the consumer reads the subtype and `is_error` | parity note | CAP-01 requirements, F-04 |
| C001-REQ-0119 | The init message lists MCP servers, slash commands, skills, plugins, agents, output style, betas, capabilities and `claude_code_version` | Only the facts of this slice; the SDK version takes the place of `claude_code_version` | parity note | CAP-01 requirements |
| C001-REQ-0135 | `maxTurns: 0` means unlimited; `maxBudgetUsd: 0` is rejected | A max-turns limit of 0 is rejected too (ERR-CFG-001) | parity note | F-07 |
| C001-REQ-0136 | Prices only for its own models; no check | A budget with an unpriced model (such as a gateway model) is rejected at build (ERR-CFG-003) | parity note | CAP-01 requirements |
| C001-REQ-0142 | `close()` ends the CLI process at once | The running turn is interrupted and still yields its result; queued messages are discarded | parity note | F-04 |
| C001-REQ-0143, C001-REQ-0144 | One `AbortError` class; other failures are plain errors ("ProcessTransport is not ready for writing") | Typed `Error` variants with stable codes (`SessionClosed`, ERR-SES-003, and the rest of C001-IF-001 §13) | parity note | F-14 |
| C001-REQ-0150, C001-REQ-0151 | CLI-process options; `stderr` and `debug` callbacks forward the child's output | No process options; the in-process runtime delivers diagnostic records to a `DiagnosticSink` (optional `tracing` forwarding) | parity note | F-09 |

## C001-CAP-02 — Model client and authentication

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0203 | No credential options; environment and settings only; Claude Code OAuth and credential store accepted | Options set in code come first; `CLAUDE_CODE_OAUTH_TOKEN` and Claude Code's credential store are not sources | parity note | F-03 |
| C001-REQ-0206 | Starts with `apiKeySource: none` and reports the authentication failure in band | The start fails with `Error::MissingCredential` (ERR-AUTH-001) before any request | parity note | F-03, F-07 |
| C001-REQ-0213, C001-REQ-0214 | Fallback chain in one comma-separated string; a `model_refusal_fallback` message reports the switch | An ordered list; the switch shows in the per-model usage | parity note | F-09, F-32 |
| C001-REQ-0216 | Thinking `display` (`summarized`, `omitted`) | Not carried in this release; adding it later is additive | parity note | F-32 |
| C001-REQ-0241 | — | Redirects from the Messages API are never followed; a 3xx answer is a non-retried API error naming the status | parity note | Q-apiredirect-01 |

## C001-CAP-03 — Tool framework and custom tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0302 | Custom tools exposed as `mcp__<server>__<tool>` through an in-process MCP server | A custom tool keeps its bare name | parity note | F-11 |
| C001-REQ-0303, C001-REQ-0326 | A tool whose schema cannot be converted is dropped with a warning; ECMA-262 patterns with look-around and backreferences work | Options with such a schema are rejected (ERR-CFG-009), look-around and backreferences included; patterns run in linear time | parity note | F-11 |
| C001-REQ-0314 | Names of later built-in tools (NotebookEdit, Agent, Skill, …) accepted | Rejected until those tools exist (ERR-CFG-010) | parity note | F-13 |

## C001-CAP-04 — File and search tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-05 — Bash tool

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-06 — Web tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-07 — Permissions

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0757 | Permission values in camelCase: `toolName`/`ruleContent`, `addRules`, `replaceRules`, `removeRules`, `setMode`, `addDirectories`, `removeDirectories`, destinations `projectSettings`, `localSettings`, `userSettings` and `cliArg` | snake_case: `tool_name`/`specifier`, `add_rules` … `remove_directories`, `project_settings`, `local_settings`, `user_settings`; no `cliArg`; the camelCase spellings are rejected. `mode` keeps `acceptEdits` | parity note | C001-IF-002 §6, Q-permjson-01 (D-001), C001-T-007 |

## C001-CAP-08 — Settings and workspace trust

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-09 — Sessions

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-10 — Context compaction

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-11 — System prompt and project context

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-12 — CLI app

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
