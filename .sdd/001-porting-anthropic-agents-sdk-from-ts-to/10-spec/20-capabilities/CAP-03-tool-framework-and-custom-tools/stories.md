---
id: "C001-CAP-03"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Tool framework and custom tools"
---
# C001-CAP-03 — Tool framework and custom tools: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-03.

### C001-US-0301 — Define a custom tool in Rust
- **As a** P-02 Rust SDK developer
- **I want** to declare a tool with a name, a description, a typed input schema and an async handler, and register it with a query or a client
- **So that** the agent can call functions of my application
- **Value / outcome:** agents that act on the developer's own domain
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-03
- **Context & notes:** F-11 is kept in part: custom tools through the RC-10 tool trait (C001-DEC-005). Input is described by JSON Schema and validated before the handler runs (RC-10). The declaration style (trait, closure or macro) follows the C001-OA-002 design points and is settled in the interface step; async-closure callbacks rely on C001-AS-03. Custom tools pass the permission engine like built-in tools (F-11, C001-CAP-07).
- **Out of scope:** the in-process MCP server form (`createSdkMcpServer`) and `mcp__` tool names (F-11 part, RC-37, later).
- **Requirements:** C001-REQ-0301, C001-REQ-0302, C001-REQ-0303, C001-REQ-0304, C001-REQ-0305, C001-REQ-0325, C001-REQ-0326
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-11; RC-10; C001-DEC-002, C001-DEC-005

### C001-US-0302 — Return rich results and errors from a custom tool
- **As a** P-02 Rust SDK developer
- **I want** my handler to return text and image content or an error result, and a handler failure to reach the model as an error result
- **So that** the model can react to tool failures and the query does not fail
- **Value / outcome:** resilient runs when application code fails
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-03
- **Context & notes:** F-11 result content (text; images as base64 with a MIME type) and error flag; an uncaught handler failure becomes an error result with its message (F-11, F-14). The Rust mapping (handler `Result`, behaviour on a handler panic) is set in requirements under constitution Principle 5.
- **Out of scope:** audio, resource and resource-link content (MCP-bound parts of F-11, later).
- **Requirements:** C001-REQ-0306, C001-REQ-0307, C001-REQ-0308, C001-REQ-0309, C001-REQ-0310, C001-REQ-0311
- **Traces to:** C001-GOAL-01; F-11, F-14; RC-10

### C001-US-0303 — Choose which built-in tools the model can use
- **As a** P-02 Rust SDK developer
- **I want** to set the available built-in tools to the default set, an explicit list, or none, independently of permission rules
- **So that** I limit the agent to the tools my use case needs
- **Value / outcome:** smaller attack surface and smaller prompts
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-03
- **Context & notes:** F-13 is kept for the slice's tools Read, Write, Edit, Glob, Grep, Bash, WebFetch and WebSearch (C001-DEC-005). Availability (`tools`) differs from auto-approval (`allowedTools`) and denial (`disallowedTools`), which are permission rules (F-12, F-13, C001-US-0703). An empty list removes every built-in tool and leaves custom tools (F-13). Tool names are the exact strings used in permission rules (C001-R-003 §B). The web tools are in the default set (C001-DEC-006).
- **Out of scope:** the other built-in tools of F-13 (NotebookEdit, Agent, Skill, AskUserQuestion, task tools and others, later).
- **Requirements:** C001-REQ-0312, C001-REQ-0313, C001-REQ-0314, C001-REQ-0315, C001-REQ-0316, C001-REQ-0317
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-13; RC-10; C001-DEC-006

### C001-US-0304 — Run read-only tool calls concurrently
- **As a** P-02 Rust SDK developer
- **I want** read-only tool calls of one model response, built-in or custom tools marked read-only, to run concurrently while mutating calls run one after another
- **So that** turns with many lookups finish sooner without racing writes
- **Value / outcome:** shorter turns
- **Priority:** Should · **Size hint:** M · **Capability:** C001-CAP-03
- **Context & notes:** Scheduling per F-04 (read-only concurrent, mutating sequential, custom tools sequential unless marked read-only); the read-only annotation is the only one that changes scheduling (F-11). One tool result per call in the form RC-02 requires.
- **Requirements:** C001-REQ-0105, C001-REQ-0318, C001-REQ-0319, C001-REQ-0320
- **Traces to:** C001-GOAL-03; F-04, F-11; RC-02, RC-10

### C001-US-0305 — Keep oversized tool results within bounds
- **As a** P-02 Rust SDK developer
- **I want** a tool result above a size limit to be shortened for the model, with the full output kept where the model can read it
- **So that** one large output does not exhaust the context window
- **Value / outcome:** long sessions survive noisy tools
- **Priority:** Should · **Size hint:** M · **Capability:** C001-CAP-03
- **Context & notes:** RC-10 result size limits with spill to a file and a preview; the Bash limits of RC-16 (head-and-tail excerpt, separate limits for success and failure). Spilled files live in the session's storage under the app's own directory (C001-DEC-009, C001-CAP-09). Limits per tool are set in requirements.
- **Requirements:** C001-REQ-0321, C001-REQ-0322, C001-REQ-0323, C001-REQ-0324
- **Traces to:** C001-GOAL-03; RC-10, RC-16; C001-DEC-009
