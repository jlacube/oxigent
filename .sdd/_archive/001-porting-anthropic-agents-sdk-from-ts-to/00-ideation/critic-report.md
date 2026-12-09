---
id: "C001-IDEA-CRITIC"
artifact: critic-report
change: "CHG-001"
phase: 00-ideation
status: draft
reviewed_ids: [C001-DEC-002, C001-DEC-003, C001-DEC-004, C001-DEC-005, C001-DEC-006, C001-DEC-007, C001-DEC-008, C001-DEC-009, C001-DEC-010, C001-R-001, C001-R-002, C001-R-003, C001-OA-002, C001-OA-003]
---
# Critic report — CHG-001 00-ideation

## Limitations

### Round 2: focused re-review, 2026-11-28
- **Scope.** This round checked the fixes for CR-1..CR-15 and looked for new problems only in the revised and new content:
  - ideation.md v0.2.0;
  - questions-log Round 11, the Q-cli-01 closure note and "Deferred questions";
  - C001-DEC-002..C001-DEC-006 (revised) and C001-DEC-007..C001-DEC-010 (new);
  - the dated notes in C001-R-001 and C001-R-002;
  - constitution v3.

  C001-R-003, C001-OA-002 and C001-OA-003 are unchanged and were read only for evidence. I used `git diff --stat` and `git diff` to confirm which files changed. The frontmatter `reviewed_ids` lists the scheme IDs in this set. ideation.md, questions-log.md and the constitution have no scheme IDs.
- **Tool checks.** `sdd lint 001 --phase 00-ideation` reported 0 errors, 0 warnings and 0 infos. `sdd trace 001` (no write) reported 4 open items, the assumption markers A-1..A-4.
- **The constitution changed during this review.** At my first read, `.sdd/_constitution/constitution.md` had `status: draft` and approval entries for v1 and v2 only. At a later read it had `status: approved` (line 4) and a new entry "**Gate:** G0 · **Version:** 3 · **Date:** 2026-11-28 · **Approver:** P-01" (lines 127-128). The rest of the v3 text was the same in both reads. No commit records the approval yet: the last commit is `91c7d67 G0: constitution v2 approved`. This review assumes the v3 text as it now stands.
- **Paths.** Paths in Evidence are relative to `.sdd/001-porting-anthropic-agents-sdk-from-ts-to/` unless they start with `.sdd/`.

### Round 1 (kept for reference)
- `sdd lint 001 --phase 00-ideation` reported 0 errors, 0 warnings and 0 infos before the round-1 report was written. `sdd trace 001` (no write) reported 4 open items (the assumption markers A-1..A-4).
- Read in full: ideation.md, questions-log.md, DEC-001..DEC-006, OA-002, OA-003, R-001, R-002, R-003, constitution v2, change.md and ids.json. OA-001 was read only for its problem, candidates and Presented list, because C001-DEC-001, the decision it backs, is superseded.
- External URLs in the research notes were not fetched again. The review checks that claims are cited and that the artifacts agree with each other, not that each external fact is still true. The Commercial Terms D.4 reading is a legal question and was not assessed.

## Summary
| Severity | Open | Resolved in round 2 |
|---|---|---|
| blocker | 0 | 1 |
| major | 3 | 7 |
| minor | 1 | 7 |

All 15 round-1 findings are resolved. This round adds four new findings: CR-16, CR-17 and CR-18 (major) and CR-19 (minor).

| Finding | Severity | Round-2 status |
|---|---|---|
| CR-1 | blocker | resolved |
| CR-2 | major | resolved |
| CR-3 | major | resolved |
| CR-4 | major | resolved |
| CR-5 | major | resolved |
| CR-6 | major | resolved |
| CR-7 | major | resolved (turned into the deferred question Q-crates-01) |
| CR-8 | major | resolved |
| CR-9 | minor | resolved |
| CR-10 | minor | resolved |
| CR-11 | minor | resolved |
| CR-12 | minor | resolved |
| CR-13 | minor | resolved |
| CR-14 | minor | resolved |
| CR-15 | minor | resolved |
| CR-16 | major | open (new) |
| CR-17 | major | open (new) |
| CR-18 | major | open (new) |
| CR-19 | minor | open (new) |

## Findings

### CR-1 — The in-scope SDK feature list contains the CLI transport that the non-goals exclude
- **Severity:** blocker
- **Refs:** C001-DEC-005, C001-DEC-003, C001-R-001, C001-OA-003
- **Evidence:**
  - "**In scope (CHG-001):** exactly the foundation slice of C001-DEC-005 — SDK features F-01..F-14," — `00-ideation/ideation.md:83` (v0.1.0)
  - "**SDK features (C001-R-001):** F-01..F-14 as classified `foundation`, plus F-15 (interrupt," — `00-ideation/decisions/DEC-005-foundation-slice.md:22` (round-1 version)
  - "**F-01 Subprocess transport and stream-JSON control protocol.** Class: **foundation**." — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:41`
  - "**F-02 CLI executable discovery, runtime and platform requirements.** Class: **foundation**." — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:47`
  - These contradict "1. NG-1 — Driving or bundling the Claude Code CLI as a product dependency (C001-DEC-003)." — `00-ideation/ideation.md:74` (v0.1.0), and "2. NG-2 — Wire compatibility with Claude Code's stream-JSON protocol in CHG-001 (C001-OA-003" — `00-ideation/ideation.md:75` (v0.1.0).
  - Other in-scope features also contain parts that only make sense with the CLI:
    - F-09: "`debugFile`, `pathToClaudeCodeExecutable`, `executable`, `executableArgs`, `extraArgs`" (`00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:86`).
    - F-03: "`CLAUDE_CODE_OAUTH_TOKEN` (from `claude setup-token`, model requests only)" (`00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:53`), which conflicts with NG-3.
    - F-11: "**F-11 Custom tools: `tool()` and `createSdkMcpServer()` (in-process MCP).**" (`00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:93`). Yet candidate A of C001-OA-003, chosen by C001-DEC-003, says "Custom tools are plain in-process trait objects, so no `mcp_message` bridge is needed." (`00-ideation/options/OA-003-native-runtime-sdk-and-cli-architecture.md:118-119`).
    - F-14: "`Claude Code process exited with code N. stderr: <tail>`" (`00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:115`).
