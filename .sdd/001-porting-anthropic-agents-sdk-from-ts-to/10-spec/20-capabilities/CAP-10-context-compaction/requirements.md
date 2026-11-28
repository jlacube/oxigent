---
id: "C001-CAP-10"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Context compaction"
---
# C001-CAP-10 — Requirements

Terms used below (context size, compaction, compaction threshold, summary request, compaction
prompt, project context) are defined in `40-domain/glossary-delta.md`. The **context size** of a
model response is the sum of the input, cache-read, cache-creation and output token counts in the
usage of that response (C001-US-0207). Compaction is realized by C001-COMP-008; the system prompt
and project context it rebuilds come from C001-COMP-009.

**Compaction mechanism (RK-12).** The runtime compacts client-side: it summarises the history with
an ordinary Messages API request (C001-REQ-1003). The Messages API's server-side compaction is a
beta feature (C001-R-003 RC-08) and is not used in CHG-001, so no requirement depends on a beta
API; it stays a later option. The fallback for a failed client-side compaction is a bounded,
typed end of the turn (C001-REQ-1013, C001-REQ-1015), never a loop (C001-REQ-1014).

## Automatic compaction (C001-US-1001)

### C001-REQ-1001 — Compact when the context size reaches the threshold
- **Pattern:** event-driven
- **Statement:** WHEN the context size of the latest model response reaches the compaction threshold, THE runtime SHALL compact the conversation before it sends the next model request of the session.
- **Rationale:** F-33 automatic compaction kept in part (C001-DEC-005); trigger per RC-08. The next request can be the continuation of the turn or the first request of the next turn.
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1001.1

### C001-REQ-1002 — Default compaction threshold
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL set the default compaction threshold to the context window of the current model, as listed in the model capability table, minus 33 000 tokens, using a context window of 200 000 tokens for a model that the table does not list.
- **Rationale:** RC-08: models with a 1 000 000-token window compact at about 967 000 tokens, a reserve of 33 000 tokens. The capability table keyed by model ID is the RK-10 mitigation (C001-US-0203). For a gateway or unknown model ID, 200 000 tokens is the smallest window of the current model families (RC-06), so compaction starts early instead of failing at the limit.
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1002.1

### C001-REQ-1003 — Client-side summary through the Messages API
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL compact a conversation by sending its history with the runtime's compaction prompt as a summary request to the session's current model through the Messages API without any beta feature, and by replacing the history with the summary that the request returns.
- **Rationale:** RK-12 decision stated at the top of this file; RC-08 (Claude Code summarises client-side). The compaction prompt is written from scratch and versioned (C001-CON-07, RK-9); its quality is measured by C001-NFR-016. The summary request reuses the cached prefix while the cache is warm (RC-04, RC-08).
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1003.1

### C001-REQ-1004 — Report the compacting status
- **Pattern:** state-driven
- **Statement:** WHILE a compaction runs, THE runtime SHALL report the status `compacting`, through a status message with that status when the compaction starts and a status message without a status when it ends.
- **Rationale:** F-33 `status {status: 'compacting'}`; F-06 status message kept as a Rust type (C001-DEC-005, C001-US-0104).
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1004.1

### C001-REQ-1005 — Emit a compact-boundary message
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL emit a compact-boundary message that carries the trigger `auto` and the context size before the compaction.
- **Rationale:** F-33 `compact_boundary {compact_metadata {trigger, pre_tokens}}`; the trigger `manual` belongs to the manual compaction command (later, C001-DEC-005).
- **Stories:** C001-US-1001
- **Priority:** Must
- **Acceptance:** C001-AC-1005.1

## Continuity after compaction (C001-US-1002)

### C001-REQ-1006 — Rebuild the system prompt after compaction
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL rebuild the system prompt from the session's system-prompt configuration for the model requests that follow.
- **Rationale:** F-10 (the prompt snapshot is reused until compaction) and F-33 (snapshot refreshed after compaction); RC-08 (system prompt re-injected). Reuse between compactions is C001-REQ-1105.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1006.1

### C001-REQ-1007 — Re-inject the project context after compaction
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL add to the compacted conversation the project context of C001-REQ-1107, read again from disk.
- **Rationale:** RC-08 (project CLAUDE.md re-injected from disk). Output style, unscoped rules, auto memory and skill bodies, which Claude Code also re-injects, belong to later features (RC-32, RC-38).
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1007.1

