---
id: "C001-CAP-02"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Model client and authentication"
---
# C001-CAP-02 — Model client and authentication: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-02.

### C001-US-0201 — Authenticate with an API key, a bearer token or a custom base URL
- **As a** P-02 Rust SDK developer
- **I want** the runtime to authenticate with an Anthropic API key or a gateway bearer token, taken from the environment or set in options, and to send requests to a base URL I choose
- **So that** my agent works against Anthropic directly or through my organisation's gateway
- **Value / outcome:** the credential paths permitted for third-party products, with no claude.ai login
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-02
- **Context & notes:** F-03 is kept in part: API key, base URL, bearer token, key helper (C001-DEC-005); header use per RC-34 and RC-01. Secrets never appear in logs or `Debug` output (NFR-D-03). Credential-related keys from a shared project settings file wait for workspace trust (C001-DEC-009, C001-US-0805). The init message reports which credential source is in use (F-03).
- **Out of scope:** OAuth and subscription tokens (C001-NG-03); cloud providers (RC-35, later).
- **Requirements:** C001-REQ-0201, C001-REQ-0202, C001-REQ-0203, C001-REQ-0204, C001-REQ-0205, C001-REQ-0206, C001-REQ-0236, C001-REQ-0237, C001-REQ-0239, C001-REQ-0240
- **Traces to:** C001-GOAL-02; F-03; RC-01, RC-34; C001-DEC-005; C001-CON-06

### C001-US-0202 — Obtain the API key from a key-helper command
- **As a** P-02 Rust SDK developer
- **I want** to configure a helper command whose output the runtime uses as the API key
- **So that** short-lived keys from my secret store work without being written to disk
- **Value / outcome:** rotation-friendly credentials
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-02
- **Context & notes:** RC-34 item 4 (`apiKeyHelper`: slow-helper warning, failure after repeated attempts) and RC-01 (quiet retry on 401 or 403 with a helper credential). From a shared project settings file, the helper applies only after workspace trust (C001-DEC-009). The helper runs as a local subprocess; on Windows it does not share the console of the runtime process, as Bash commands do not (defect D-057; Q-winconsole-01).
- **Requirements:** C001-REQ-0203, C001-REQ-0207, C001-REQ-0208, C001-REQ-0209, C001-REQ-0210, C001-REQ-0242, C001-REQ-0243
- **Traces to:** C001-GOAL-02; F-03; RC-01, RC-34; C001-DEC-009

### C001-US-0203 — Choose the model and a fallback model
- **As a** P-02 Rust SDK developer
- **I want** to select the model by alias or full ID and to name a fallback model
- **So that** I control quality and cost, and a run continues when the primary model refuses or is unavailable
- **Value / outcome:** model choice per agent without code changes
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-02
- **Context & notes:** F-09 `model` and `fallbackModel` (a fallback equal to the model is rejected, F-09). RC-06: aliases resolve per provider and move between releases; automatic fallback after a refusal (RC-02, RC-06). Model-dependent behaviour changes with model releases (RK-10); the mitigation is a capability table keyed by model ID, which also gives each model's context window for compaction (C001-REQ-1002).
- **Requirements:** C001-REQ-0211, C001-REQ-0212, C001-REQ-0213, C001-REQ-0214, C001-REQ-0215
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-09; RC-02, RC-06

### C001-US-0204 — Control extended thinking and effort
- **As a** P-02 Rust SDK developer
- **I want** to set the thinking mode (adaptive, enabled with a token budget, or disabled) and the effort level of a run
- **So that** I trade answer quality against latency and cost per task
- **Value / outcome:** the reasoning controls of the reference SDK
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-02
- **Context & notes:** F-32 is kept for thinking and effort (C001-DEC-005). Support for each control is detected from the model ID (RC-06); the response to an unsupported combination is set in requirements. Thinking content appears as thinking blocks and deltas (F-06, F-08).
- **Out of scope:** the other F-32 controls (betas, task budget, prompt suggestions, fast mode, model listing, model-switch hooks).
- **Requirements:** C001-REQ-0216, C001-REQ-0217, C001-REQ-0218, C001-REQ-0219, C001-REQ-0220, C001-REQ-0238
- **Traces to:** C001-GOAL-01; F-32; RC-06; C001-DEC-005

### C001-US-0205 — Survive transient API failures with visible retries
- **As a** P-02 Rust SDK developer
- **I want** transient Messages API failures (rate limit, overload, server error, no response headers in time) retried with backoff, and each retry reported as an event
- **So that** runs survive transient faults and my application can show what is happening
- **Value / outcome:** fewer failed runs, observable waiting
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-02
- **Context & notes:** RC-01 retry behaviour (retry event with attempt, maximum retries, delay, HTTP status and error category from the F-07 set of assistant-message errors); streaming over server-sent events (RC-01). Non-retryable failures end the turn with a typed error (C001-US-0109) or an error result (C001-US-0106); a redirect answer is such a failure and is never followed (Q-apiredirect-01, 10-spec questions-log Round 14). The client base and TLS provider are decided by an ADR in 20-plan (Q-mclient-01, RK-7, RK-11).
- **Requirements:** C001-REQ-0215, C001-REQ-0221, C001-REQ-0222, C001-REQ-0223, C001-REQ-0224, C001-REQ-0225, C001-REQ-0226, C001-REQ-0235, C001-REQ-0241
- **Traces to:** C001-GOAL-02; F-07, F-08, F-14; RC-01

### C001-US-0206 — Benefit from prompt caching without configuration
- **As a** P-02 Rust SDK developer
- **I want** requests ordered and marked so that stable content (system prompt, tool definitions, project context) is served from the prompt cache across turns
- **So that** multi-turn runs cost less and start answering sooner
- **Value / outcome:** lower cost per session
- **Priority:** Should · **Size hint:** M · **Capability:** C001-CAP-02
- **Context & notes:** RC-04 (stable prefix first; a change of tool set, system prompt, model or effort invalidates the cache; time-to-live policy). Cache-control forms of the system prompt option are later (F-10, C001-DEC-005). Cache token counts appear in usage (C001-US-0207).
- **Requirements:** C001-REQ-0227, C001-REQ-0228, C001-REQ-0229
- **Traces to:** C001-GOAL-03; F-10, F-29; RC-04

### C001-US-0207 — See token usage and estimated cost per run and per model
- **As a** P-02 Rust SDK developer
- **I want** each result to carry token usage (input, output, cache read, cache write, web-search requests) and the estimated cost in USD, with a breakdown per model
- **So that** I can track and charge the usage of my agent
- **Value / outcome:** cost visibility per run
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-02
- **Context & notes:** F-29 is kept in part: usage and cost in results, per-model breakdown (C001-DEC-005). The cost is a client-side estimate from a per-model price table, not the bill (RC-05); the table is data that changes with model releases. Per-step usage is de-duplicated by message ID (F-29). Budget limits use the estimate (C001-US-0107).
- **Out of scope:** rate-limit events and context-usage queries (F-29 parts, later).
- **Requirements:** C001-REQ-0136, C001-REQ-0230, C001-REQ-0231, C001-REQ-0232, C001-REQ-0233, C001-REQ-0234
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-07, F-29; RC-05; C001-DEC-005