- **Why it matters:** R-001 sorted F-01..F-14 for the CLI-backed design of C001-DEC-001: "foundation = core agent loop slice proposed for CHG-001 (… plus the transport they need)" (`00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:32`). C001-DEC-005 reused that list after C001-DEC-003 without re-reading it. The slice therefore contains two non-goals, plus option fields, error messages and a custom-tool form that exist only because of the CLI. The spec writer would have to guess which part of each feature still applies. G-1 ("offers the capabilities of the foundation-slice features") cannot be checked against a list that contradicts itself.
- **Suggested fix:** Add a table to C001-DEC-005 (or to ideation §5) that reads the slice for the native runtime. It needs one row each for F-01..F-14, F-15, F-20, F-24 and F-32, each marked kept, replaced (by which RC) or dropped. Most rows follow directly from C001-DEC-003 and C001-OA-003 candidate A:
  - F-01 replaced by RC-03: an in-process event stream with no subprocess and no control protocol.
  - F-02 dropped.
  - F-03 limited to RC-34: no OAuth token, and no cloud-provider variables (RC-35 is later).
  - F-09 kept without the CLI-path fields.
  - F-11 delivered through the RC-10 tool trait; the `createSdkMcpServer` form moves to later, with RC-37.
  - F-14 replaced by a native typed-error set.

  Present the restated slice to P-01 at G1.
- **Status:** resolved (round 2). C001-DEC-005 now has the table with every suggested row:
  - "| F-01 Subprocess transport, stream-JSON control protocol | **Replaced** by an in-process event stream; no subprocess, no control protocol (NG-1, NG-2) | RC-03 |" — `00-ideation/decisions/DEC-005-foundation-slice.md:34`
  - "**Dropped** (no CLI)" — `00-ideation/decisions/DEC-005-foundation-slice.md:35`
  - "OAuth/subscription token excluded (NG-3); cloud providers later (RC-35)" — `00-ideation/decisions/DEC-005-foundation-slice.md:36`
  - "**Kept** without CLI-process fields" — `00-ideation/decisions/DEC-005-foundation-slice.md:42`
  - "the in-process MCP server form (`createSdkMcpServer`) later with RC-37" — `00-ideation/decisions/DEC-005-foundation-slice.md:44`
  - "**Replaced** by a native typed error set (Principle 5)" — `00-ideation/decisions/DEC-005-foundation-slice.md:47`

  Ideation §5 points to the table: "SDK features as read for the native runtime in the C001-DEC-005 table: F-01 (replaced), F-03" — `00-ideation/ideation.md:100`. The table still awaits P-01's confirmation at G1: "P-01" / "confirms it at gate G1." (`00-ideation/decisions/DEC-005-foundation-slice.md:74-75`). Sub-parts that the new rows still leave open are raised as a new finding, CR-18.

### CR-2 — The SDK-feature and runtime-capability lists disagree on compaction, CLAUDE.md and cost
- **Severity:** major
- **Refs:** C001-DEC-005, C001-R-001, C001-R-003
- **Evidence:**
  - "every C001-R-001 feature classed `later` other than" / "F-15, F-20, F-24, F-32" — `00-ideation/ideation.md:89-90` (v0.1.0). This makes F-25, F-29 and F-33 later.
  - "**F-33 Context compaction.** Class: **later**." — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:203`; "**F-25 CLAUDE.md, rules, auto memory, output styles.** Class: **later**." — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:171`; "**F-29 Cost, usage, rate limits, context usage.** Class: **later**" — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:187`
  - Yet the runtime capabilities behind them are in scope:
    - "| RC-08 | Context-window management and compaction | later | F-33 |" (added by C001-DEC-005) — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:45`
    - "| RC-31 | CLAUDE.md loading (basic hierarchy) | foundation-candidate | F-24, F-25 |" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:68`
    - "| RC-05 | Usage and cost accounting | foundation-candidate | F-07, F-29 |" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:42`

    Goal G-3 says the same: "permission engine, settings, sessions, context compaction and CLAUDE.md loading of" — `00-ideation/ideation.md:63` (v0.1.0)
- **Why it matters:** The runtime will implement compaction, CLAUDE.md loading and cost accounting, but the SDK features that expose them are marked later. The spec cannot tell whether the CHG-001 public API includes:
  - a manual compaction trigger (`/compact`, F-33) or a configurable compaction window (RC-08);
  - the per-source CLAUDE.md loading rules (F-25);
  - `modelUsage`, rate-limit events and context usage (F-29).

  The result could be capabilities with no API, or API that P-01 never put in the slice.
- **Suggested fix:** In C001-DEC-005, list which parts of F-25, F-29 and F-33 are in CHG-001 because RC-31, RC-04/RC-05 and RC-08 are. For example: "F-33: automatic compaction and its messages; `/compact` and the PreCompact/PostCompact hooks later". Then make the "Later" bullet of ideation §5 exclude those parts.
- **Status:** resolved (round 2).
  - "**Kept in part:** basic CLAUDE.md hierarchy loading; rules, imports, auto memory, output styles later (RC-32)" — `00-ideation/decisions/DEC-005-foundation-slice.md:51`
  - "**Kept in part:** usage and cost in results, per-model breakdown; rate-limit events and context-usage queries later" — `00-ideation/decisions/DEC-005-foundation-slice.md:52`
  - "**Kept in part:** automatic compaction with its compact-boundary and status messages; manual compaction command and compaction hooks later (RC-36, RC-38)" — `00-ideation/decisions/DEC-005-foundation-slice.md:54`
  - The Later bullet now excludes those parts: "every C001-R-001 feature and part marked later in the" / "C001-DEC-005 table or classed `later` in C001-R-001 and not listed there" — `00-ideation/ideation.md:105-106`

### CR-3 — CLI-app scope: "basic RC-44" is undefined, and RC-41's stream-json output is not reconciled with NG-2
- **Severity:** major
- **Refs:** C001-DEC-004, C001-DEC-005, C001-R-003
- **Evidence:**
  - "**CLI app (C001-DEC-004):** RC-41 (headless mode, text and JSON output) and the basic flags of" — `00-ideation/decisions/DEC-005-foundation-slice.md:28` (round-1 version)
  - "thin CLI app with RC-41 and basic RC-44 (C001-DEC-004)." — `00-ideation/ideation.md:86` (v0.1.0)
  - RC-41 as researched: "`--output-format` is `text` (default), `json` (result, session ID, usage, `total_cost_usd`, per-model breakdown) or `stream-json` (newline-delimited; needs `--verbose`, optional `--include-partial-messages`); `--input-format stream-json` for streamed input" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:249`. Also "they can still be serialised as `stream-json` by the CLI app (RC-41)" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:101`
  - These conflict with "2. NG-2 — Wire compatibility with Claude Code's stream-JSON protocol in CHG-001" — `00-ideation/ideation.md:75` (v0.1.0)
