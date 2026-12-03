---
id: "C001-SPEC-ARCH"
artifact: spec/architecture
change: "CHG-001"
phase: 10-spec
status: draft
---
# C001 — Architecture

## 1. Context and scope
The system is a Cargo workspace (C001-CON-02, C001-CON-13) that delivers a Rust SDK with a native,
in-process agent runtime (C001-DEC-003) and a thin CLI app built on the SDK's public API
(C001-DEC-004). Greenfield: no component exists yet ([current-state.md](../10-context/current-state.md)),
so every component is `new` and carries no cartographer evidence.

```mermaid
flowchart LR
  dev["P-02 application (Rust, tokio)"] -->|"C001-IF-001"| sdk["oxigent workspace"]
  user["P-03 terminal user or script"] -->|"C001-IF-004"| sdk
  sdk -->|"HTTPS, C001-IF-014"| api["Anthropic Messages API"]
  sdk -->|"HTTPS, approved WebFetch only"| web["Web hosts"]
  sdk -->|"spawn: commands, key helper"| shell["bash, zsh or Git Bash"]
  sdk -->|"read"| proj["Project files: .claude/settings*.json, CLAUDE.md"]
  sdk -->|"read and write"| store["Storage directory ~/.oxigent"]
```

| External actor or system | Interaction | Boundary rule |
|---|---|---|
| P-02 application | Calls `query()` and `Client` (C001-IF-001, C001-IF-002) | Runs the SDK on its own tokio runtime (C001-CON-15) |
| P-03 user, scripts | Run the `oxigent` binary (C001-IF-004 to C001-IF-006) | Terminal prompts on standard error only |
| Anthropic Messages API | Agent-loop, summary and secondary requests (C001-IF-014) | Base URL configured by the user; rustls only (C001-CON-05, C001-NFR-004) |
| Web hosts | WebFetch page requests | Only after approval (C001-INV-14, C001-NFR-006) |
| Shells | Bash tool commands, key helper | Process trees terminated on stop (C001-REQ-0518) |
| Project files | Settings and CLAUDE.md read | Never written (C001-INV-12) |
| Storage directory | Own settings, trust, saved permissions, transcripts, spill files (C001-IF-010) | Owner-only modes, atomic replace (C001-CON-17) |
| Claude Code CLI | None at run time; opt-in differential test oracle only | C001-CON-01 |

## 2. Component catalogue
Crates: `oxigent-protocol` (C001-COMP-001), `oxigent-model` (C001-COMP-002), `oxigent-core`
(C001-COMP-003 to C001-COMP-010, C001-COMP-016), `oxigent-tools` (C001-COMP-011 to
C001-COMP-013), `oxigent` facade (C001-COMP-014), cli crate building the `oxigent` binary
(C001-COMP-015). Semver promise on `oxigent` and `oxigent-protocol` only (Q-crates-01).

### C001-COMP-001 — Protocol types
- **Name:** Protocol types (crate `oxigent-protocol`)
- **Status:** new
- **Responsibility:** defines the message, event, usage, permission-value and diagnostic types with their JSON form, including the unknown-variant fallback and round trip; the permission values (rules, behaviours, updates, destinations) in `snake_case` (C001-IF-002 §6, C001-IF-003; Q-permjson-01, defect D-001); no I/O.
- **Realizes:** C001-REQ-0116, C001-REQ-0117, C001-REQ-0118, C001-REQ-0120, C001-REQ-0122, C001-REQ-0129, C001-REQ-0130, C001-NFR-011, C001-NFR-014
- **Interfaces:** C001-IF-002, C001-IF-003
- **Depends on:** none (only `serde` and `serde_json`)
- **Owned data:** Message and its variants, content blocks, Usage, ModelUsage, PermissionMode, PermissionRule, PermissionUpdate, Diagnostic, SessionId, MessageId

### C001-COMP-002 — Model client
- **Name:** Model client (crate `oxigent-model`)
- **Status:** new
- **Responsibility:** sends Messages API requests over HTTPS with streaming, retry and backoff, cache breakpoints, thinking and effort parameters and fallback on persistent overload; resolves models through the compiled model table; accounts usage and estimated cost once per response; provides the model-client seam and the mocked model client; owns the proxy rule function with the proxy value check of C001-IF-014 §2, shared with WebFetch's opt-in path, applies the proxy variables that the turn-start reload re-applies (C001-REQ-0836), and owns the rustls configuration of C001-CON-19; follows no redirect, a 3xx answer being a non-retried API error (C001-IF-014 §2 "Redirects", Q-apiredirect-01).
- **Realizes:** C001-REQ-0102, C001-REQ-0123, C001-REQ-0136, C001-REQ-0201, C001-REQ-0202, C001-REQ-0204, C001-REQ-0237, C001-REQ-0239, C001-REQ-0240, C001-REQ-0241, C001-REQ-0836, C001-REQ-0208, C001-REQ-0211, C001-REQ-0212, C001-REQ-0213, C001-REQ-0215, C001-REQ-0216, C001-REQ-0217, C001-REQ-0218, C001-REQ-0219, C001-REQ-0221, C001-REQ-0222, C001-REQ-0223, C001-REQ-0224, C001-REQ-0226, C001-REQ-0227, C001-REQ-0228, C001-REQ-0229, C001-REQ-0230, C001-REQ-0231, C001-REQ-0232, C001-REQ-0233, C001-REQ-0234, C001-NFR-004, C001-NFR-006
- **Interfaces:** C001-IF-014 (consumed), C001-IF-015
- **Depends on:** C001-COMP-001
- **Owned data:** ModelTable, request assembly and retry state, per-model usage and cost accounting

### C001-COMP-003 — Agent runtime
- **Name:** Agent runtime (crate `oxigent-core`, session and turn engine)
- **Status:** new
- **Responsibility:** runs one session per tokio task: the turn state machine (C001-SPEC-STATES §1), message production and ordering, pending inputs, max-turns and budget limits, refusal fallback, interrupt, cancellation and drop, result messages, permission-denied messages and diagnostics dispatch; composes the other core components. Holds the session's secondary-request ledger (module `oxigent_core::session::ledger`), shared with the web tools of C001-COMP-013: it drains the usage they push into the run's usage and cost after each tool batch and at the end of the turn, numbers the turns so that a per-turn limit starts again in each turn, and records the model of the latest agent-loop request (C001-REQ-0627, C001-REQ-0624, C001-REQ-0626; Q-ratifycode-01, code `c50e7b1`).
- **Realizes:** C001-REQ-0101, C001-REQ-0102, C001-REQ-0103, C001-REQ-0104, C001-REQ-0105, C001-REQ-0106, C001-REQ-0107, C001-REQ-0108, C001-REQ-0109, C001-REQ-0110, C001-REQ-0111, C001-REQ-0112, C001-REQ-0113, C001-REQ-0114, C001-REQ-0115, C001-REQ-0119, C001-REQ-0120, C001-REQ-0121, C001-REQ-0124, C001-REQ-0125, C001-REQ-0126, C001-REQ-0127, C001-REQ-0128, C001-REQ-0131, C001-REQ-0132, C001-REQ-0133, C001-REQ-0134, C001-REQ-0137, C001-REQ-0138, C001-REQ-0139, C001-REQ-0140, C001-REQ-0141, C001-REQ-0142, C001-REQ-0145, C001-REQ-0146, C001-REQ-0151, C001-REQ-0152, C001-REQ-0214, C001-REQ-0220, C001-REQ-0225, C001-REQ-0524, C001-REQ-0627, C001-REQ-0712, C001-REQ-0716, C001-REQ-0753, C001-REQ-0765, C001-REQ-0766, C001-REQ-0902, C001-NFR-001, C001-NFR-002, C001-NFR-003, C001-NFR-009
- **Interfaces:** C001-IF-003 (produces); C001-IF-001 through C001-COMP-014
- **Depends on:** C001-COMP-001, C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-006, C001-COMP-007, C001-COMP-008, C001-COMP-009, C001-COMP-010
- **Owned data:** Session runtime state, Turn, pending inputs, conversation, session totals, secondary-request ledger