### C001-REQ-1008 — Re-inject recently used files after compaction
- **Pattern:** event-driven
- **Statement:** WHEN a compaction completes, THE runtime SHALL add to the compacted conversation the current content of up to 5 files that the file tools most recently read, wrote or edited in the session, adding a file larger than 20 000 bytes as its path only.
- **Rationale:** RC-08 (up to five recently read or edited files re-read; a file over 5 000 tokens comes back as a path reference). 20 000 bytes approximates 5 000 tokens at 4 bytes per token and is measurable without a tokenizer; recorded in the parity notes. A file deleted since its last use is skipped.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1008.1

### C001-REQ-1009 — Reload subdirectory project context on demand after compaction
- **Pattern:** event-driven
- **Statement:** WHEN a file tool reads, writes or edits a file in a subdirectory of the working directory after a compaction, THE runtime SHALL load that subdirectory's project-context files again, also when they were loaded before the compaction.
- **Rationale:** RC-08 (nested CLAUDE.md files are summarised away and reload on demand); on-demand loading is C001-REQ-1110.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1009.1

### C001-REQ-1010 — Record the compaction in the session transcript
- **Pattern:** complex
- **Statement:** WHERE session persistence is enabled, WHEN a compaction completes, THE runtime SHALL append the compact-boundary message and the summary to the session transcript.
- **Rationale:** RC-30 (a resumed session starts from the last compaction summary); the resume behaviour itself is C001-US-0903. Persistence switch per C001-US-0905.
- **Stories:** C001-US-1002
- **Priority:** Should
- **Acceptance:** C001-AC-1010.1

## Bounded failure at the context limit (C001-US-1003)

### C001-REQ-1011 — Compact once when a request exceeds the context window
- **Pattern:** event-driven
- **Statement:** WHEN the Messages API rejects a model request because the prompt exceeds the model's context window, THE runtime SHALL compact the conversation and send the request again from the compacted conversation, once for that request.
- **Rationale:** RC-08 (detection of a prompt-too-long error); RC-02. A second rejection ends the turn (C001-REQ-1013).
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1011.1

### C001-REQ-1012 — Compact after the stop reason `model_context_window_exceeded`
- **Pattern:** event-driven
- **Statement:** WHEN a model response ends with the stop reason `model_context_window_exceeded`, THE runtime SHALL compact the conversation before it sends the next model request.
- **Rationale:** RC-02 (`model_context_window_exceeded` means shorten or summarise); RC-08. Incomplete tool calls of a truncated response are handled by the loop (C001-US-0102).
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1012.1

### C001-REQ-1013 — End the turn when the prompt stays too long
- **Pattern:** unwanted-behaviour
- **Statement:** IF the Messages API rejects a request for exceeding the model's context window and the runtime cannot compact for it, because the request is a summary request, a compaction already ran for that request, or the conversation holds no history before the latest user message, THEN THE runtime SHALL end the turn with a result message of subtype `error_during_execution` and terminal reason `prompt_too_long`.
- **Rationale:** F-07 terminal reason `prompt_too_long`; RC-08 foundation minimum (typed outcome at the limit). Subtype: `error_during_execution` is the error subtype of C001-REQ-0129 that fits, so `is_error` is true by C001-REQ-0131 and the result carries an errors list (C001-REQ-0128) that states the cause. For a prompt-too-long rejection this outcome takes the place of the `success`-shaped `api_error` result of C001-REQ-0225.
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1013.1

### C001-REQ-1014 — Stop repeated compactions that refill the window
- **Pattern:** unwanted-behaviour
- **Statement:** IF the context size reaches the compaction threshold in the first model response after each of 3 consecutive compactions within one turn, THEN THE runtime SHALL end the turn with a result message of subtype `error_during_execution` and terminal reason `rapid_refill_breaker` instead of compacting a fourth time.
- **Rationale:** RC-08 (auto-compaction stops after a few attempts when one tool output refills the window); F-07 terminal reason `rapid_refill_breaker`. Claude Code's exact count is not public; 3 bounds the cost at 3 summary requests per turn without progress (parity notes). Subtype as in C001-REQ-1013: `is_error` is true by C001-REQ-0131 and the errors list (C001-REQ-0128) states the cause.
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1014.1