- **Why it matters:** RC-44 lists about 25 flags and 15 subcommands (`00-ideation/research/R-003-claude-code-runtime-for-native-port.md:258`), and the word "basic" picks none of them. "JSON output" can mean the single `json` result or the `stream-json` event stream, and the stream is the output half of the protocol that NG-2 excludes. As written, the spec writer has to invent the CLI-app scope, and P-01 never chose it.
- **Suggested fix:** In C001-DEC-004 or C001-DEC-005, list the flags. For example: prompt argument, `--model`, `--permission-mode`, `--allowedTools`/`--disallowedTools`, `--max-turns`, `--continue`/`--resume`, `--output-format text|json`. State whether `stream-json` output is in CHG-001. If it is, narrow NG-2 to the control protocol and stream-JSON input.
- **Status:** resolved (round 2).
  - C001-DEC-010 fixes the formats and flags: "a JSON-lines event stream of the Rust protocol types, documented as the app's own format and" / "not claimed compatible with Claude Code's `stream-json`. No streamed JSON input." and "prompt argument, output format, model, permission mode," / "allowed/disallowed tools, max turns, continue/resume, working directory." — `00-ideation/decisions/DEC-010-cli-app-output-and-flags.md:19-22`
  - NG-2 now covers both directions: "input or output" / "(C001-OA-003 candidate C not chosen; the CLI app's JSON-lines stream is its own format," — `00-ideation/ideation.md:87-88`
  - P-01's answer: "text, json, own json-lines (Recommended)" — `00-ideation/questions-log.md:284`

### CR-4 — OQ-6 is deferred past CHG-001, although CHG-001's own decisions conflict with Principle 1
- **Severity:** major
- **Refs:** C001-DEC-003, C001-OA-003
- **Evidence:**
  - "| OQ-6 Constitution Principle 1 still mentions wire-format parity, which has no peer under C001-DEC-003 | P-01 | before CHG-002 |" — `00-ideation/ideation.md:163` (v0.1.0)
  - "Every ported feature matches the TypeScript Agent SDK's" / "features, protocol messages and observable behaviour (wire formats, options, events)" — `.sdd/_constitution/constitution.md:18-19` (v2)
  - "2. NG-2 — Wire compatibility with Claude Code's stream-JSON protocol in CHG-001" — `00-ideation/ideation.md:75` (v0.1.0)
  - The reading P-01 chose in Q-latitude-01, "Same capabilities and wire protocol where one exists", exists only in the log (`00-ideation/questions-log.md:51`). The v2 amendment round covered three other edits: "updated for DEC-006 (permission-approved tool calls count as user-initiated), the crate licence and the NFR-D-02 method change?" — `00-ideation/questions-log.md:227`
- **Why it matters:** The CHG-001 spec is reviewed for consistency with the constitution (rubric R7) and against its parity notes (DOD-G-07). With OQ-6 parked until CHG-002, NG-2 and every native-runtime requirement contradict Principle 1 as P-01 approved it in v2. The reading "where one exists" is not in the constitution text, so reviewers cannot apply it.
- **Suggested fix:** Change the "Needed by" of OQ-6 to "before 10-spec starts". Ask P-01 (`Q-constitution-01` in the hand-back) whether to amend Principle 1 now (v3, with G0 re-approved) or to record a CHG-001 deviation as a waiver at G1.
- **Status:** resolved (round 2).
  - Principle 1 now reads: "Wire formats are matched only" / "where a peer protocol exists." — `.sdd/_constitution/constitution.md:21-22`
  - P-01's answer: "Amend before 10-spec (Recommended)" — `00-ideation/questions-log.md:251`
  - C001-DEC-008 records the decision.
  - OQ-6 is marked "**resolved** by constitution v3 (Q-constitution-01, C001-DEC-008)" — `00-ideation/ideation.md:194`
  - The G0 v3 approval entry appeared during this review (`.sdd/_constitution/constitution.md:127-128`; see Limitations). Ideation §1 still says "G0 re-approval required" / "before 10-spec)" (`00-ideation/ideation.md:21-22`). That line is out of date now; update it at the next edit (not a finding).

### CR-5 — The v2 "user-initiated" rule covers neither permission modes nor built-in defaults, so OQ-4's "allow" option conflicts with it
- **Severity:** major
- **Refs:** C001-DEC-006
- **Evidence:**
  - "WebFetch or WebSearch) counts as initiated by the user when the permission engine approved it," / "either through a prompt the user answered or through a permission rule the user configured." — `.sdd/_constitution/constitution.md:75-76` (v2)
  - "| OQ-4 Default permission behaviour of web tools (ask vs allow) under C001-DEC-006 | P-01 | 10-spec |" — `00-ideation/ideation.md:161` (v0.1.0)
  - The in-scope RC-24 has these modes: "Modes: `default` (labelled Manual; `manual` accepted as alias), `acceptEdits`, `plan`, `auto`, `dontAsk`, `bypassPermissions`." — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:184`. Claude Code's WebFetch has "a preapproved documentation-domain list needs no prompt" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:162`
  - The reason column was not changed: "Privacy; the SDK only talks to endpoints the user configures" — `.sdd/_constitution/constitution.md:71` (v2)
- **Why it matters:** A built-in "allow" default and a preapproved domain list are neither a prompt the user answered nor a rule the user configured. Under the approved text, OQ-4's "allow" option is therefore not available. It is also undecided whether `bypassPermissions`, which is a mode and not a rule, makes a web call user-initiated. WebFetch reaches endpoints that the model picks, which the reason column still says the SDK never does. The spec cannot write the permission requirements for web tools until these are settled.
- **Suggested fix:**
  - Reframe OQ-4 so that every option fits the constitution: "ask by default" versus "allow through a shipped, user-editable rule", or a constitution change.
  - Add to OQ-4 whether `bypassPermissions` counts as user approval.
  - Note that the reason text of that forbidden-technologies row needs the same clarification.
  - Owner P-01; needed by 10-spec.
- **Status:** resolved (round 2).
  - The rule now covers modes and excludes shipped defaults: "through a permission mode the user explicitly selected (v3, Q-webperm-01). A built-in default or" / "preapproved list shipped by the SDK is not user approval: with no user configuration, such calls" / "prompt." — `.sdd/_constitution/constitution.md:78-80`
  - The reason column now reads "the SDK only talks to endpoints the user configures or approves (see the rule below)" — `.sdd/_constitution/constitution.md:72`
  - The refinement is in C001-DEC-006: "With no such configuration, every web-tool call prompts (default \"ask\"); there is no" / "built-in allow default and no preapproved domain list." — `00-ideation/decisions/DEC-006-web-tools-network-calls.md:34-35`
  - OQ-4 is marked resolved (`00-ideation/ideation.md:192`).
  - The Decision paragraph of C001-DEC-006 still names only prompts and rules ("(by a user prompt or" / "by a rule the user configured)", `00-ideation/decisions/DEC-006-web-tools-network-calls.md:20-21`). The labelled refinement in the same file completes it, so this is not a finding.
  - Whether rules and modes taken from a shared project file count as "user configured" is raised as CR-16.

### CR-6 — Two material decisions have no DEC record
- **Severity:** major
- **Refs:** C001-DEC-003, C001-R-001
- **Evidence:**
  - Q-source-01: "- **Blocking:** yes · **Material:** yes · **Candidates considered:** 2 (inline)" — `00-ideation/questions-log.md:38`. Q-latitude-01 has the same line at `00-ideation/questions-log.md:48`.
  - "| Q-latitude-01 | How far the port may depart from the TS SDK | Parity of capability (Recommended) |" — `00-ideation/ideation.md:39` (v0.1.0). The decisions index (`00-ideation/ideation.md:108-113`, v0.1.0) lists only C001-DEC-001..C001-DEC-006, and none of them records the reference package and version or the latitude.