### C001-COMP-004 — Tool framework
- **Name:** Tool framework (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** registers built-in and custom tools, validates names and schemas, builds tool definitions, validates call input, asks the permission engine, schedules read-only groups concurrently and mutating calls alone, contains handler errors and panics, signals cancellation, spills oversized results.
- **Realizes:** C001-REQ-0301, C001-REQ-0302, C001-REQ-0303, C001-REQ-0304, C001-REQ-0305, C001-REQ-0306, C001-REQ-0307, C001-REQ-0308, C001-REQ-0309, C001-REQ-0310, C001-REQ-0311, C001-REQ-0312, C001-REQ-0313, C001-REQ-0314, C001-REQ-0315, C001-REQ-0316, C001-REQ-0317, C001-REQ-0318, C001-REQ-0319, C001-REQ-0320, C001-REQ-0321, C001-REQ-0324, C001-REQ-0325, C001-REQ-0326, C001-REQ-0717, C001-REQ-0718, C001-REQ-0750, C001-REQ-0751
- **Interfaces:** C001-IF-001 (§7 `Tool` trait), C001-IF-012
- **Depends on:** C001-COMP-001, C001-COMP-005, C001-COMP-007
- **Owned data:** tool registry, tool definitions, tool-call states, schedule

### C001-COMP-005 — Permission engine
- **Name:** Permission engine (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** decides every tool call in the order of C001-REQ-0715: rules, modes, protected paths, working directories, Bash command analysis, built-in approvals, the permission callback and permission updates; keeps rules and directories per layer, suggests only the narrowest rule naming the call's target, and applies each permission update to the target layer of its destination only, keeping the session layer and failed saves in effect across reloads (C001-IF-011 §9, §10); evaluates paths in lexical and resolved form under the file system's case rule; re-checks a callback-changed input against deny rules; enforces the bypass conditions. Bash commands are analysed through an adapter module that turns the syntax tree of the third-party parser (`brush-parser` in bash mode, `ParserOptions { posix_mode: false, sh_mode: false }`, adopted by the C001-T-004 spike) into the engine's own command model of C001-IF-011 §4; third-party parser types stay inside that adapter, and the engine, the Bash tool and every signature outside the adapter work on the command model only (C001-ADR-002, recorded under Q-specrev-01; C001-CON-12).
- **Realizes:** C001-REQ-0324, C001-REQ-0603, C001-REQ-0604, C001-REQ-0605, C001-REQ-0701, C001-REQ-0702, C001-REQ-0703, C001-REQ-0704, C001-REQ-0705, C001-REQ-0706, C001-REQ-0707, C001-REQ-0708, C001-REQ-0709, C001-REQ-0710, C001-REQ-0711, C001-REQ-0713, C001-REQ-0714, C001-REQ-0715, C001-REQ-0719, C001-REQ-0720, C001-REQ-0721, C001-REQ-0722, C001-REQ-0723, C001-REQ-0724, C001-REQ-0725, C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0731, C001-REQ-0732, C001-REQ-0733, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736, C001-REQ-0737, C001-REQ-0738, C001-REQ-0739, C001-REQ-0740, C001-REQ-0741, C001-REQ-0742, C001-REQ-0744, C001-REQ-0745, C001-REQ-0746, C001-REQ-0747, C001-REQ-0748, C001-REQ-0749, C001-REQ-0752, C001-REQ-0754, C001-REQ-0755, C001-REQ-0756, C001-REQ-0757, C001-REQ-0758, C001-REQ-0762, C001-REQ-0767, C001-REQ-0768, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771, C001-REQ-0772, C001-REQ-0914
- **Interfaces:** C001-IF-011, C001-IF-001 (§8)
- **Depends on:** C001-COMP-001, C001-COMP-006
- **Owned data:** PermissionContext (mode, rules, working directories, bypass opt-in), session permission updates, denial list of the turn, Bash command model

### C001-COMP-006 — Settings and trust
- **Name:** Settings and trust (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** loads the selected settings sources and the programmatic layer, merges layers, skips invalid entries, withholds the sensitive keys of `.claude/settings.json` and `.claude/settings.local.json` until workspace trust, decides trust (option, record, handler) and records trusted folders only, saves permission updates to the saved-permission and user settings files atomically, reloads permission settings at turn start (C001-REQ-0834) and re-applies the proxy variables of the `env` key at turn start, to the proxy rules of C001-COMP-002 only (C001-REQ-0836; C001-IF-007 `env`); never touches Claude Code's files.
- **Realizes:** C001-REQ-0739, C001-REQ-0743, C001-REQ-0759, C001-REQ-0760, C001-REQ-0761, C001-REQ-0763, C001-REQ-0764, C001-REQ-0801, C001-REQ-0802, C001-REQ-0803, C001-REQ-0804, C001-REQ-0805, C001-REQ-0806, C001-REQ-0807, C001-REQ-0808, C001-REQ-0809, C001-REQ-0811, C001-REQ-0812, C001-REQ-0813, C001-REQ-0814, C001-REQ-0815, C001-REQ-0816, C001-REQ-0817, C001-REQ-0818, C001-REQ-0819, C001-REQ-0820, C001-REQ-0821, C001-REQ-0822, C001-REQ-0823, C001-REQ-0824, C001-REQ-0825, C001-REQ-0826, C001-REQ-0827, C001-REQ-0828, C001-REQ-0829, C001-REQ-0830, C001-REQ-0831, C001-REQ-0832, C001-REQ-0833, C001-REQ-0834, C001-REQ-0835, C001-REQ-0836, C001-REQ-1016, C001-NFR-007
- **Interfaces:** C001-IF-007, C001-IF-008, C001-IF-010
- **Depends on:** C001-COMP-001
- **Owned data:** SettingsLayer, EffectiveSettings, TrustRecord, saved-permission file, user settings file

### C001-COMP-007 — Session store
- **Name:** Session store (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** creates, appends to, finds, locks, restores and forks transcripts in session storage, including the recorded working directory that a resumed session runs in (C001-IF-001 §10, C001-IF-010 §4); creates a new session's project directory, `sessions/`, session lock and transcript at the first turn's setup, not at start, and at each later turn's setup while the transcript does not exist, keeping a session lock already taken (C001-IF-010 §1, §5; Q-transcriptcreate-01; §6.2); provides spill directories, persistent or temporary.
- **Realizes:** C001-REQ-0309, C001-REQ-0321, C001-REQ-0322, C001-REQ-0323, C001-REQ-0901, C001-REQ-0903, C001-REQ-0904, C001-REQ-0905, C001-REQ-0906, C001-REQ-0907, C001-REQ-0908, C001-REQ-0909, C001-REQ-0911, C001-REQ-0912, C001-REQ-0913, C001-REQ-0914, C001-REQ-0915, C001-REQ-0916, C001-REQ-0917, C001-REQ-0918, C001-REQ-0919, C001-REQ-0920, C001-REQ-0921, C001-REQ-0922, C001-REQ-0924, C001-REQ-0925, C001-REQ-0926, C001-REQ-0927, C001-REQ-0928, C001-REQ-0929, C001-REQ-0930, C001-REQ-1010, C001-NFR-007, C001-NFR-008
- **Interfaces:** C001-IF-009, C001-IF-010
- **Depends on:** C001-COMP-001
- **Owned data:** Transcript, TranscriptRecord, session lock, spill directories

### C001-COMP-008 — Context manager
- **Name:** Context manager (crate `oxigent-core`, compaction)
- **Status:** new
- **Responsibility:** tracks context size and the effective compaction threshold per model, runs client-side compaction through summary requests, re-injects recent files, bounds failures (prompt too long, refill breaker, failed summary) and supplies the remaining context and token estimate to the Read tool.
- **Realizes:** C001-REQ-0407, C001-REQ-1001, C001-REQ-1002, C001-REQ-1003, C001-REQ-1004, C001-REQ-1005, C001-REQ-1008, C001-REQ-1010, C001-REQ-1011, C001-REQ-1012, C001-REQ-1013, C001-REQ-1014, C001-REQ-1015, C001-REQ-1016, C001-REQ-1017, C001-REQ-1018
- **Interfaces:** C001-IF-012 (§3), C001-IF-014
- **Depends on:** C001-COMP-002, C001-COMP-007, C001-COMP-009
- **Owned data:** ContextAccount, recent-file list, compaction summary

### C001-COMP-009 — Prompt assembler
- **Name:** Prompt assembler (crate `oxigent-core`, system prompt and project context)
- **Status:** new
- **Responsibility:** builds and records the system prompt (custom, preset with append and environment block, or base prompt), loads and orders CLAUDE.md files into the project context, loads subdirectory context on demand, rebuilds both after compaction; holds the versioned prompt texts written from scratch.
- **Realizes:** C001-REQ-0227, C001-REQ-0743, C001-REQ-1006, C001-REQ-1007, C001-REQ-1009, C001-REQ-1101, C001-REQ-1102, C001-REQ-1103, C001-REQ-1104, C001-REQ-1105, C001-REQ-1106, C001-REQ-1107, C001-REQ-1108, C001-REQ-1109, C001-REQ-1110, C001-REQ-1111, C001-REQ-1112, C001-NFR-016
- **Interfaces:** C001-IF-014 (§3), C001-IF-010 (§8)
- **Depends on:** C001-COMP-001, C001-COMP-006, C001-COMP-016
- **Owned data:** SystemPromptSnapshot, ProjectContext, loaded context directories, prompt texts

### C001-COMP-010 — Credential resolver
- **Name:** Credential resolver (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** selects the credential by the fixed precedence, runs and refreshes the key helper, reports the credential source, redacts secrets.
- **Realizes:** C001-REQ-0203, C001-REQ-0205, C001-REQ-0206, C001-REQ-0207, C001-REQ-0208, C001-REQ-0209, C001-REQ-0210, C001-NFR-003
- **Interfaces:** C001-IF-001 (§5), C001-IF-014 (§2)
- **Depends on:** C001-COMP-002, C001-COMP-006, C001-COMP-016
- **Owned data:** Credential, CredentialSource, key-helper state

### C001-COMP-011 — File and search tools
- **Name:** File and search tools (crate `oxigent-tools`: Read, Write, Edit, Glob, Grep)
- **Status:** new
- **Responsibility:** implements the five file and search tools in-process, including encodings, size limits, prior-read rules and result filtering by Read deny rules.
- **Realizes:** C001-REQ-0401, C001-REQ-0402, C001-REQ-0403, C001-REQ-0404, C001-REQ-0405, C001-REQ-0406, C001-REQ-0407, C001-REQ-0408, C001-REQ-0409, C001-REQ-0410, C001-REQ-0411, C001-REQ-0412, C001-REQ-0413, C001-REQ-0414, C001-REQ-0415, C001-REQ-0416, C001-REQ-0417, C001-REQ-0418, C001-REQ-0419, C001-REQ-0420, C001-REQ-0421, C001-REQ-0422, C001-REQ-0423, C001-REQ-0424, C001-REQ-0425, C001-REQ-0426, C001-REQ-0427, C001-REQ-0428, C001-REQ-0429, C001-REQ-0430, C001-REQ-0431, C001-REQ-0432, C001-REQ-0433, C001-REQ-0434, C001-REQ-0435, C001-REQ-0436, C001-REQ-0437, C001-REQ-0438, C001-REQ-0439, C001-REQ-0440, C001-REQ-0441, C001-REQ-0442, C001-REQ-0443, C001-REQ-0444, C001-REQ-0445, C001-REQ-0446, C001-REQ-0447, C001-REQ-0448, C001-REQ-0449, C001-REQ-0450, C001-REQ-0451, C001-REQ-0452, C001-REQ-0453, C001-REQ-0454, C001-REQ-0747
- **Interfaces:** C001-IF-012, C001-IF-013
- **Depends on:** C001-COMP-002, C001-COMP-004, C001-COMP-005
- **Owned data:** read state per canonical path

### C001-COMP-012 — Bash tool
- **Name:** Bash tool (crate `oxigent-tools`)
- **Status:** new
- **Responsibility:** runs shell commands with timeouts, directory carry-over through a per-command directory report file named in `OXIGENT_CWD_FILE` and written by a fixed epilogue (the Windows path form under Git Bash), a start-directory check that resets a deleted directory with a notice and refuses the command with a `not_found` error result when the query's working directory is gone too (C001-IF-012 §9, C001-REQ-0531), environment overlay, exit-code classification and bounded output; reports single-file shell reads to the Edit tool.
- **Realizes:** C001-REQ-0322, C001-REQ-0323, C001-REQ-0431, C001-REQ-0501, C001-REQ-0502, C001-REQ-0503, C001-REQ-0504, C001-REQ-0505, C001-REQ-0506, C001-REQ-0507, C001-REQ-0508, C001-REQ-0509, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512, C001-REQ-0513, C001-REQ-0514, C001-REQ-0515, C001-REQ-0516, C001-REQ-0517, C001-REQ-0518, C001-REQ-0519, C001-REQ-0520, C001-REQ-0521, C001-REQ-0522, C001-REQ-0523, C001-REQ-0525, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530, C001-REQ-0531
- **Interfaces:** C001-IF-012, C001-IF-013
- **Depends on:** C001-COMP-004, C001-COMP-016
- **Owned data:** ShellState (current directory of the next command)

### C001-COMP-013 — Web tools
- **Name:** Web tools (crate `oxigent-tools`: WebFetch, WebSearch)
- **Status:** new
- **Responsibility:** fetches approved pages from the user's machine and answers through a secondary request; refuses loopback, unspecified and link-local hosts and the two cloud metadata addresses outside the link-local ranges, literally and after resolution, whatever approved the call; connects directly to the checked, pinned addresses by default, and through a proxy only with the application's opt-in (literal checks only); routes every lookup and connection through the connection seam used by C001-NFR-006 tests (C001-IF-012 §10); refuses a content-coded body and caps the page body at 10 MiB after the status and media-type checks, decodes the declared charset with `encoding_rs` and converts HTML with an own converter on the html5ever tokenizer (C001-T-005 outcome, `docs/dependencies.md`); searches through a secondary request with the server-side web search tool (`web_search_20250305`, C001-IF-014 §6); pushes the usage of every secondary response to the session's secondary-request ledger of C001-COMP-003, which carries it into the run, and counts WebSearch calls per turn by the ledger's turn number (C001-REQ-0627, C001-REQ-0624; Q-ratifycode-01, code `c50e7b1`).
- **Realizes:** C001-REQ-0601, C001-REQ-0602, C001-REQ-0606, C001-REQ-0607, C001-REQ-0608, C001-REQ-0609, C001-REQ-0610, C001-REQ-0611, C001-REQ-0612, C001-REQ-0613, C001-REQ-0614, C001-REQ-0615, C001-REQ-0616, C001-REQ-0617, C001-REQ-0618, C001-REQ-0619, C001-REQ-0620, C001-REQ-0621, C001-REQ-0622, C001-REQ-0623, C001-REQ-0624, C001-REQ-0625, C001-REQ-0626, C001-REQ-0627, C001-REQ-0628, C001-REQ-0629, C001-REQ-0630, C001-REQ-0631, C001-REQ-0632, C001-REQ-0633, C001-REQ-0634, C001-REQ-0635, C001-NFR-006
- **Interfaces:** C001-IF-012, C001-IF-013, C001-IF-014
- **Depends on:** C001-COMP-002, C001-COMP-003 (secondary-request ledger only), C001-COMP-004
- **Owned data:** WebFetch content cache (process memory, 15 minutes), per-turn search counter (keyed by the ledger's turn number)

### C001-COMP-014 — SDK facade
- **Name:** SDK facade (crate `oxigent`)
- **Status:** new
- **Responsibility:** the public API: `query()`, `Client`, `MessageStream`, options builder and its validation, validation of user input before it reaches the session, tool, permission, trust and diagnostics traits, the error enum; re-exports the protocol types; wires the core and tools crates.
- **Realizes:** C001-REQ-0101, C001-REQ-0111, C001-REQ-0122, C001-REQ-0135, C001-REQ-0136, C001-REQ-0140, C001-REQ-0141, C001-REQ-0142, C001-REQ-0143, C001-REQ-0144, C001-REQ-0147, C001-REQ-0148, C001-REQ-0149, C001-REQ-0150, C001-REQ-0151, C001-REQ-0153, C001-REQ-0154, C001-REQ-0213, C001-REQ-0235, C001-REQ-0236, C001-REQ-0238, C001-REQ-0526, C001-REQ-0302, C001-REQ-0303, C001-REQ-0325, C001-REQ-0326, C001-REQ-0314, C001-REQ-0710, C001-REQ-0711, C001-REQ-0725, C001-REQ-0801, C001-REQ-0820, C001-REQ-0821, C001-REQ-0829, C001-REQ-0910, C001-REQ-0923, C001-REQ-1017, C001-NFR-005, C001-NFR-010, C001-NFR-012, C001-NFR-014, C001-NFR-015
- **Interfaces:** C001-IF-001
- **Depends on:** C001-COMP-001, C001-COMP-002, C001-COMP-003, C001-COMP-004, C001-COMP-011, C001-COMP-012, C001-COMP-013
- **Owned data:** Options, OptionsBuilder, Query, Client and MessageStream handles

### C001-COMP-015 — CLI app
- **Name:** CLI app (cli crate, binary `oxigent`)
- **Status:** new
- **Responsibility:** parses flags and rejects usage errors, runs single-turn runs and line-based conversations on `Client` with a type-ahead queue that every prompt discards, renders text, json and JSON-lines output and reports error results on standard error, answers permission and trust requests at the terminal and shows every update that allow always saves, escapes control and bidirectional characters in every value written to standard error, resets terminal state before prompts and at exit once standard output has received a control character, maps outcomes to exit codes, handles Ctrl+C and termination signals, takes the Git Bash path and the WebFetch proxy opt-in from its environment variables; uses only the public crates (C001-IF-004).
- **Realizes:** C001-REQ-0810, C001-REQ-1201, C001-REQ-1202, C001-REQ-1203, C001-REQ-1204, C001-REQ-1205, C001-REQ-1206, C001-REQ-1207, C001-REQ-1208, C001-REQ-1209, C001-REQ-1210, C001-REQ-1211, C001-REQ-1212, C001-REQ-1213, C001-REQ-1214, C001-REQ-1215, C001-REQ-1216, C001-REQ-1217, C001-REQ-1218, C001-REQ-1219, C001-REQ-1220, C001-REQ-1221, C001-REQ-1222, C001-REQ-1223, C001-REQ-1224, C001-REQ-1225, C001-REQ-1226, C001-REQ-1227, C001-REQ-1228, C001-REQ-1229, C001-REQ-1230, C001-REQ-1231, C001-REQ-1232, C001-REQ-1233, C001-REQ-1234, C001-REQ-1235, C001-REQ-1236, C001-REQ-1237, C001-REQ-1238, C001-REQ-1239, C001-REQ-1240, C001-REQ-1241, C001-REQ-1242, C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-REQ-1246, C001-REQ-1247, C001-NFR-005, C001-NFR-010, C001-NFR-011, C001-NFR-013, C001-NFR-016
- **Interfaces:** C001-IF-004, C001-IF-005, C001-IF-006
- **Depends on:** C001-COMP-001, C001-COMP-014
- **Owned data:** parsed command line, terminal prompt state

### C001-COMP-016 — Process runner
- **Name:** Process runner (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** locates the shell (bash or zsh; Git Bash on Windows, never the WSL launcher), spawns commands in a process group or Job Object with empty standard input and the session environment overlay, and terminates whole process trees; used by the Bash tool and the key helper.
- **Realizes:** C001-REQ-0102, C001-REQ-0207, C001-REQ-0502, C001-REQ-0507, C001-REQ-0518, C001-REQ-0519, C001-REQ-0520, C001-REQ-0521, C001-REQ-0522, C001-REQ-0523, C001-REQ-0524, C001-NFR-002, C001-NFR-015
- **Interfaces:** C001-IF-012 (§9)
- **Depends on:** none
- **Owned data:** shell location, process-group and Job Object handles

## 3. Runtime flows
| Flow | Steps | Realizes |
|---|---|---|
| Query with tool use and permission prompt | 1 application or CLI sends a prompt (image data checked first); 2 turn setup: permission rules reloaded; then, at the first turn of a new persisted session and at each later turn while its transcript does not exist, project directory with `project.json`, `sessions/`, session lock (kept once taken) and transcript created; then the prompt's record appended and the prompt added to the history; a failure in this step ending the turn with `turn_setup_failed`, no request and the prompt kept neither in the history nor in the transcript (C001-IF-010 §1, §5; §6.2); 3 agent-loop request streams assistant messages; 4 stop `tool_use`; 5 input validated; 6 permission engine reaches the ask outcome with the narrowest suggested rule; 7 permission callback answers (CLI terminal prompt: typed-ahead input discarded, terminal state restored when earlier standard output held a control character, tool, input and the updates allow always saves shown, escaped); 8 updates applied to the target layer of their destination and saved; a changed input is validated and re-checked against deny rules; 9 tool runs; 10 results in one user message, transcript appended; 11 next request ends with `end_turn`; 12 result message | C001-REQ-0104, C001-REQ-0105, C001-REQ-0106, C001-REQ-0145, C001-REQ-0153, C001-REQ-0305, C001-REQ-0715, C001-REQ-0748, C001-REQ-0749, C001-REQ-0750, C001-REQ-0751, C001-REQ-0757, C001-REQ-0758, C001-REQ-0759, C001-REQ-0767, C001-REQ-0768, C001-REQ-0769, C001-REQ-0901, C001-REQ-0903, C001-REQ-1214, C001-REQ-1216, C001-REQ-1242, C001-REQ-1244, C001-REQ-1246; C001-TS-01006, C001-TS-01009, C001-TS-01088, C001-TS-0763, C001-TS-0764, C001-TS-0765, C001-TS-1234, C001-TS-1237, C001-TS-1238, C001-TS-1240 |
| Session start: settings, trust, credential, init | 1 options validated; 2 storage directory resolved (persisted session: `Error::Storage` when it cannot be, C001-IF-010 §1); 3 settings layers loaded; 4 trust decided (option, record, handler) for both project files, the handler asked only for sensitive keys in a loaded project file (CLI: typed-ahead input discarded, path and key names escaped), only a "trust and remember" answer recorded; 5 sensitive keys applied or withheld and reported; 6 credential and base URL selected; 7 new session ID, nothing created before the first turn's setup (C001-IF-010 §1); 8 system prompt and project context built; 9 init message | C001-REQ-0119, C001-REQ-0203, C001-REQ-0205, C001-REQ-0206, C001-REQ-0237, C001-REQ-0801, C001-REQ-0811, C001-REQ-0822, C001-REQ-0823, C001-REQ-0825, C001-REQ-0826, C001-REQ-0830, C001-REQ-0833, C001-REQ-0901, C001-REQ-1107, C001-REQ-1218, C001-REQ-1219, C001-REQ-1242; C001-TS-0801, C001-TS-0829, C001-TS-0833, C001-TS-0834, C001-TS-0843, C001-TS-02004, C001-TS-02012, C001-TS-01036, C001-TS-1241, C001-TS-1244, C001-TS-1248 |
| Compaction | 1 response context size reaches the threshold; 2 status `compacting`; 3 summary request; 4 history replaced; 5 system prompt rebuilt, project context and recent files re-injected; 6 compact boundary emitted and recorded; 7 status cleared; 8 next request | C001-REQ-1001, C001-REQ-1003, C001-REQ-1004, C001-REQ-1005, C001-REQ-1006, C001-REQ-1007, C001-REQ-1008, C001-REQ-1010; C001-TS-1001, C001-TS-1009, C001-TS-1012, C001-TS-1015, C001-TS-1017, C001-TS-1019, C001-TS-1023, C001-TS-1033 |
| Resume | 1 storage directory resolved (persisted session: `Error::Storage` when it cannot be), then ID checked and transcript found in any project; 2 session lock taken, persistence on or off, session-in-use error, or `Error::Storage` for another failure on the lock file; 3 records read (`Error::TranscriptUnreadable` when they cannot be); 4 recorded working directory becomes the primary working directory (warning when the `cwd` option differs, error when it no longer exists); 5 settings and trust of that directory; 6 dangling tool call closed, `Error::Storage` when its interrupted result cannot be appended (C001-IF-010 §1); 7 history from the last compaction, system prompt, model, mode and totals restored; 8 tools, directories and rules from the new options; 9 init and turns appended to the found transcript | C001-REQ-0904, C001-REQ-0911, C001-REQ-0912, C001-REQ-0913, C001-REQ-0914, C001-REQ-0915, C001-REQ-0916, C001-REQ-0917, C001-REQ-0918, C001-REQ-0919, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930, C001-REQ-1105; C001-TS-0916, C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0922, C001-TS-0923, C001-TS-0924 |
| Interrupt during a Bash command | 1 interrupt (SDK call or Ctrl+C); 2 process tree terminated; 3 call closed with an interrupted result; 4 result `aborted_tools`; 5 queued messages start the next turn or the CLI waits for input | C001-REQ-0137, C001-REQ-0138, C001-REQ-0311, C001-REQ-0518, C001-REQ-1239, C001-REQ-1240, C001-NFR-002; C001-TS-01071, C001-TS-01073, C001-TS-0534, C001-TS-1289, C001-TS-1291 |

## 4. Data view
| Entity | Owner | Store | Retention |
|---|---|---|---|
| Messages, turns, pending inputs | C001-COMP-003 | Memory; persisted as transcript records | Session lifetime; transcript until the user deletes it |
| Transcript records | C001-COMP-007 | `projects/<key>/sessions/<id>.jsonl` (C001-IF-009, C001-IF-010) | Until the user deletes them (no automatic clean-up) |
| Session lock | C001-COMP-007 | `sessions/<id>.lock`, OS file lock; new persisted sessions, and resumed or continued sessions whatever their persistence | From the start (resumed or continued session) or the setup of the first turn, or of a later turn while the session's transcript does not exist (new session, C001-IF-010 §5), while the session is open, a failed setup included; released by the OS on process death |
| Spill files | C001-COMP-007 (location), C001-COMP-004 and C001-COMP-012 (content) | `projects/<key>/spill/<id>/`, or a temporary directory | Persisted: with the transcript; persistence off: deleted at query end |
| User settings file | C001-COMP-006 | `settings.json` (C001-IF-007) | Until the user changes it |
| Saved-permission file | C001-COMP-006 | `projects/<key>/permissions.json` (C001-IF-007) | Until the user changes it |
| Trust record | C001-COMP-006 | `trust.json` (C001-IF-008) | Until the user changes it |
| Project settings and CLAUDE.md | external (project) | Project directories, read only | — |
| Model table | C001-COMP-002 | Compiled into `oxigent-model` (C001-IF-015) | Per release |
| Credentials | C001-COMP-010 | Memory only, `Secret` type | Session lifetime |
| WebFetch cache | C001-COMP-013 | Process memory | 15 minutes per URL |
| Secondary-request ledger (usage of WebFetch and WebSearch secondary responses not yet drained, turn number, model of the latest agent-loop request) | C001-COMP-003; filled by C001-COMP-013 | Process memory | Session lifetime; usage drained after each tool batch and at turn end |
| Context account, system prompt snapshot, project context | C001-COMP-008, C001-COMP-009 | Memory; prompt snapshot also in the transcript | Session lifetime |

## 5. Deployment view
| Unit | Runs where | Contains |
|---|---|---|
| P-02 application process | Developer's or server host, Linux, macOS or Windows (C001-NFR-015); the application's tokio runtime | Library crates C001-COMP-001 to C001-COMP-014 and C001-COMP-016, linked statically |
| `oxigent` binary | User's terminal or CI job; its own multi-thread tokio runtime | C001-COMP-015 plus the library crates |
| Shell processes | Child processes of the runtime, one per Bash command or key-helper run, in their own process group or Job Object | bash, zsh, or Git Bash on Windows |
| Storage directory | Local file system of the user running the process | C001-IF-010 files |
| Anthropic Messages API, web hosts | Remote, over HTTPS (rustls) | External |

No server component, no daemon, no telemetry endpoint (C001-CON-05). Publishing to crates.io waits
for the RK-1 review (C001-CON-11).

## 6. Cross-cutting concerns
| Concern | Approach |
|---|---|
| Security: secrets | `Secret` type with redacted `Debug` and `Display`; `env` values and key-helper output treated as secrets; error and diagnostic texts name sources, never values (C001-INV-13, C001-NFR-003) |
| Security: network | Only the base URL and approved WebFetch targets; server-side web tools only in secondary requests after approval; model requests honour the proxy variables and follow no redirect, so the credential header never reaches a host a redirect names (C001-REQ-0241), WebFetch page requests connect directly unless the application opts in (C001-IF-014 §2, C001-IF-012 §10); no update check or telemetry (C001-INV-14, C001-CON-05, C001-NFR-006) |
| Security: files | Own files owner-only and atomically replaced (C001-CON-17); Claude Code's files never written (C001-INV-12); storage directory and `.claude` are protected paths (C001-IF-011 §6) |
| Security: threat model | §6.1 |
| Observability | One mechanism: the `DiagnosticSink` of C001-IF-001 §12 (optional `tracing` forwarding behind a cargo feature); nothing is written anywhere without a sink (C001-REQ-0152); no telemetry |
| Error handling | Typed `oxigent::Error` for API failures (C001-IF-001 §13); in-band result messages for turn outcomes; error tool results for tool failures; tool handlers and callbacks on their own tasks so a panic becomes an error result or a denial (C001-CON-18); catalogue in [errors.md](../50-interfaces/errors.md) |
| Configuration | Precedence: dedicated options, then settings layers programmatic, saved-permission, local, project, user (C001-REQ-0811, C001-REQ-0812); the SDK loads no file unless sources are listed, the CLI app lists all three (C001-REQ-0802, C001-REQ-1204) |
| Concurrency and cancellation | One session task owns the session state and serialises turns; read-only tool groups run on spawned tasks; a cancellation token tree (session, turn, call) drives interrupt, cancel and drop; dropping the last handle cancels the token (C001-IF-001 §14) |
| Performance | No blocking I/O on the session task (file I/O through `spawn_blocking` or async file APIs); settings parsed once per turn; NFR-001 benchmark with the mocked model client in four scenarios |
| Portability | Same Bash grammar on every OS (Git Bash on Windows); Windows path forms mapped; modes on Unix only; CI matrix with and without Git Bash (C001-NFR-015) |
| Versioning | `#[non_exhaustive]` on public enums and read structs; `cargo-semver-checks` from the first release (C001-NFR-014); schema files versioned (`v1`) |
| Dependencies | Each crate justified in 20-plan (constitution Principle 7); no OpenSSL or native-tls (C001-NFR-004); one explicit rustls provider, no process-wide provider installed, `aws-lc-sys` banned while ring is the provider (C001-CON-19); `cargo deny` for licences and advisories (C001-NFR-005) |

### 6.1 Threat model
| Asset | Threat | Mitigation | Residual risk |
|---|---|---|---|
| User files outside the project | Model-requested tool calls read or write them, also through a linked directory or a case variant of a denied path, or through an "allow always" answer that widens access beyond the call on screen | Working directories, Read and Edit rules, `blockReadsOutside` / `blockWritesOutside`; paths checked in lexical and resolved form, the deepest existing ancestor resolved for new files, compared under the file system's case rule (C001-REQ-0737, C001-REQ-0738; C001-IF-011 §6, §8); a callback-changed input re-checked against deny rules (C001-REQ-0767); suggestions name only the call's own target (for Glob and Grep the search directory, whose Read rule covers the paths below it), never a working directory, and the CLI prompt shows every update allow always saves, marking a rule that covers a whole directory (C001-IF-011 §3, §9; C001-IF-004) | Bash commands run with the user's rights; Bash rules are not a security boundary (RK-6): `sh -c`, absolute paths or interpreters bypass command-text rules. The OS sandbox (RC-28) is later. On macOS the case rule is unknown for every path, because the pinned `nix` offers no safe `_PC_CASE_SENSITIVE` query (C001-IF-011 §6; C001-ADR-008, C001-T-003 outcome): both comparisons run and the stricter outcome applies, so a case variant of an allowed path or of a working directory gets a prompt where it would have matched. This costs prompts, not protection; accepted until the dependency offers the query (Q-macoscase-01, answered by P-01 in Round 12). |
| Agent configuration (trust, approvals, shell start-up files) | Model writes `.oxigent`, `.claude`, `.bashrc` or `.git` (or `.GIT` on a case-insensitive file system) to widen its own rights | Protected paths need the user or `bypassPermissions` (C001-INV-07), names compared under the case rule (C001-REQ-0742) | Bash commands not recognised as writes (for example `python -c`) still need approval only by rule or prompt |
| Settings committed to a repository | A collaborator's `.claude/settings.json` or committed `.claude/settings.local.json` allows commands, sets `env` to redirect API traffic, or adds a key helper | Workspace trust withholds the sensitive keys of both files; the handler is asked only for keys in a loaded file; trust only from the storage directory; a refusal is never recorded, so it cannot be turned into a silent default; no permission update can remove a rule of these files (C001-INV-07, C001-INV-08, C001-REQ-0770, Q-trustlocal-01, Q-trustno-01; C001-IF-011 §10) | A user who trusts a folder accepts its settings |
| The user's approval decision | Model-steered tool input, a folder name, or key names and rule texts of an untrusted settings file printed as warnings just before a prompt, carry terminal control or bidirectional characters that disguise or fake the approval or trust prompt; model-steered result text on standard output leaves terminal state (concealed or same-colour text, palette, character set, scroll region, autowrap) that hides a later prompt; a line typed ahead answers a prompt the user has not seen | Visible escapes in every value written to standard error, only the app's fixed texts excepted (C001-REQ-1242; C001-IF-004 "Escaping of untrusted text"); once standard output has received a control character, a fixed restore sequence on standard error before every later prompt, at the input prompt and at exit (C001-IF-004 "Terminal state"); typed-ahead input and unread terminal input, terminal replies included, discarded when a prompt appears, prompt answers never queued (Q-typeahead-02; C001-IF-004 "Terminal input") | The user must still read the prompt. Result text on standard output stays unescaped as data for scripts (C001-REQ-1202); what the restore sequence does not reset remains: a window title, a clipboard write (OSC 52), a cleared screen, terminal-specific sequences outside the list, and terminal replies that join the next line at the input prompt. Text that reaches the terminal through another program (for example `tee`) can arrive after the restore sequence written at exit. Under Git Bash's mintty without a pseudo console the terminal's input flush fails and is best-effort (Q-mintty-01, C001-ADR-010; C001-IF-004 "Terminal input"): a partial line typed before the prompt and held by the MSYS pseudo-terminal layer survives and joins the prompt's answer; queued lines are still discarded and the restore sequence is still written (C001-IF-004 "Terminal state") |
| Credentials | Leak through logs, errors, transcripts, output | C001-INV-13; owner-only file modes | Secrets present in tool output the model reads (for example `cat .env`) land in transcripts, which are owner-only |
| Network | Model exfiltrates data through web calls, or reaches local services or cloud metadata credentials through WebFetch | Every web call approved by the user, a user rule or a user-selected mode; no built-in allow list (C001-INV-14); loopback, unspecified, link-local (169.254.0.0/16, fe80::/10) and dotless hosts and the cloud metadata addresses `100.100.100.200` (Alibaba Cloud) and `fd00:ec2::254` (AWS) refused in every spelling whatever approved the call, resolved addresses checked and pinned on direct connections, redirects re-checked and capped at 10 (C001-REQ-0612, C001-REQ-0614, Q-webfetch-01, Q-webfetch-02; C001-IF-012 §10); page requests connect directly by default, so a proxy cannot resolve a checked name to another address (C001-REQ-0628, Q-proxy-01) | Approved calls and Bash commands with network access (when allowed by rule) can carry data out. Private-network hosts (RFC 1918), the rest of unique-local fc00::/7 and the rest of the shared address space 100.64.0.0/10 (RFC 6598: VPN and carrier-grade NAT hosts) are reachable after approval by decision (Q-webfetch-01, Q-webfetch-02), and so is a metadata service of another provider at an address outside the refused list. Addresses reached through translation prefixes (for example NAT64 `64:ff9b::/96`) are not refused. With the application's proxy opt-in, only the literal-host checks apply: a name that resolves to a refused address is reachable through the proxy (documented weaker check, C001-IF-001 §7); the CLI app gives the opt-in only when its user sets `OXIGENT_WEBFETCH_PROXY` (C001-REQ-1247; C001-IF-004) |
| Host application | Panics, environment changes, runaway processes | No panic on recoverable conditions; host environment untouched; process trees killed; spawned tasks contained (C001-INV-12, C001-CON-18) | A custom tool handler can block a thread; handlers are trusted code |
| Host machine resources: process trees of Bash commands and the key helper | A command leaves processes running after a stop (interrupt, cancel, timeout, drop) or after the host process ends | Unix: a process group per command, SIGTERM and SIGCONT, 500 ms grace, SIGKILL, the call ended only when the group is empty; Windows: a Job Object with kill-on-close and kill-on-drop, terminated on stop, the call ended only when the job is empty (C001-REQ-0518, C001-NFR-002; C001-IF-012 §9; C001-ADR-003). Job Object assignment: the child starts suspended and is assigned to its job before any of its code runs (C001-T-003 outcome, `docs/dependencies.md`), so no child escapes the job and no residual risk remains on this point | Accepted (C001-ADR-003, recorded under Q-specrev-01): on Unix a command that calls `setsid` or `setpgid` leaves the process group and survives the stop; a process in uninterruptible sleep cannot be killed within the C001-NFR-002 bound; when the host process dies abruptly, Unix process groups are not cleaned up (Windows jobs are, through kill-on-close). A directory report file of a host process that died abruptly stays in the temporary directory, holding at most a directory path (C001-IF-012 §9) |
| `bypassPermissions` | Enabled by a file or as root | C001-INV-09 | A user who opts in accepts unprompted execution |
| The user's control of a running turn in the CLI app (Windows) | The `oxigent` binary is started from a parent that ignores Ctrl+C (for example Git Bash) and inherits that flag, so Ctrl+C raises no CTRL_C_EVENT and does not interrupt the turn (C001-REQ-1239) | Ctrl+Break still ends the run with exit 143 (C001-REQ-1234); the binary keeps the Ctrl+C processing it inherits and calls no `SetConsoleCtrlHandler`, which has no safe wrapper in the pinned set (C001-CON-16; C001-ADR-011 rule 8); the parity notes state the gap (C001-T-088, C001-T-099) | Accepted by P-01 (Q-ctrlcinherit-01, answered in Round 14 of the 10-spec questions log, "Accept residual risk"; C001-RISK-028): in that setting a user cannot interrupt a turn with Ctrl+C and must use Ctrl+Break, which ends the whole run instead of the turn |

### 6.2 Decisions taken in this step and candidates for 20-plan ADRs
Settled here because requirements delegated them to the interface or architecture step:
diagnostics as a sink trait (C001-IF-001 §12); cancellation by handle, `cancel()` and drop
(§14); closure-friendly handler traits that settle C001-AS-03; session-in-use by OS file lock
(C001-IF-010 §5); lost-update protection by lock file plus atomic replace (C001-IF-010 §6);
project key by FNV-1a (C001-IF-010 §3); token estimate of 4 bytes per token (C001-IF-012 §3);
tool-name pattern and schema dialect (C001-IF-012 §2); safe-variable, read-only command and
protected-path lists (C001-IF-011); CLI flag names, exit codes and `OXIGENT_GIT_BASH_PATH`
(C001-IF-004). Settled in the revision of this step: per-platform case-sensitivity determination
and the two path forms (C001-IF-011 §6, §8); the prompt escape form `\u{<hex>}` and the
no-terminal trust answer given through the trust handler rather than the trust option, so that a
recorded folder stays trusted in unattended runs (C001-IF-004); an unknown Grep type classified as
`invalid_input` (C001-IF-012 §8); `Error::InvalidInput` with code ERR-INP-001 (C001-IF-001 §13);
the subtype paired with each terminal reason (C001-IF-002 §5, enforced in C001-IF-003); the trust
record reduced to trusted folders (C001-IF-008). Settled in the spec-review fixes, applying P-01's
Round 8 answers:

- the no-terminal trust answer, confirmed (Q-trustcli-01);
- the type-ahead queue discarded at every prompt (Q-typeahead-02; C001-IF-004);
- the WebFetch proxy opt-in `web_fetch_via_proxy` with literal checks only, and the connection seam
  for C001-NFR-006 (Q-proxy-01; C001-IF-001 §7, C001-IF-012 §10);
- link-local addresses refused (Q-webfetch-01).

Settled in the same fixes, applying P-01's Round 9 answer: the CLI app's WebFetch proxy opt-in
through the environment variable `OXIGENT_WEBFETCH_PROXY`, so that the flag set stays that of
C001-DEC-010 (Q-proxycli-01; C001-IF-004).

Settled in the final interface fixes before G2, applying P-01's Round 10 answer: the cloud
metadata addresses `100.100.100.200` and `fd00:ec2::254` refused as two single addresses in every
spelling and after resolution, the rest of fc00::/7 and 100.64.0.0/10 left reachable after
approval (Q-webfetch-02; C001-IF-012 §10). Also settled in those fixes: a fixed terminal restore
sequence on standard error before prompts and at exit once standard output has received a control
character, chosen over escaping standard output so that scripts keep the raw result text and the
reset also covers text that reaches the terminal through another program (C001-IF-004 "Terminal
state"); a Read or Edit rule naming a directory covering the paths below it, with the prompt line
saying so (C001-IF-011 §3; C001-IF-004).

Further decisions taken in the same fixes:

- narrowest-rule suggestions and allow always limited to shown updates (C001-IF-011 §9;
  C001-IF-004);
- escaping of every untrusted value on standard error (C001-IF-004);
- permission updates acting on the target layer of their destination, failed saves applied again
  after each reload (C001-IF-011 §10);
- a resumed session running in its recorded working directory (C001-IF-001 §10, C001-IF-010 §4);
- the backoff jitter kept within `max_backoff` (C001-IF-001 §4);
- the trust handler asked only for sensitive keys in a loaded file (C001-IF-001 §9).

ADR candidates for 20-plan, each a dependency or library choice: (1) Messages API client and TLS
crypto provider — OQ-2 (Q-mclient-01), deferred by the ideation and not decided here
(C001-CON-14); (2) Bash parser, `brush-parser` or own (C001-IF-011 §4.1); (3) process-group and Job
Object handling, `process-wrap` or own on a safe syscall crate (C001-CON-16); (4) JSON Schema
validator; (5) HTML-to-Markdown converter; (6) glob and grep libraries (`globset`, `ignore`,
`grep-*`); (7) CLI argument parser; (8) effective-user-ID check on Unix and the macOS
case-sensitivity query (C001-IF-011 §6, C001-CON-16); (9) URL host parser, name
resolution with address pinning, proxy support behind the opt-in and the test connector mechanism
for WebFetch (C001-IF-012 §10); (10) terminal input-buffer flush on Linux, macOS and Windows, and
the Windows virtual-terminal-processing query that gates the restore sequence, through a safe API
(C001-IF-004, C001-CON-16).

20-plan decided these candidates in C001-ADR-001 to C001-ADR-010, one ADR per candidate in the
order above. The spec revision of C001-T-100 records the outcomes that change the spec (Q-specrev-01;
`docs/dependencies.md` for the C001-T-003, C001-T-004 and C001-T-005 outcomes):

- (1) the rustls provider rule C001-CON-19 and the proxy value check of C001-IF-014 §2;
- (2) the parser types kept inside the Bash-analysis adapter of C001-COMP-005;
- (3) the directory report file that replaces file descriptor 3 (C001-IF-012 §9, Q-bashcwd-01) and
  the process-tree residual risks of §6.1;
- (4) in-memory `$ref` resolution and the `regex`-crate pattern engine (C001-IF-012 §2);
- (5) an own HTML-to-Markdown converter on the html5ever tokenizer, because the first choice failed
  the C001-T-005 robustness gate (superseding ADR in 20-plan), plus the body cap and charset
  decoding of C001-IF-012 §10 (Q-webfetchbody-01, Q-webfetchcharset-01, Q-webfetchcharset-02);
- (8) no safe `_PC_CASE_SENSITIVE` query in the pinned `nix`, so macOS stays on unknown
  (C001-IF-011 §6, Q-macoscase-01);
- (10) the event-level drain on Windows consoles, the failed console-mode query counted as
  interpreting control sequences, and the best-effort flush (C001-IF-004, Q-mintty-01).

Settled in the critic fixes of that revision, applying P-01's answers of Rounds 14 and 15 of the
10-spec questions log:

- the JSON form of the permission values, `snake_case` in field names and enum values with a
  parity note on the reference's camelCase (Q-permjson-01, defect D-001; C001-IF-002 §6,
  C001-IF-003 `$defs`);
- no redirect followed by the model client, a 3xx answer being the non-retried API error
  ERR-API-009 (Q-apiredirect-01, C001-REQ-0241; C001-IF-014 §2, §7);
- a deleted session directory reset to the working directory with the notice at the next start
  (Q-bashcwdgone-01, C001-REQ-0531; C001-IF-012 §9);
- the inherited "ignore Ctrl+C" flag on Windows accepted as a residual risk (Q-ctrlcinherit-01;
  §6.1, C001-ADR-011 rule 8).

Settled applying P-01's Round 16 answer: a Bash command whose start directory and the query's
working directory both no longer exist is not run, the call giving a `not_found` error result
(ERR-TOOL-009) that names the working directory (Q-bashwdgone-01, C001-REQ-0531; C001-IF-012 §9).

Taken by the architect in the same fixes (C001-IF-012 §9, §10): the epilogue writes the Windows
form of the final directory under Git Bash (`pwd -W`), so mount points such as `/tmp` no longer give
bad reports (critic CR-25); the epilogue runs under `set +eu` with its redirection errors silenced
(CR-36); the report file is opened without following links and without blocking (CR-27); the body
cap comes after the redirect, status and media-type checks, counts the bytes received, and page
requests decode no content coding and refuse a content-coded body (CR-30, C001-REQ-0635).

Settled in the revision for the implementer hand-off after C001-M-04
(`docs/handoffs/chg-001-spec-revision-handoff.md`), applying P-01's answers of Rounds 17 to 20 of
the 10-spec questions log and P-01's decision on defect D-011, which is recorded in that hand-off
(§2 D-011), not in the questions log:

- one error enum for the functions of `oxigent`; the protocol crate's errors convert with `From`,
  `ProtocolError` into the new `Error::Protocol` (ERR-INP-002) (Q-errscope-01, D-003; C001-IF-001
  §13, C001-IF-002 §1);
- optional `reviewed`, `price_tiers` and `thinking.disabled` in the model table (Q-modeltable-01,
  D-002; C001-IF-015);
- suggested Read and Edit updates holding one rule per path form (Q-suggestforms-01, D-008;
  C001-IF-011 §9); `env` stripped for the Bash exit-code rule only (Q-envexit-01, D-010;
  C001-IF-012 §9); the key-helper warning naming the credential source (Q-keyhelpertext-01,
  D-009; `errors.md` ERR-DIAG-009);
- update locks that wait for up to 5 s with the operating system's blocking lock call, with no
  polling interval (D-011; C001-IF-010 §5). P-01 on 2026-12-02: "make waiting writers take turns
  fairly, or use a blocking lock wait" (`docs/handoffs/chg-001-spec-revision-handoff.md` §2
  D-011). The revision takes the second alternative, the blocking lock wait (code `f254486`), and
  does not claim the first: the order in which waiting writers get the lock is the operating
  system's, and the 5 s deadline bounds the wait on every platform (C001-IF-010 §5, critic CR-48);
- recorded as built (Q-serdeasbuilt-01, Q-diagserde-01, Q-modechangemsg-01, Q-ruleparens-01;
  C001-IF-002 §1, §4, §7, C001-IF-011 §2): unknown fields kept on message-level structs only,
  required nullable fields written as `null`, the closed `DiagnosticCode` enum with a text form
  and no serde form, the permission-mode change reported by the `status` message, balanced
  parentheses in rule specifiers;
- the seven decisions taken in code, ratified (Q-ratifycode-01): the pinned WebSearch tool
  version (C001-IF-014 §6, settling C001-ADR-001 follow-up 2), the media-type text for a response
  refused for both media type and coding (C001-IF-012 §10, CR-42), the failure kinds of secondary
  requests and the WebFetch proxy failure text (C001-IF-012 §10, §11; `errors.md`), the star
  check before the rule grammar (C001-IF-011 §2), the session's secondary-request ledger
  (C001-COMP-003, C001-COMP-013) and the bare-deny filter after tool registration (C001-IF-012
  §1).

Settled in the same revision, applying P-01's answers of Rounds 21 to 23 of the 10-spec questions
log:

- an `--allowed-tools` value whose tool-name part contains `*` is not parsed by the CLI app and
  goes to the SDK, which ignores the allow rule with warning ERR-DIAG-005, so it is no usage error
  (Q-clistarrule-01; C001-IF-004 "Rule values", amendment of C001-ADR-007 rule 2);
- WebSearch keeps the results received when the secondary response also holds error blocks; an
  error result of kind `network_failure` (ERR-TOOL-020) naming the `error_code` only when no
  search result arrived (Q-websearcherr-01, critic CR-43, amending Q-ratifycode-01 for WebSearch;
  C001-IF-012 §11);
- no suggested update for a call that an ask rule sent to the permission callback, as for a write
  that a protected path sent there; the decision reason (`AskRule`, `ProtectedPath`) decides, not
  the name of the path (Q-askrulesuggest-01, critic CR-46, CR-53; C001-IF-011 §9, C001-IF-001 §8),
  with a code change in C001-T-130;
- suggestions for Bash calls whose redirection or `tee` target gives the ask outcome stay a known
  gap, recorded as defect D-012 on C001-REQ-0749 and fixed later (Q-bashredirsuggest-01;
  C001-IF-011 §9, Bash row), before C001-M-06 (Q-redirfix-01, Round 7 of the 20-plan questions
  log).

Settled in the same revision, applying P-01's answer in Round 24 of the 10-spec questions log:

- a Bash call with a subcommand whose leading assignment no allow rule can match carries the
  suggestions as built: an empty list, or rules for its other subcommands, which do not approve
  the call (`FOO=bar make && cargo build` gets `Bash(cargo build)`). The partial list is defect
  D-013, folded into D-012 and fixed with it (Q-bashassignsuggest-01, critic CR-52; C001-IF-011 §9
  "Excluded Bash calls").

Settled in the revision for defects D-016 to D-018, applying P-01's answer in Round 27 of the
10-spec questions log: a new session's project directory with `project.json`, `sessions/` and
transcript are created during the first turn's setup, and a failure there ends that turn with
`turn_setup_failed` (C001-REQ-0145); `Error::Storage` is kept for a storage directory that cannot
be resolved at start (Q-transcriptcreate-01, D-017; C001-IF-010 §1, `errors.md` ERR-STO-001).
Taken by the architect in the same revision: a new session, a fork's new session included, takes
its session lock in that step, before the transcript is created, while a resumed or continued
session keeps taking it at start (C001-IF-010 §5). Applying P-01's answer in Round 28
(Q-resumestorage-01): a resumed session, or a continued session that found its transcript, also
gets `Error::Storage` at start when its session lock file cannot be opened or locked for a reason
other than a lock held elsewhere, or when the interrupted-call result cannot be appended to its
transcript (C001-REQ-0917). A storage failure at start is `Error::Storage`; one inside a turn ends
that turn with a result message (C001-REQ-0145; C001-IF-010 §1, `errors.md` ERR-STO-001).

Taken by the architect in the same revision, for critic findings CR-61, CR-63 and CR-64:

- **Retry of a new session's files.** When the files of a new persisted session cannot be created
  at the first turn's setup, the session stays open and the setup of each later turn tries again
  while its transcript does not exist, after the turn-start settings reload (C001-SPEC-STATES §1;
  C001-IF-010 §1). Rejected alternative: every later turn of that session fails without trying, which turns a
  passing cause (a full disk, a regular file the user then removes) into a session that can only
  be closed, as C001-IF-014 §2 avoids for a rejected proxy value ("the next turn evaluates
  again").
- **Content of a transcript created at a later turn.** It holds what the session's history holds:
  its `session_start` record, for a fork the copied records, then the records of that turn on. A
  turn that ends with `turn_setup_failed` adds its user message neither to the history nor to the
  transcript (C001-SPEC-STATES §1), so a resume restores the history that
  later requests send (C001-REQ-0912). Rejected alternative: recording the earlier failed prompts
  first, which would make a resumed session send messages the live session never sent.
- **Storage directory before the lookup.** The storage directory is resolved at start before the
  settings load and the session lookup, so a persisted resume or continue without one fails with
  `Error::Storage`, not `Error::SessionNotFound`; an I/O failure of the lookup counts as no match
  (C001-SPEC-STATES §5, Resolving; C001-IF-010 §1, §4).
- **Session lock and persistence.** A new session whose persistence is off creates no lock file;
  a resume, or a continue that found its transcript, takes the lock whether its persistence is on
  or off, so C001-REQ-0919 holds for it (C001-IF-010 §5).

Taken by the architect in the same revision, for critic findings CR-69 and CR-70:

- **Session lock after a failed setup.** When a new session's setup fails after its session lock
  is taken, the session keeps the lock until it is closed, cancelled or dropped, and the setup of
  a later turn does not open the lock file again: it creates only what is still missing, and
  replaces a file at the transcript's path that is no transcript (C001-IF-010 §1, §4, §5).
  Rejected alternative: release the lock on that failure and take it again at the next setup, as
  a failure at start does (Q-resumestorage-01). At start no session opens; here the session stays
  open, and a released lock would leave it open without its lock (C001-INV-10). Once its
  transcript exists, for example when only a fork's copy failed, a continue from the same
  directory could take the session while it is open, and both would append to its transcript; a
  file that is no transcript is found by no lookup (C001-IF-010 §4).
- **Prompt record before the history.** The record of a turn's user message is appended before
  the message joins the history, so a failed append before the first request ends the turn with
  `turn_setup_failed` and leaves the message in neither, as every other `turn_setup_failed` turn
  does (C001-SPEC-STATES §1; C001-IF-010 §1). History and transcript therefore stay equal, and a
  resume restores the history that later requests send (C001-REQ-0912). Rejected alternative:
  narrow the rule to the failures before the prompt is added (key helper, turn-start reload and
  proxy check, files of a new session) and keep the prompt in the history after a failed append.
  The live session would then send a prompt that the transcript lacks, a resume would restore a
  different history, and the next turn's prompt would follow it as a second user message in a
  row.

Taken by the architect in the same revision, for critic findings CR-73 and CR-74:

- **What counts as a transcript.** A file whose first line is a complete `session_start` record
  is a transcript, judged from the file alone by every lookup and by the later setup of its own
  session. An empty file, or one holding only a cut first line, which a failed or killed setup can
  leave, is none: a resume counts it as no match and a continue skips it (C001-IF-010 §1, §4).
  Rejected alternatives: report such a file as a transcript that cannot be read (ERR-SES-004),
  which would fail every continue in its directory, while that file is the most recent, until the
  user deletes a file of a session that never ran a turn; create the transcript under a temporary name and rename it into place, which
  leaves the temporary files of killed setups in `sessions/`, where no rule removes them
  (C001-IF-010 §9).
- **Cut line before an append.** Before it appends, the session store removes a final line
  without `\n`, left by a kill or by a failed append, so that the next record starts on a line of
  its own (C001-IF-009). A cut line is no record, so C001-INV-10 holds. Rejected alternative:
  start the next record with `\n`, which keeps the cut line as an invalid line inside the
  transcript and makes it unreadable (ERR-SES-004).

## 7. Constraints
See [constraints.md](constraints.md).

## 8. Diagrams

### 8.1 Component view
```mermaid
flowchart LR
  subgraph cli["cli crate"]
    C001_COMP_015["C001-COMP-015 CLI app"]
  end
  subgraph facade["oxigent"]
    C001_COMP_014["C001-COMP-014 SDK facade"]
  end
  subgraph tools["oxigent-tools"]
    C001_COMP_011["C001-COMP-011 File and search tools"]
    C001_COMP_012["C001-COMP-012 Bash tool"]
    C001_COMP_013["C001-COMP-013 Web tools"]
  end
  subgraph core["oxigent-core"]
    C001_COMP_003["C001-COMP-003 Agent runtime"]
    C001_COMP_004["C001-COMP-004 Tool framework"]
    C001_COMP_005["C001-COMP-005 Permission engine"]
    C001_COMP_006["C001-COMP-006 Settings and trust"]
    C001_COMP_007["C001-COMP-007 Session store"]
    C001_COMP_008["C001-COMP-008 Context manager"]
    C001_COMP_009["C001-COMP-009 Prompt assembler"]
    C001_COMP_010["C001-COMP-010 Credential resolver"]
    C001_COMP_016["C001-COMP-016 Process runner"]
  end
  subgraph model["oxigent-model"]
    C001_COMP_002["C001-COMP-002 Model client"]
  end
  subgraph protocol["oxigent-protocol"]
    C001_COMP_001["C001-COMP-001 Protocol types"]
  end
  C001_COMP_015 --> C001_COMP_014
  C001_COMP_015 --> C001_COMP_001
  C001_COMP_014 --> C001_COMP_001
  C001_COMP_014 --> C001_COMP_002
  C001_COMP_014 --> C001_COMP_003
  C001_COMP_014 --> C001_COMP_004
  C001_COMP_014 --> C001_COMP_011
  C001_COMP_014 --> C001_COMP_012
  C001_COMP_014 --> C001_COMP_013
  C001_COMP_011 --> C001_COMP_002
  C001_COMP_011 --> C001_COMP_004
  C001_COMP_011 --> C001_COMP_005
  C001_COMP_012 --> C001_COMP_004
  C001_COMP_012 --> C001_COMP_016
  C001_COMP_013 --> C001_COMP_002
  C001_COMP_013 --> C001_COMP_003
  C001_COMP_013 --> C001_COMP_004
  C001_COMP_003 --> C001_COMP_001
  C001_COMP_003 --> C001_COMP_002
  C001_COMP_003 --> C001_COMP_004
  C001_COMP_003 --> C001_COMP_005
  C001_COMP_003 --> C001_COMP_006
  C001_COMP_003 --> C001_COMP_007
  C001_COMP_003 --> C001_COMP_008
  C001_COMP_003 --> C001_COMP_009
  C001_COMP_003 --> C001_COMP_010
  C001_COMP_004 --> C001_COMP_001
  C001_COMP_004 --> C001_COMP_005
  C001_COMP_004 --> C001_COMP_007
  C001_COMP_005 --> C001_COMP_001
  C001_COMP_005 --> C001_COMP_006
  C001_COMP_006 --> C001_COMP_001
  C001_COMP_007 --> C001_COMP_001
  C001_COMP_008 --> C001_COMP_002
  C001_COMP_008 --> C001_COMP_007
  C001_COMP_008 --> C001_COMP_009
  C001_COMP_009 --> C001_COMP_001
  C001_COMP_009 --> C001_COMP_006
  C001_COMP_009 --> C001_COMP_016
  C001_COMP_010 --> C001_COMP_002
  C001_COMP_010 --> C001_COMP_006
  C001_COMP_010 --> C001_COMP_016
  C001_COMP_002 --> C001_COMP_001
```

### 8.2 Runtime flows
One sequence diagram per flow of §3, each naming the TS IDs it realizes:
- [sequences/query-tool-permission.md](sequences/query-tool-permission.md) — query with tool use and permission prompt
- [sequences/session-start.md](sequences/session-start.md) — session start: settings, trust, credential, init
- [sequences/compaction.md](sequences/compaction.md) — compaction
- [sequences/resume.md](sequences/resume.md) — resume
- [sequences/interrupt.md](sequences/interrupt.md) — interrupt during a Bash command