### C001-REQ-1015 — End the turn when the summary request fails
- **Pattern:** unwanted-behaviour
- **Statement:** IF a summary request fails with a non-retryable API error or after its retries are exhausted, THEN THE runtime SHALL end the turn with the result message of C001-REQ-0225 (subtype `success`, `is_error` true, terminal reason `api_error`, a result text that describes the failure and the failure's HTTP status), without emitting a compact-boundary message.
- **Rationale:** RK-12 fallback (bounded failure, history left uncompacted); retry rules of C001-US-0205 (C001-REQ-0221, C001-REQ-0223); F-07 terminal reason `api_error`; result shape of a Messages API failure per C001-REQ-0225 and C001-REQ-0131.
- **Stories:** C001-US-1003
- **Priority:** Must
- **Acceptance:** C001-AC-1015.1

## Compaction threshold setting (C001-US-1004)

### C001-REQ-1016 — Use a configured compaction threshold
- **Pattern:** optional-feature
- **Statement:** WHERE a compaction threshold is configured in the query options or in settings, THE runtime SHALL use the configured value as the compaction threshold.
- **Rationale:** RC-08 (user-settable compaction window); the option is `compaction_threshold` (C001-IF-001 §3) and the settings key is `autoCompactWindow`, an honoured key of C001-REQ-0814, with layers and precedence per C001-CAP-08. An invalid value in a settings file is skipped with a warning like any invalid entry (C001-REQ-0817).
- **Stories:** C001-US-1004
- **Priority:** Could
- **Acceptance:** C001-AC-1016.1

### C001-REQ-1017 — Reject a compaction threshold below 100 000 tokens
- **Pattern:** unwanted-behaviour
- **Statement:** IF the compaction threshold set in the query options is below 100 000 tokens, THEN THE runtime SHALL reject the options with a typed error before the first model request.
- **Rationale:** RC-08 (minimum 100 000 tokens); constitution Principle 5; invalid options are rejected before the first request (C001-US-0110). The compaction-threshold option fails with ERR-CFG-015 (C001-IF-001 §3); an `autoCompactWindow` below the minimum in the programmatic settings fails with the typed error of C001-REQ-0821, and in a settings file it is skipped with a warning (C001-REQ-0817), because the settings format sets the minimum (C001-IF-007).
- **Stories:** C001-US-1004
- **Priority:** Could
- **Acceptance:** C001-AC-1017.1

### C001-REQ-1018 — Cap the configured threshold at the model's default
- **Pattern:** state-driven
- **Statement:** WHILE the configured compaction threshold exceeds the default compaction threshold of the current model, THE runtime SHALL use the default compaction threshold of the current model.
- **Rationale:** "within the model's limits" (C001-US-1004); the current model can change during a session (fallback, C001-US-0203), so the cap is applied per request rather than rejected at start.
- **Stories:** C001-US-1004
- **Priority:** Could
- **Acceptance:** C001-AC-1018.1

## Parity notes (input to DOD-G-07)

Reference: `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332 (C001-DEC-007).

| Requirement | Reference behaviour | Rust behaviour | Parity |
|---|---|---|---|
| C001-REQ-1002 | 1 000 000-token models compact at about 967 000 tokens; 200 000-token models at their window (RC-08) | Window minus 33 000 tokens for every listed model; 200 000-token window for unlisted models | Holds for 1 000 000-token windows; possible difference for 200 000-token windows, where Rust keeps the 33 000-token reserve; not checked against the oracle in CHG-001 |
| C001-REQ-1003 | Client-side summary with Claude Code's unpublished prompt (RC-08) | Client-side summary with a prompt written from scratch; server-side beta compaction not used (RK-12) | Capability holds; summary wording differs |
| C001-REQ-1004, C001-REQ-1005 | Status `compacting`; boundary with trigger `manual` or `auto` and `pre_tokens` (F-33) | Same fields as Rust types; only `auto` is produced | Holds for automatic compaction; `manual` comes with the later manual command |
| C001-REQ-1007 | Also re-injects output style, unscoped rules, auto memory and skill bodies (RC-08) | Project context only | Difference: those features are later (RC-32, RC-38) |
| C001-REQ-1008 | Up to 5 files; a file over 5 000 tokens as a path reference (RC-08) | Up to 5 files; a file over 20 000 bytes as its path | Approximation: bytes instead of tokens |
| C001-REQ-1013, C001-REQ-1014 | Terminal reasons `prompt_too_long` and `rapid_refill_breaker` (F-07); the subtype paired with them is not stated in C001-R-001 | Subtype `error_during_execution`, so that `is_error` follows C001-REQ-0131 | Possible difference in the subtype; not checked against the oracle in CHG-001, because both conditions need a context filled several times over |
| C001-REQ-1014 | Stops "after a few attempts" (RC-08) | Stops after 3 consecutive refilling compactions | Exact reference count not public |
| C001-REQ-1017 | Minimum window 100 000 tokens (RC-08); response to a lower value not documented | Typed error for the option and for programmatic settings (C001-REQ-0821); a settings-file value is skipped with a warning (C001-REQ-0817) | Rust-specific error behaviour |
| — | Manual `/compact`, `PreCompact` and `PostCompact` hooks (F-33) | Not in CHG-001 | Later (C001-DEC-005; RC-36, RC-38) |