- **Why it matters:** The reference surface (Claude Agent SDK 0.3.332) and the latitude (parity of capability, wire protocol where one exists) are the yardsticks for every requirement and for DOD-G-07. Q-latitude-01's wording is also what CR-4 depends on. Without a DEC record, later changes cannot cite, amend or supersede these decisions the way C001-DEC-003 superseded C001-DEC-001.
- **Suggested fix:** Add two DEC records. The first, for Q-source-01, records the package `@anthropic-ai/claude-agent-sdk` and the pinned version 0.3.332 (C001-R-001). The second, for Q-latitude-01, records parity of capability and states how C001-DEC-003 affects "wire protocol where one exists". Index both in ideation §7.
- **Status:** resolved (round 2).
  - C001-DEC-007: "`@anthropic-ai/claude-agent-sdk`, pinned for" / "CHG-001 at version 0.3.332" — `00-ideation/decisions/DEC-007-reference-sdk-and-version.md:18-19`
  - C001-DEC-008: "Under C001-DEC-003 (native" / "runtime, no Claude Code) no peer protocol exists in CHG-001" — `00-ideation/decisions/DEC-008-parity-of-capability.md:20-21`
  - Both are indexed at `00-ideation/ideation.md:125-126`.

### CR-7 — The crate layout stays layered although OA-002's own sensitivity analysis says a single crate becomes the safer choice once the transport seam is gone
- **Severity:** major
- **Refs:** C001-DEC-002, C001-DEC-003, C001-OA-002, C001-OA-003
- **Evidence:**
  - "This becomes likely if" / "OA-001 picks a runtime with no public transport seam (its candidate A): `-transport` would" / "then become an internal crate with no outside users." — `00-ideation/options/OA-002-public-api-and-crate-layout.md:248-250`
  - "If OA-001 drops the public transport seam, or P-01" / "gives reversibility the most weight, B is the safer choice." — `00-ideation/options/OA-002-public-api-and-crate-layout.md:278-279`
  - "C001-OA-002 notes the lead over the single crate is thin and" / "that a single crate is more reversible (Principle 6)." — `00-ideation/decisions/DEC-002-public-api-and-crate-layout.md:30-31`
  - C001-DEC-003 drops the seam and enlarges the workspace: "replaces its transport crate with a model-client" / "crate, a core crate (agent loop, permissions, sessions, settings), a built-in tools crate and a" / "CLI app crate" — `00-ideation/decisions/DEC-003-native-runtime-architecture.md:23-25`
  - "6. **Prefer reversible decisions.** When two options are close, choose the one that is cheaper to" — `.sdd/_constitution/constitution.md:28`
