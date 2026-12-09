---
id: "C001-CAP-06"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Web tools"
---
# C001-CAP-06 — Web tools: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-06.
The network-call rule is C001-DEC-006 and C001-CON-05.

### C001-US-0601 — Let the agent fetch a web page
- **As a** P-02 Rust SDK developer
- **I want** a built-in WebFetch tool that retrieves the content of a URL and returns what the model asked about it
- **So that** my agent can use documentation and pages on the web
- **Value / outcome:** current information beyond the model's training data
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-06
- **Context & notes:** RC-18 names two implementations: a client-side fetch with a second, smaller model call, or the Messages API's server-side `web_fetch` tool (which fetches only URLs already present in the conversation). CHG-001 uses the client-side fetch with a secondary model request (C001-REQ-0606; design note in [requirements.md](requirements.md)). Claude Code's fetch rules (local and dotless hosts refused, redirect rule, content cap) are in RC-18; CHG-001 also refuses loopback, unspecified and link-local targets and the cloud metadata addresses `fd00:ec2::254` and `100.100.100.200` (C001-REQ-0612; Q-loopback-01, Q-webfetch-01, Q-webfetch-02). Page requests connect directly and ignore the proxy variables unless the application opts in (C001-REQ-0628, C001-REQ-0629; Q-proxy-01, questions-log Round 8). Available by default, with no preapproved domain list (C001-DEC-006). Approval: C001-US-0603.
- **Requirements:** C001-REQ-0601, C001-REQ-0606, C001-REQ-0607, C001-REQ-0608, C001-REQ-0609, C001-REQ-0610, C001-REQ-0611, C001-REQ-0612, C001-REQ-0613, C001-REQ-0614, C001-REQ-0615, C001-REQ-0616, C001-REQ-0617, C001-REQ-0618, C001-REQ-0619, C001-REQ-0627, C001-REQ-0628, C001-REQ-0629, C001-REQ-0630, C001-REQ-0631, C001-REQ-0632, C001-REQ-0633, C001-REQ-0634, C001-REQ-0635
- **Traces to:** C001-GOAL-03; F-13; RC-18; C001-DEC-006; Q-proxy-01; Q-webfetch-02

### C001-US-0602 — Let the agent search the web
- **As a** P-02 Rust SDK developer
- **I want** a built-in WebSearch tool that returns result titles and URLs for a query, optionally restricted to or excluding listed domains
- **So that** my agent can find current information
- **Value / outcome:** research tasks without a separate search integration
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-06
- **Context & notes:** RC-19: runs on Anthropic's server-side web search through the Messages API; allowed or blocked domains, not both; a per-turn cap of 200 calls and no per-session cap (C001-REQ-0624). Relies on C001-AS-04. Search requests are counted in usage (C001-US-0207). Approval: C001-US-0603.
- **Requirements:** C001-REQ-0601, C001-REQ-0620, C001-REQ-0621, C001-REQ-0622, C001-REQ-0623, C001-REQ-0624, C001-REQ-0625, C001-REQ-0626, C001-REQ-0627
- **Traces to:** C001-GOAL-03; F-13; RC-19; C001-DEC-006; C001-AS-04

### C001-US-0603 — Approve every web call before it happens
- **As a** P-03 CLI app user
- **I want** every WebFetch and WebSearch call to need my approval, given by answering a prompt, by a permission rule I configured or by a permission mode I selected, with no built-in allow default
- **So that** no network call leaves my machine without my consent
- **Value / outcome:** the constitution's user-initiated network rule, enforced at run time
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-06
- **Context & notes:** C001-DEC-006 and its Q-webperm-01 refinement; constitution, Forbidden technologies (user-initiated network calls). Domain-scoped rules of the form `WebFetch(domain:example.com)` (RC-18). Of the permission modes, only `bypassPermissions` approves a web call without a rule; `acceptEdits` does not (Q-acceptedits-01). Allow rules and a default mode from an untrusted shared project file do not count as approval (C001-DEC-009, C001-US-0805). In the SDK, the "ask" outcome goes to the permission callback (C001-US-0706); with no callback in the default mode the call is denied (F-12). The CLI app prompts in the terminal (C001-US-1204).
- **Requirements:** C001-REQ-0601, C001-REQ-0602, C001-REQ-0603, C001-REQ-0604, C001-REQ-0605
- **Traces to:** C001-GOAL-03; F-12; RC-18, RC-19, RC-24; C001-DEC-006, C001-DEC-009; C001-CON-05