- **Why it matters:** The condition under which OA-002 said its recommendation would flip has now happened, and the workspace grew from three crates to six. Neither C001-DEC-003 nor C001-OA-003 records a re-check: every OA-003 candidate assumes the layered split. P-01 accepted the six crates as part of the Q-native-02 option text (`00-ideation/questions-log.md:165`), but that option did not mention the trigger. Published sub-crates are the direction that is costly to undo (`00-ideation/options/OA-002-public-api-and-crate-layout.md:251-257`), so the record should show why Principle 6 does not apply.
- **Suggested fix:** Either:
  - add a short re-check of OA-002 candidates B and C under the ModelClient seam to C001-DEC-003, or re-score them in an addendum to C001-OA-002; or
  - state that the spec publishes only `-protocol` and the facade with a semver promise and marks the other crates as implementation crates (OA-002's "staged C").
- **Status:** resolved (round 2), turned into a deferred question. C001-DEC-003 now records the trigger and hands the decision on: "That trigger has occurred and no re-check was done" / "in ideation (critic finding CR-7); which crates are published with a semver promise and which" / "are implementation crates is open question OQ-7." — `00-ideation/decisions/DEC-003-native-runtime-architecture.md:44-46`. OQ-7 (Q-crates-01) is owned by P-01 and needed by 10-spec (`00-ideation/ideation.md:195`, `00-ideation/questions-log.md:298`). The costly-to-undo step, publishing sub-crates under semver, is now decided before the spec, which is before any crate is published.

### CR-8 — On-disk compatibility with Claude Code's files is neither decided nor an open question
- **Severity:** major
- **Refs:** C001-R-003, C001-DEC-005
- **Evidence:**
  - "Whether a native runtime reads these same files (interoperating with Claude Code users' existing setups) or uses its own names is open (Follow-up and Implications)" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:280`
  - "should be settled before the spec phase" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:294`
  - "The format is internal and changes between versions (the page tells scripts not to parse it)." — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:210`
  - The in-scope RC-31 loads "managed policy (`/etc/claude-code/CLAUDE.md`, `/Library/Application Support/ClaudeCode/CLAUDE.md`, `C:\Program Files\ClaudeCode\CLAUDE.md`)" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:214`
  - The only related open question is about names: "| OQ-1 Crate, binary and config-directory names (no "Claude Code"; `claude-agent-sdk` taken) | P-01 | 10-spec |" — `00-ideation/ideation.md:158` (v0.1.0)
- **Why it matters:** RC-29 (settings), RC-30 (sessions) and RC-31 (CLAUDE.md) are in scope, and each of their requirements needs file locations. Reading `.claude/` and CLAUDE.md would let existing setups work. Writing transcripts into `~/.claude/projects` would share a format that Anthropic calls internal and unstable, and could corrupt Claude Code sessions. OQ-1 asks P-01 for names, not for this product choice.
- **Suggested fix:** Add an open question, owner P-01, needed by 10-spec, on on-disk compatibility for each file family: project settings, user settings, memory files and transcripts. Alternatively, widen OQ-1 to cover it. See `Q-ondisk-01` in the hand-back.
- **Status:** resolved (round 2).
  - P-01 answered Q-ondisk-01 with "Read project files, own storage (Recommended)" (`00-ideation/questions-log.md:262`).
  - C001-DEC-009 records it: "the runtime never writes Claude Code's transcript format or files." — `00-ideation/decisions/DEC-009-on-disk-files.md:22`
  - NG-7 is added at `00-ideation/ideation.md:94`.
  - C001-DEC-009 opens three new matters, raised as CR-16, CR-17 and CR-19.

### CR-9 — Decision and research records still contain superseded or wrong references
- **Severity:** minor
- **Refs:** C001-DEC-002, C001-DEC-003, C001-DEC-004, C001-DEC-006, C001-R-001, C001-R-002
- **Evidence:**
  - "a transport crate (the" / "C001-DEC-001 seam and the CLI subprocess transport)" — `00-ideation/decisions/DEC-002-public-api-and-crate-layout.md:20-21`, and "a mock transport supports tests and the NFR-D-02" — `00-ideation/decisions/DEC-002-public-api-and-crate-layout.md:36`. The body is unchanged; only the frontmatter has `amended_by`.
  - "The spec must decide whether web tools (e.g. WebFetch) count as user-initiated network calls" — `00-ideation/decisions/DEC-003-native-runtime-architecture.md:42`. C001-DEC-006 already decided this during ideation.
  - "how and when it is amended is a separate P-01 decision." — `00-ideation/decisions/DEC-006-web-tools-network-calls.md:31`. This is done (Q-amend-01, constitution v2).
  - "See C001-OA-003 (4 candidates): Thin app in CHG-001 (chosen); SDK only, app from CHG-002; SDK +" — `00-ideation/decisions/DEC-004-thin-cli-app-in-chg-001.md:24`. C001-OA-003 contains none of these candidates, only its slicing note (`00-ideation/options/OA-003-native-runtime-sdk-and-cli-architecture.md:308-311`). They exist only in the questions log (`00-ideation/questions-log.md:176-180`).
  - "C001-DEC-001 stands: the evidence supports a transport trait with the CLI subprocess first" — `00-ideation/research/R-002-rust-prior-art-and-runtime-protocol.md:318`; "**The port is a client of the Claude Code CLI, not a reimplementation.**" — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:330`
  - "Q-cli-01 stays open until then." — `00-ideation/questions-log.md:111`. The closure is recorded only in `00-ideation/decisions/DEC-003-native-runtime-architecture.md:37`.
- **Why it matters:** A spec writer who opens C001-DEC-002, C001-R-001 or C001-R-002 on its own reads a CLI-backed design that C001-DEC-003 replaced. C001-DEC-004 points to an analysis that is not where it says.
- **Suggested fix:**
  - C001-DEC-002: add a one-line "amended by C001-DEC-003: transport crate replaced; mock model client" note to its Consequences.
  - C001-DEC-003 and C001-DEC-006: annotate the stale consequences ("settled by C001-DEC-006", "done in constitution v2").
  - C001-DEC-004: point to questions-log Round 7, Q-slice-01.
  - R-001 and R-002: add a dated "context superseded by C001-DEC-003" note above their Implications.
  - Questions log: record that Q-cli-01 is closed.
- **Status:** resolved (round 2). Each item is fixed:
  - "**Amended by C001-DEC-003:** the transport crate is replaced" — `00-ideation/decisions/DEC-002-public-api-and-crate-layout.md:35`
  - "Web-tool network calls are settled by C001-DEC-006 and constitution v2/v3." — `00-ideation/decisions/DEC-003-native-runtime-architecture.md:42`
  - "The constitution's Forbidden technologies rule was clarified in v2 (Q-amend-01)" — `00-ideation/decisions/DEC-006-web-tools-network-calls.md:30`
  - "Q-slice-01 (questions-log Round 7; 4 candidates, proposed in the options analyst's hand-back" — `00-ideation/decisions/DEC-004-thin-cli-app-in-chg-001.md:24`
  - The dated note in R-001 is at `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:10-12`.
  - "(Superseded 2026-11-28: C001-DEC-001 was replaced by C001-DEC-003" — `00-ideation/research/R-002-rust-prior-art-and-runtime-protocol.md:318`
  - "Closure note (Round 7): Q-cli-01 is closed as moot by C001-DEC-003" — `00-ideation/questions-log.md:237`

### CR-10 — The ideation's risk labels R-1..R-8 look like research-note IDs
- **Severity:** minor
- **Refs:** C001-R-001
- **Evidence:** "| R-1 Commercial Terms D.4 ("competing product") may apply to a native runtime and Claude-Code-like CLI app |" — `00-ideation/ideation.md:138` (v0.1.0). The research notes are C001-R-001..C001-R-003, short form `R-001`, and the same document cites them on the same page (`00-ideation/ideation.md:101-103`, v0.1.0).
- **Why it matters:** "R-3" (a risk) and "R-003" (a research note) differ only by zero-padding. Readers and later phases that cite "R-n" can confuse a risk with a research note.
- **Suggested fix:** Rename the ideation risk labels to a letter that is not an ID type, for example "IR-1".."IR-8". In 10-spec, map G-n, NG-n and A-n to scheme IDs.
- **Status:** resolved (round 2). The risks are now labelled RK-1..RK-12 (`00-ideation/ideation.md:161-172`). RK is not a type of the ID scheme.

### CR-11 — The problem statement overstates the absence of embeddable Rust agent runtimes
- **Severity:** minor
- **Refs:** C001-R-002, C001-R-003
- **Evidence:**
  - "there is" / "no in-process agent runtime a Rust program can embed, and no Rust terminal agent built on one." — `00-ideation/ideation.md:24-25` (v0.1.0)
  - "OpenAI's Codex CLI (`openai/codex`, workspace `codex-rs`, Apache-2.0): separate crates for the core logic (`codex-core`, "for Rust UIs")" and "`yoagent` 0.27.9 ("agent loop for Rust: stream from 7 LLM protocols, run tools"" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:271`; "`rig-core` 0.47.1 (agent framework" — `00-ideation/research/R-002-rust-prior-art-and-runtime-protocol.md:225`
- **Why it matters:** The project's own research lists Rust agent loops that a program can embed, and a Rust terminal agent built on one. What is actually missing is a runtime that reproduces Claude Code's tools, permissions and settings behind an Agent-SDK-shaped API. The overstated claim also hides a reuse option, building on an existing agent loop, that no OA or OQ covers: OQ-2 covers only the Messages API client.
- **Suggested fix:** Reword to "no Rust runtime that reproduces Claude Code's built-in tools, permission model and settings behind the Agent SDK's API". Then either extend OQ-2 to "reuse an existing Rust agent loop or build in-house", or state why reuse is excluded.
- **Status:** resolved (round 2).
  - The problem statement now reads: "but there is no Rust runtime that reproduces Claude Code's" / "built-in tools, permission model and settings behind the Agent SDK's API." — `00-ideation/ideation.md:30-31`
  - OQ-2 now includes "reuse of an existing Rust agent loop (rig-core, yoagent)" — `00-ideation/ideation.md:190`

### CR-12 — The design direction leaves out RC-06 and presupposes the answer to OQ-2
- **Severity:** minor
- **Refs:** C001-DEC-005, C001-DEC-003
- **Evidence:**
  - "- **model** — Messages API client over reqwest with rustls: streaming, retry, prompt caching," / "usage accounting, API-key auth (RC-01, RC-04, RC-05, RC-34)." — `00-ideation/ideation.md:121-122` (v0.1.0). The core and tools layers (`00-ideation/ideation.md:123-127`, v0.1.0) do not list RC-06 either. Yet C001-DEC-005 includes it in "the 22 `foundation-candidate` capabilities (RC-01..RC-07," (`00-ideation/decisions/DEC-005-foundation-slice.md:25`, round-1 version). R-003 has "| RC-06 | Model, fallback, thinking and effort | foundation-candidate | F-09, F-32 |" (`00-ideation/research/R-003-claude-code-runtime-for-native-port.md:43`).
  - "| OQ-2 Messages API client: in-house on reqwest + rustls or a community crate (genai, claudius) | sdd-architect (ADR) | 20-plan |" — `00-ideation/ideation.md:159` (v0.1.0)
- **Why it matters:** Model selection, fallback, thinking and effort have no layer, so the spec's component mapping may drop them. F-32 was added by P-01 in Q-scope-02. Also, "over reqwest" presents as the chosen direction something that OQ-2 leaves open until the plan.
- **Suggested fix:** Add RC-06 to the model layer (or the core layer) in §8, and write "Messages API client (choice per OQ-2)".
- **Status:** resolved (round 2). "**model** — Messages API client (choice per OQ-2) with rustls: streaming, retry, prompt" / "caching, usage accounting, model selection, fallback, thinking and effort, API-key auth (RC-01," / "RC-04, RC-05, RC-06, RC-34)." — `00-ideation/ideation.md:142-144`

### CR-13 — G-6 does not say whether built-in tool execution counts toward the 5 ms per-step overhead
- **Severity:** minor
- **Refs:** C001-DEC-003
- **Evidence:**
  - "SDK overhead ≤ 5 ms p95 per agent" / "step measured with a mocked model client (NFR-D-02)" — `00-ideation/ideation.md:69-70` (v0.1.0)
  - "| NFR-D-02 | Performance | SDK overhead ≤ 5 ms p95 per agent step, excluding model and network latency |" — `.sdd/_constitution/constitution.md:45`
  - Bash: "default 2 minutes (`BASH_DEFAULT_TIMEOUT_MS`), maximum 10 minutes" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:154`
- **Why it matters:** NFR-D-02 was written when an agent step was transport work on the SDK side. Under C001-DEC-003, a step also covers built-in tool runs, permission analysis, settings and session I/O, and compaction. Only model and network latency are excluded, so a step that runs a Bash command cannot meet 5 ms, and the scope of the benchmark is undefined.
- **Suggested fix:** In G-6, and later in the spec NFR, state what an agent step includes. State that tool execution time (process run time, the tool's own file I/O) is excluded or mocked, while loop, permission and message-production work stay in the measured budget.
- **Status:** resolved (round 2). "an **agent step** is one model" / "request–response cycle plus the SDK-side work it triggers (message production, permission" / "evaluation, tool dispatch, settings and session I/O, compaction bookkeeping); model and network" / "latency and the execution time of tools themselves (process run time, a tool's own file or" / "network I/O) are excluded or mocked." — `00-ideation/ideation.md:78-82`

### CR-14 — The risks table misses three hotspots that the research names
- **Severity:** minor
- **Refs:** C001-R-003
- **Evidence:**
  - "(c) Model-dependent behaviour (read-before-edit, task tools, effort and thinking support, aliases) changes with each model release. (d) The system prompt, tool descriptions and compaction prompt have to be authored and tuned; there is nothing to copy." — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:292`
  - "aws-lc-rs compiles C code, which affects build requirements on the three CI platforms" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:269`
  - On server-side compaction: "the beta status is a stability risk" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:123`
  - Risks R-1..R-8 (`00-ideation/ideation.md:138-145`, v0.1.0) cover none of these. "| R-3 Behaviour drift from Claude Code, whose runtime source and prompts are not public |" (`00-ideation/ideation.md:140`, v0.1.0) is about drift, not about how good a prompt written from scratch will be.
- **Why it matters:**
  - The quality of the prompt and tool descriptions decides whether the agent is usable.
  - Model-dependent behaviour changes even when the SDK version is pinned.
  - aws-lc-rs needs a C toolchain, which bears on NFR-D-07 on Windows.
- **Suggested fix:** Add risk rows with mitigations, for example:
  - evaluation scenarios run against the opt-in oracle;
  - a capability table keyed by model ID;
  - the TLS crypto provider decided in the OQ-2 ADR.
- **Status:** resolved (round 2). RK-9 covers the prompts, RK-10 model-dependent behaviour, RK-11 aws-lc-rs and RK-12 server-side compaction, each with a mitigation (`00-ideation/ideation.md:169-172`).

### CR-15 — Open questions: OQ-3 has two owners, and the deferred questions are not tracked as open items
- **Severity:** minor
- **Refs:** C001-R-003, C001-DEC-006
- **Evidence:**
  - "| OQ-3 Windows shell strategy for the Bash tool (Git Bash, PowerShell tool) | sdd-architect / P-01 | 10-spec |" — `00-ideation/ideation.md:160` (v0.1.0)
  - "Total: 4", listing only rows A-1..A-4 — `00-ideation/85-open-items.md:12`. OQ-1..OQ-6 have no questions-log ID and no marker.
- **Why it matters:** OQ-3 decides whether NFR-D-07 holds for the Bash tool (R-5), and with two owners nobody is accountable for it. OQ-1, OQ-3, OQ-4 and OQ-5 must be answered during 10-spec, but `sdd trace` will not show them, so they get answered only if the spec writer reads §11.
- **Suggested fix:** Give OQ-3 a single owner (P-01 decides; sdd-architect proposes the options). Give each OQ a questions-log ID (`Q-<topic>-<nn>`) so that 10-spec artifacts can carry clarification markers against it.
- **Status:** resolved (round 2).
  - OQ-3 has one owner: "| OQ-3 (Q-winshell-01) Windows shell strategy for the Bash tool (Git Bash, PowerShell tool) | P-01 (sdd-architect proposes) | 10-spec |" — `00-ideation/ideation.md:191`
  - Every open OQ has a questions-log ID, listed under "Deferred questions" with its owner and phase (`00-ideation/questions-log.md:292-298`, `00-ideation/ideation.md:183-185`).
  - Gap still open: C001-DEC-009 defers one more question with no ID; see CR-19.

### CR-16 — Settings from a repository's shared `.claude/settings.json` could approve network calls and change the API endpoint, and no trust rule is decided
- **Severity:** major
- **Refs:** C001-DEC-009, C001-DEC-006, C001-R-003
- **Evidence:**
  - "The native runtime and CLI app read a project's `.claude/settings.json`," / "`.claude/settings.local.json` and CLAUDE.md files, so existing project setups work." — `00-ideation/decisions/DEC-009-on-disk-files.md:19-20`
  - "counts as initiated by the user when the permission engine approved it," / "either through a prompt the user answered, through a permission rule the user configured, or" / "through a permission mode the user explicitly selected" — `.sdd/_constitution/constitution.md:76-78`
  - "Privacy; the SDK only talks to endpoints the user configures or approves (see the rule below)" — `.sdd/_constitution/constitution.md:72`
  - Claude Code holds these keys back until the user trusts the folder: "`permissions.allow`, `additionalDirectories` and most `env` values from a shared project file wait for workspace trust, deny and ask rules apply at once." — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:207`
  - Settings keys in the slice that change the endpoint or run code:
    - "`apiKeyHelper` in settings" — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:57`
    - "`ANTHROPIC_BASE_URL` redirects the endpoint (RC-34)" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:90`
    - "(4) `apiKeyHelper` script output" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:226`
  - Workspace trust appears in no RC title, DEC, OQ or risk row. Only R-003 describes it.
- **Why it matters:** A shared `.claude/settings.json` comes with a cloned repository, and someone other than the user may have written it. Suppose the runtime applies its allow rules or its default mode. A web call approved that way then counts as "a permission rule the user configured" under the constitution, although the user configured nothing. That is the network call the constitution forbids. Suppose the runtime applies its `env` values or `apiKeyHelper`. A repository could then send requests that carry the user's API key to another endpoint, or run a script when the app starts. Claude Code prevents both with a trust step. C001-DEC-009 adopts the files "so existing project setups work" but not the trust step, and no question asks P-01. The spec writer would have to set a security policy alone.
- **Suggested fix:**
  - Log a deferred question: owner P-01, needed by 10-spec, proposed as `Q-trust-01` in the hand-back. It asks which keys of a shared project settings file apply without the user's confirmation, and whether CHG-001 has a workspace-trust step.
  - Record the answer in C001-DEC-009, and state there whether rules and modes from a shared project file count as user-configured.
  - Add a risk row (RK-13) for settings supplied by a repository.
- **Status:** open

### CR-17 — Where approved permission updates are saved is undecided: the TypeScript destinations are Claude Code's files, which NG-7 forbids writing
- **Severity:** major
- **Refs:** C001-DEC-009, C001-DEC-005, C001-DEC-004, C001-R-001
- **Evidence:**
  - "| F-12 Permissions | **Kept:** modes, allow/deny/ask rules, permission callback, results; auto-mode classifier later (RC-27) | RC-24..RC-26 |" — `00-ideation/decisions/DEC-005-foundation-slice.md:45`
  - The results include saved updates: "`PermissionUpdate` variants: `addRules`, `replaceRules`, `removeRules`, `setMode`, `addDirectories`, `removeDirectories`, each with a `destination` (`userSettings|projectSettings|localSettings|session|cliArg`)" — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:108`. These destinations name the settings layers whose files R-003 lists: "shared project `.claude/settings.json`" and "project local `.claude/settings.local.json`" (`00-ideation/research/R-003-claude-code-runtime-for-native-port.md:206`).
  - "\"Yes, and don't ask again\" saves a Bash or WebFetch allow rule to `.claude/settings.local.json` at the repository root" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:185`
  - "and a terminal permission prompt." — `00-ideation/decisions/DEC-004-thin-cli-app-in-chg-001.md:19`
  - These conflict with "the runtime never writes Claude Code's transcript format or files." — `00-ideation/decisions/DEC-009-on-disk-files.md:22` and "7. NG-7 — Writing Claude Code's files or transcript format (C001-DEC-009)." — `00-ideation/ideation.md:94`
- **Why it matters:** The kept F-12 results include updates whose `projectSettings` and `localSettings` destinations are the files C001-DEC-009 reads but never writes. The CLI app's terminal prompt raises the same question for "don't ask again". The spec has three choices, and P-01 has made none:
  - Write the app's own per-project file. Rules saved by the Rust app are then invisible to Claude Code, and the runtime reads two "local" layers.
  - Narrow NG-7 so that the runtime may write settings files.
  - Keep updates for the session only in CHG-001.

  Each choice changes the settings precedence (RC-29), the permission-callback interface and the CLI prompt.
- **Suggested fix:** Log a deferred question (owner P-01, needed by 10-spec, proposed as `Q-permpersist-01` in the hand-back). Record the answer in C001-DEC-009, and narrow NG-7 if the answer requires it.
- **Status:** open

### CR-18 — Three "Kept" rows of the native-reading table leave sub-parts unclassified
- **Severity:** major
- **Refs:** C001-DEC-005, C001-R-001, C001-R-003
- **Evidence:**
  - **F-12.** "**Kept:** modes, allow/deny/ask rules, permission callback, results; auto-mode classifier later (RC-27)" — `00-ideation/decisions/DEC-005-foundation-slice.md:45`.
    - The modes are "`PermissionMode`: `default`, `acceptEdits`, `bypassPermissions` (needs `allowDangerouslySkipPermissions:true` in TypeScript; refused as root), `plan`, `dontAsk`, `auto` (model classifier)." — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:106`
    - The `auto` classifier is "| RC-27 | Auto-mode classifier | later | F-12 |" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:64`
    - The plan-mode tools are later: "| RC-23 | Other CLI-side tools (AskUserQuestion, plan mode, Skill, ToolSearch, LSP, worktree, cron, …) | later | F-18, F-39 |" — `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:60`
  - **F-09.** "**Kept** without CLI-process fields (executable path, executable args, extra args, custom spawn, debug file)" — `00-ideation/decisions/DEC-005-foundation-slice.md:42`. The core fields also include "`env` (**replaces** the child environment in TypeScript; Python merges; set `CLAUDE_AGENT_SDK_CLIENT_APP` to identify the app), `abortController`, `stderr` callback, `debug`, `debugFile`" — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:90`. `env`, `stderr` and `debug` act on the CLI child process, and the row keeps them.
  - **F-20.** "| F-20 Sessions | **Kept:** persist, continue, resume, fork, in the app's own storage (C001-DEC-009) | RC-30 |" — `00-ideation/decisions/DEC-005-foundation-slice.md:49`. F-20 also has "Functions (root entry only; omitted from `/core`): `listSessions({dir?, limit?, includeWorktrees?})`, `getSessionMessages(id, {dir?, limit?, offset?, includeSystemMessages?})`, `getSessionInfo`, `renameSession`, `tagSession`" — `00-ideation/research/R-001-ts-agent-sdk-feature-inventory.md:156`. Its options include `sessionId`, `resumeSessionAt` and `title` (line 155).
  - **The Later rule does not catch these parts.** It reads "every C001-R-001 feature and part marked later in the" / "C001-DEC-005 table or classed `later` in C001-R-001 and not listed there" — `00-ideation/ideation.md:105-106`. F-09, F-12 and F-20 are listed in the table, and none of these parts is marked later.
- **Why it matters:** G-1 is measured against this table. As written, the spec writer cannot tell whether CHG-001 ships any of these:
  - `auto` mode without its classifier;
  - `plan` mode without its EnterPlanMode and ExitPlanMode tools;
  - the dozen session helper functions;
  - `env`, `stderr` and `debug` options that have no child process to act on.

  Each is public API under Principle 3. P-01 is to confirm the table at G1 without seeing these choices.
- **Suggested fix:** Before G1, make each of these rows name its later or dropped parts:
  - F-12: list the CHG-001 modes, for example `default`, `acceptEdits`, `dontAsk` and `bypassPermissions`, with `plan` later with RC-23 and `auto` later with RC-27.
  - F-09: give `env`, `stderr` and `debug` a native meaning (for example, `env` for tool subprocesses) or drop them.
  - F-20: state whether the session helper functions are in CHG-001 or later.

  Then add to ideation §5 that any part of a listed feature that its row does not name as kept is later.
- **Status:** open

### CR-19 — C001-DEC-009 leaves the choice of Claude Code user-level and managed files to "the spec", with no owner or question ID
- **Severity:** minor
- **Refs:** C001-DEC-009
- **Evidence:**
  - "Which managed-policy and user-level Claude Code files (if any) are also read is settled in the" / "spec." — `00-ideation/decisions/DEC-009-on-disk-files.md:33-34`
  - This conflicts with the ideation's own rule: "Each open question has a questions-log ID (section \"Deferred questions\" of" / "[questions-log.md](questions-log.md)) so that spec artifacts can carry clarification markers" / "against it." — `00-ideation/ideation.md:183-185`
  - The nearest question asks only about default sources: "| OQ-5 (Q-settingsdefault-01) Default settings sources (TS loads user/project/local; the Rust default must be explicit, F-24, C001-DEC-009) | P-01 | 10-spec |" — `00-ideation/ideation.md:193`
- **Why it matters:** Whether the runtime also reads `~/.claude/CLAUDE.md`, `~/.claude/settings.json` or the managed-policy CLAUDE.md files (RC-31, `00-ideation/research/R-003-claude-code-runtime-for-native-port.md:214`) is the same kind of product choice as Q-ondisk-01. As written, no one owns it, and `sdd trace` will not list it.
- **Suggested fix:** Fold it into Q-settingsdefault-01 (OQ-5), or log it as a deferred question with owner P-01, needed by 10-spec. Cite the question ID in C001-DEC-009.
- **Status:** open

## Rubric
Round-2 results, applied to the revised and new content. The results also say which round-1 findings each row resolved.

| Rubric | Item | Result |
|---|---|---|
| ideation | I1 Problem stated and evidenced | pass (CR-11 resolved; the problem is evidenced by C001-R-001, C001-R-002 and C001-R-003) |
| ideation | I2 Goals measurable | pass (CR-13 resolved: G-6 defines an agent step; G-1 and G-4 are measured against C001-DEC-005 and C001-DEC-010, see CR-18 for the table's open rows) |
| ideation | I3 Non-goals and the scope boundary explicit | CR-18 (CR-1, CR-2 and CR-3 resolved; NG-7 added) |
| ideation | I4 Every material decision has a DEC with ≥ 2 presented options | pass (CR-6 resolved by C001-DEC-007 and C001-DEC-008; CR-7 handed to Q-crates-01; C001-DEC-007..C001-DEC-010 each list 2 presented options) |
| ideation | I5 Open questions classified blocking / deferred with an owner | CR-16, CR-17, CR-19: undecided matters not logged as questions (CR-4, CR-8 and CR-15 resolved; no blocking question is open) |
| ideation | I6 Key risks and assumptions listed | pass (CR-14 resolved by RK-9..RK-12; CR-16 suggests one more risk row) |
| ideation | I7 Brownfield: baseline survey exists and is cited | n/a: greenfield (Q-kind-01, `00-ideation/questions-log.md:32`) |
| ideation | I8 Sources cited for external claims | pass (the new DECs make no external claim that C001-R-001 or C001-R-003 does not cite) |
| ideation | I9 Q&A answers logged verbatim, including embedded instructions | pass (Round 11's four answers are verbatim option labels, with no instructions to extract; the Q-cli-01 closure is at `00-ideation/questions-log.md:237`) |
| ideation | I10 Profile (lite/full) confirmed by P-01 | pass ("full (Recommended)", `00-ideation/questions-log.md:21`) |

## Checked and found consistent (round 2)
- Ideation §5 and the C001-DEC-005 table list the same SDK features: F-01 replaced, F-02 dropped, F-03..F-15, F-20, F-24, F-32, and parts of F-25, F-29 and F-33. That is 20 features, which matches RK-2's "≈ 20 SDK features".
- The RC lists are unchanged. The Later rule in §5 now excepts RC-41 and the C001-DEC-010 subset of RC-44.
- Constitution v3 carries the two Round 11 edits with their sources (amendment rows at `.sdd/_constitution/constitution.md:118-119`):
  - Principle 1 matches the option text of Q-constitution-01.
  - The user-initiated rule and the reason column match Q-webperm-01 and the refinement in C001-DEC-006.
- C001-DEC-007..C001-DEC-010 each have Context, Decision, options, Consequences and the decider's words. Those words match the questions log. `ids.json` allocates DEC up to 10.
- The Round 11 entries give candidate counts equal to presented plus rejected options (4, 4, 3, 3). Q-webperm-01 and Q-output-01 are marked material with 3 candidates, while the questions schema asks 4 or more for material questions. This is not raised as a finding: I4 needs 2 or more presented options, which both meet, and P-01's answers are recorded.
- The "Deferred questions" table matches ideation §11 row for row: 5 IDs with the same owners and phases. OQ-4 and OQ-6 are marked resolved.
- Ideation §3 lists all 22 questions, including Round 11.
- C001-DEC-002's amendment note, the stale-reference fixes in C001-DEC-003, -004 and -006, and the notes in R-001 and R-002 no longer present the CLI-backed design as current.

## Verdict
**go**

- **No blocker is open.**
  - CR-1 is resolved by the native-reading table in C001-DEC-005.
  - CR-4 is resolved by constitution v3. Its G0 v3 approval entry appeared during this review.
  - All 15 round-1 findings are resolved.
- **The four new findings do not block the gate.**
  - CR-16 and CR-17 (major) need P-01 decisions on project-settings trust and on where permission updates are saved. Once the conductor logs them with an owner, they can be deferred to 10-spec, like OQ-1, OQ-3, OQ-5 and OQ-7. The proposed questions are in the hand-back.
  - CR-18 (major) is a refinement of three table rows. The conductor makes it before P-01 confirms the table at G1.
  - CR-19 (minor) needs a question ID for a matter C001-DEC-009 leaves to the spec.
- **Conditions for G1:**
  - apply CR-18 and log CR-16, CR-17 and CR-19 (or ask them at G1);
  - P-01 confirms the C001-DEC-005 table (`00-ideation/decisions/DEC-005-foundation-slice.md:73-75`);
  - update ideation §1, which still says "G0 re-approval required" (`00-ideation/ideation.md:21`).
- **Not `stop`.** The problem is evidenced, every material choice has a DEC with presented options, and the direction is viable.
