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
  sdk -->|"spawn: commands, key helper, Windows session query"| shell["bash, zsh or Git Bash"]
  sdk -->|"spawn: OS-version lookup, macOS and Windows"| osver["sw_vers or cmd /D /C ver"]
  sdk -->|"read"| proj["Project files: .claude/settings*.json, CLAUDE.md"]
  sdk -->|"read and write"| store["Storage directory ~/.oxigent"]
```

| External actor or system | Interaction | Boundary rule |
|---|---|---|
| P-02 application | Calls `query()` and `Client` (C001-IF-001, C001-IF-002) | Runs the SDK on its own tokio runtime (C001-CON-15) |
| P-03 user, scripts | Run the `oxigent` binary (C001-IF-004 to C001-IF-006, C001-IF-016) | Terminal prompts on standard error only |
| Anthropic Messages API | Agent-loop, summary and secondary requests (C001-IF-014) | Base URL configured by the user; rustls only (C001-CON-05, C001-NFR-004) |
| Web hosts | WebFetch page requests | Only after approval (C001-INV-14, C001-NFR-006) |
| Shells | Bash tool commands, key helper; on Windows the session query that prints the Git Bash `HOME` and mount table (C001-IF-011 §8) | Process trees terminated on stop (C001-REQ-0518; C001-REQ-0243 for key-helper runs); on Windows, no process of a tree attached to the console of the runtime process (C001-REQ-0532, C001-REQ-0242, C001-REQ-0775; C001-IF-012 §9 "Console on Windows") |
| OS-version programs | The OS-version lookup of the environment block: `sw_vers -productVersion` on macOS, `cmd /D /C ver` on Windows, `/D` so that no AutoRun command of the registry runs (C001-REQ-1106; on Linux the file `/proc/sys/kernel/osrelease`, no process) | Started only through the process runner of C001-COMP-016, never as a shell; on Windows, no process of its tree attached to the console of the runtime process (C001-REQ-1113; C001-IF-012 §9 "Console on Windows", item 7) |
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
- **Realizes:** C001-REQ-0101, C001-REQ-0102, C001-REQ-0103, C001-REQ-0104, C001-REQ-0105, C001-REQ-0106, C001-REQ-0107, C001-REQ-0108, C001-REQ-0109, C001-REQ-0110, C001-REQ-0111, C001-REQ-0112, C001-REQ-0113, C001-REQ-0114, C001-REQ-0115, C001-REQ-0119, C001-REQ-0120, C001-REQ-0121, C001-REQ-0124, C001-REQ-0125, C001-REQ-0126, C001-REQ-0127, C001-REQ-0128, C001-REQ-0131, C001-REQ-0132, C001-REQ-0133, C001-REQ-0134, C001-REQ-0137, C001-REQ-0138, C001-REQ-0139, C001-REQ-0140, C001-REQ-0141, C001-REQ-0142, C001-REQ-0145, C001-REQ-0146, C001-REQ-0151, C001-REQ-0152, C001-REQ-0214, C001-REQ-0220, C001-REQ-0225, C001-REQ-0243, C001-REQ-0524, C001-REQ-0627, C001-REQ-0712, C001-REQ-0716, C001-REQ-0753, C001-REQ-0765, C001-REQ-0766, C001-REQ-0902, C001-NFR-001, C001-NFR-002, C001-NFR-003, C001-NFR-009
- **Interfaces:** C001-IF-003 (produces); C001-IF-001 through C001-COMP-014
- **Depends on:** C001-COMP-001, C001-COMP-002, C001-COMP-004, C001-COMP-005, C001-COMP-006, C001-COMP-007, C001-COMP-008, C001-COMP-009, C001-COMP-010
- **Owned data:** Session runtime state, Turn, pending inputs, conversation, session totals, secondary-request ledger

### C001-COMP-004 — Tool framework
- **Name:** Tool framework (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** registers built-in and custom tools, validates names and schemas, builds tool definitions, validates call input, asks the permission engine, passing with each Bash call the directory that the Bash tool gives for its next command (C001-IF-011 §5 "Directory changes"), schedules read-only groups concurrently and mutating calls alone, contains handler errors and panics, signals cancellation, spills oversized results.
- **Realizes:** C001-REQ-0301, C001-REQ-0302, C001-REQ-0303, C001-REQ-0304, C001-REQ-0305, C001-REQ-0306, C001-REQ-0307, C001-REQ-0308, C001-REQ-0309, C001-REQ-0310, C001-REQ-0311, C001-REQ-0312, C001-REQ-0313, C001-REQ-0314, C001-REQ-0315, C001-REQ-0316, C001-REQ-0317, C001-REQ-0318, C001-REQ-0319, C001-REQ-0320, C001-REQ-0321, C001-REQ-0324, C001-REQ-0325, C001-REQ-0326, C001-REQ-0717, C001-REQ-0718, C001-REQ-0750, C001-REQ-0751
- **Interfaces:** C001-IF-001 (§7 `Tool` trait), C001-IF-012
- **Depends on:** C001-COMP-001, C001-COMP-005, C001-COMP-007
- **Owned data:** tool registry, tool definitions, tool-call states, schedule

### C001-COMP-005 — Permission engine
- **Name:** Permission engine (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** decides every tool call in the order of C001-REQ-0715: rules, modes, protected paths, working directories, Bash command analysis, built-in approvals, the permission callback and permission updates; keeps rules and directories per layer, suggests only the narrowest rule naming the call's target, and applies each permission update to the target layer of its destination only, keeping the session layer and failed saves in effect across reloads (C001-IF-011 §9, §10); evaluates paths in lexical and resolved form under the file system's case rule; re-checks a callback-changed input against deny rules; enforces the bypass conditions. Bash commands are analysed through an adapter module that turns the syntax tree of the third-party parser (`brush-parser` in bash mode, `ParserOptions { posix_mode: false, sh_mode: false }`, adopted by the C001-T-004 spike) into the engine's own command model of C001-IF-011 §4; third-party parser types stay inside that adapter, and the engine, the Bash tool and every signature outside the adapter work on the command model only (C001-ADR-002, recorded under Q-specrev-01; C001-CON-12). Checks the file that a Bash path operand, redirection target or `tee` operand names as the shell opens it: a leading `~` under the shell session's `HOME`, taken from the session environment on Linux and macOS and from the session query of C001-COMP-016 on Windows, and on Windows a Git Bash path without a drive through the mount table of that same query; a word whose file cannot be determined asks (C001-IF-011 §8; Q-gitbashmap-01, Q-tildehome-01; defects D-021, D-022). Each Bash permission check carries the Bash tool's current directory, which C001-COMP-012's shell state (`ShellState`) gives for the next command, as the start-directory check would decide it, and which the tool framework (C001-COMP-004) passes with the request; the engine resolves relative Bash paths against that directory and every directory the command's own `cd`, `pushd`, `popd` and `chdir` can lead to (C001-IF-011 §5 "Directory changes", §8; defect D-026). The directory arrives as data, so the engine takes no dependency on C001-COMP-012. For a `git` subcommand that its words leave read-only, the engine reads the file system at check time to find the repository git would use, and keeps the subcommand read-only only in a repository found through a protected `.git` entry, no partial clone, with no `GIT_DIR` in the session environment (C001-IF-011 §5 "Repository check"; Q-gitconfig-01; defect D-035). Deny and ask rules match each subcommand as written and with its quotes removed and `exec` and `env` stripped (C001-IF-011 §4.4; Q-denyrewrite-01; defect D-036); evaluating constructs and evaluating subcommands match an allow rule only by equality (C001-IF-011 §4.2; Q-evalallow-01, Q-evalwords-01; defect D-027).
- **Realizes:** C001-REQ-0324, C001-REQ-0603, C001-REQ-0604, C001-REQ-0605, C001-REQ-0701, C001-REQ-0702, C001-REQ-0703, C001-REQ-0704, C001-REQ-0705, C001-REQ-0706, C001-REQ-0707, C001-REQ-0708, C001-REQ-0709, C001-REQ-0710, C001-REQ-0711, C001-REQ-0713, C001-REQ-0714, C001-REQ-0715, C001-REQ-0719, C001-REQ-0720, C001-REQ-0721, C001-REQ-0722, C001-REQ-0723, C001-REQ-0724, C001-REQ-0725, C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0731, C001-REQ-0732, C001-REQ-0733, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736, C001-REQ-0737, C001-REQ-0738, C001-REQ-0739, C001-REQ-0740, C001-REQ-0741, C001-REQ-0742, C001-REQ-0744, C001-REQ-0745, C001-REQ-0746, C001-REQ-0747, C001-REQ-0748, C001-REQ-0749, C001-REQ-0752, C001-REQ-0754, C001-REQ-0755, C001-REQ-0756, C001-REQ-0757, C001-REQ-0758, C001-REQ-0762, C001-REQ-0767, C001-REQ-0768, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771, C001-REQ-0772, C001-REQ-0773, C001-REQ-0774, C001-REQ-0914
- **Interfaces:** C001-IF-011, C001-IF-001 (§8)
- **Depends on:** C001-COMP-001, C001-COMP-006, C001-COMP-016 (session query on Windows, C001-IF-011 §8)
- **Owned data:** PermissionContext (mode, rules, working directories, bypass opt-in), session permission updates, denial list of the turn, Bash command model, the session's shell `HOME` and, on Windows, its Git Bash mount table (C001-IF-011 §8)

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
- **Responsibility:** creates, appends to, finds, locks, restores and forks transcripts in session storage, including the recorded working directory that a resumed session runs in (C001-IF-001 §10, C001-IF-010 §4); creates a new session's project directory, `sessions/`, session lock and transcript at the first turn's setup, not at start, and at each later turn's setup while the transcript does not exist, keeping a session lock already taken (C001-IF-010 §1, §5; Q-transcriptcreate-01; §6.2); provides spill directories, persistent or temporary; lists the transcripts of a working directory with their turn count and first prompt, and reads the exchanges of a transcript, both read-only and without taking or testing a session lock (C001-IF-010 §4 "Listing" and "Exchanges", §5; Q-clilist-01, Q-clireplay-01).
- **Realizes:** C001-REQ-0309, C001-REQ-0321, C001-REQ-0322, C001-REQ-0323, C001-REQ-0901, C001-REQ-0903, C001-REQ-0904, C001-REQ-0905, C001-REQ-0906, C001-REQ-0907, C001-REQ-0908, C001-REQ-0909, C001-REQ-0911, C001-REQ-0912, C001-REQ-0913, C001-REQ-0914, C001-REQ-0915, C001-REQ-0916, C001-REQ-0917, C001-REQ-0918, C001-REQ-0919, C001-REQ-0920, C001-REQ-0921, C001-REQ-0922, C001-REQ-0924, C001-REQ-0925, C001-REQ-0926, C001-REQ-0927, C001-REQ-0928, C001-REQ-0929, C001-REQ-0930, C001-REQ-0931, C001-REQ-0932, C001-REQ-0933, C001-REQ-0934, C001-REQ-0935, C001-REQ-0936, C001-REQ-0937, C001-REQ-0938, C001-REQ-0939, C001-REQ-0940, C001-REQ-0941, C001-REQ-0943, C001-REQ-0944, C001-REQ-1010, C001-REQ-1254, C001-REQ-1258, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-NFR-007, C001-NFR-008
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
- **Responsibility:** builds and records the system prompt (custom, preset with append and environment block, or base prompt), loads and orders CLAUDE.md files into the project context, loads subdirectory context on demand, rebuilds both after compaction; holds the versioned prompt texts written from scratch. For the environment block it runs the OS-version lookup on macOS and Windows through the process runner of C001-COMP-016 and starts no process itself (`crates/oxigent-core/src/prompt/environment.rs` › `os_version`; C001-REQ-1113, C001-IF-012 §9 "Console on Windows", item 7; defect D-066, Q-d066-01).
- **Realizes:** C001-REQ-0227, C001-REQ-0743, C001-REQ-1006, C001-REQ-1007, C001-REQ-1009, C001-REQ-1101, C001-REQ-1102, C001-REQ-1103, C001-REQ-1104, C001-REQ-1105, C001-REQ-1106, C001-REQ-1107, C001-REQ-1108, C001-REQ-1109, C001-REQ-1110, C001-REQ-1111, C001-REQ-1112, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115, C001-NFR-016
- **Interfaces:** C001-IF-014 (§3), C001-IF-010 (§8), C001-IF-012 (§9 "Console on Windows", item 7, OS-version lookup through C001-COMP-016)
- **Depends on:** C001-COMP-001, C001-COMP-006, C001-COMP-016
- **Owned data:** SystemPromptSnapshot, ProjectContext, loaded context directories, prompt texts

### C001-COMP-010 — Credential resolver
- **Name:** Credential resolver (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** selects the credential by the fixed precedence, runs and refreshes the key helper, reports the credential source, redacts secrets, and puts each key that the key helper returns on the secret list of the session's diagnostics, as the API key or bearer token already is (§6 "Security: secrets"; Q-dod017obs-01, observation O2); stops a key-helper run in progress when the turn is interrupted or cancelled, through the tree stop of C001-COMP-016, and makes no further attempt (C001-REQ-0243; §6.2).
- **Realizes:** C001-REQ-0203, C001-REQ-0205, C001-REQ-0206, C001-REQ-0207, C001-REQ-0208, C001-REQ-0209, C001-REQ-0210, C001-REQ-0242, C001-REQ-0243, C001-NFR-003
- **Interfaces:** C001-IF-001 (§5), C001-IF-014 (§2), C001-IF-012 (§9 "Console on Windows", key-helper runs through C001-COMP-016)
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
- **Responsibility:** runs shell commands with timeouts, directory carry-over through a per-command directory report file named in `OXIGENT_CWD_FILE` and written by a fixed epilogue (the Windows path form under Git Bash), a start-directory check that resets a deleted directory with a notice and refuses the command with a `not_found` error result when the query's working directory is gone too (C001-IF-012 §9, C001-REQ-0531), environment overlay, exit-code classification and bounded output; reports single-file shell reads to the Edit tool; gives the tool framework, for each Bash permission check, the directory its next command starts in, from its shell state as the start-directory check would decide it at that time, so that the permission engine checks relative paths against the directory the shell runs in (C001-IF-011 §5 "Directory changes", item 1; defect D-026).
- **Realizes:** C001-REQ-0322, C001-REQ-0323, C001-REQ-0431, C001-REQ-0501, C001-REQ-0502, C001-REQ-0503, C001-REQ-0504, C001-REQ-0505, C001-REQ-0506, C001-REQ-0507, C001-REQ-0508, C001-REQ-0509, C001-REQ-0510, C001-REQ-0511, C001-REQ-0512, C001-REQ-0513, C001-REQ-0514, C001-REQ-0515, C001-REQ-0516, C001-REQ-0517, C001-REQ-0518, C001-REQ-0519, C001-REQ-0520, C001-REQ-0521, C001-REQ-0522, C001-REQ-0523, C001-REQ-0525, C001-REQ-0527, C001-REQ-0528, C001-REQ-0529, C001-REQ-0530, C001-REQ-0531, C001-REQ-0532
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
- **Responsibility:** the public API: `query()`, `Client`, `MessageStream`, options builder and its validation, validation of user input before it reaches the session, tool, permission, trust and diagnostics traits, the error enum, and the session reading functions `list_sessions` and `recent_exchanges`, which call the session store without opening a session (C001-IF-001 §10 "Reading sessions without opening them"); re-exports the protocol types; wires the core and tools crates.
- **Realizes:** C001-REQ-0101, C001-REQ-0111, C001-REQ-0122, C001-REQ-0135, C001-REQ-0136, C001-REQ-0140, C001-REQ-0141, C001-REQ-0142, C001-REQ-0143, C001-REQ-0144, C001-REQ-0147, C001-REQ-0148, C001-REQ-0149, C001-REQ-0150, C001-REQ-0151, C001-REQ-0153, C001-REQ-0154, C001-REQ-0213, C001-REQ-0235, C001-REQ-0236, C001-REQ-0238, C001-REQ-0526, C001-REQ-0302, C001-REQ-0303, C001-REQ-0325, C001-REQ-0326, C001-REQ-0314, C001-REQ-0710, C001-REQ-0711, C001-REQ-0725, C001-REQ-0801, C001-REQ-0820, C001-REQ-0821, C001-REQ-0829, C001-REQ-0910, C001-REQ-0923, C001-REQ-0931, C001-REQ-0935, C001-REQ-0942, C001-REQ-0944, C001-REQ-1017, C001-REQ-1258, C001-REQ-1263, C001-NFR-005, C001-NFR-010, C001-NFR-012, C001-NFR-014, C001-NFR-015
- **Interfaces:** C001-IF-001
- **Depends on:** C001-COMP-001, C001-COMP-002, C001-COMP-003, C001-COMP-004, C001-COMP-007 (session reading functions only), C001-COMP-011, C001-COMP-012, C001-COMP-013
- **Owned data:** Options, OptionsBuilder, Query, Client and MessageStream handles

### C001-COMP-015 — CLI app
- **Name:** CLI app (cli crate, binary `oxigent`)
- **Status:** new
- **Responsibility:** parses flags and rejects usage errors, runs single-turn runs and line-based conversations on `Client` with a type-ahead queue that every prompt discards, renders text, json and JSON-lines output and reports error results on standard error, answers permission and trust requests at the terminal and shows every update that allow always saves, escapes control and bidirectional characters in every value written to standard error, resets terminal state before prompts and at exit once standard output has received a control character, maps outcomes to exit codes, handles Ctrl+C and termination signals, takes the Git Bash path and the WebFetch proxy opt-in from its environment variables; lists the sessions of a working directory without opening a session, shows the last three exchanges of a resumed or continued session when a terminal is attached, and writes the session line `session <id>` when a line-based conversation ends (C001-IF-004 "Session list", "Resume display", "Session line"; Q-clilist-01, Q-clireplay-01, Q-cliexitid-01); uses only the public crates (C001-IF-004).
- **Realizes:** C001-REQ-1254, C001-REQ-1255, C001-REQ-1256, C001-REQ-1257, C001-REQ-1258, C001-REQ-1259, C001-REQ-1260, C001-REQ-1261, C001-REQ-1262, C001-REQ-1263, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-REQ-1267, C001-REQ-1268, C001-REQ-1269, C001-REQ-1270, C001-REQ-0810, C001-REQ-1201, C001-REQ-1202, C001-REQ-1203, C001-REQ-1204, C001-REQ-1205, C001-REQ-1206, C001-REQ-1207, C001-REQ-1208, C001-REQ-1209, C001-REQ-1210, C001-REQ-1211, C001-REQ-1212, C001-REQ-1213, C001-REQ-1214, C001-REQ-1215, C001-REQ-1216, C001-REQ-1217, C001-REQ-1218, C001-REQ-1219, C001-REQ-1220, C001-REQ-1221, C001-REQ-1222, C001-REQ-1223, C001-REQ-1224, C001-REQ-1225, C001-REQ-1226, C001-REQ-1227, C001-REQ-1228, C001-REQ-1229, C001-REQ-1230, C001-REQ-1231, C001-REQ-1232, C001-REQ-1233, C001-REQ-1234, C001-REQ-1235, C001-REQ-1236, C001-REQ-1237, C001-REQ-1238, C001-REQ-1239, C001-REQ-1240, C001-REQ-1241, C001-REQ-1242, C001-REQ-1243, C001-REQ-1244, C001-REQ-1245, C001-REQ-1246, C001-REQ-1247, C001-REQ-1248, C001-NFR-005, C001-NFR-010, C001-NFR-011, C001-NFR-013, C001-NFR-016
- **Interfaces:** C001-IF-004, C001-IF-005, C001-IF-006, C001-IF-016
- **Depends on:** C001-COMP-001, C001-COMP-014
- **Owned data:** parsed command line, terminal prompt state

### C001-COMP-016 — Process runner
- **Name:** Process runner (crate `oxigent-core`)
- **Status:** new
- **Responsibility:** locates the shell (bash or zsh; Git Bash on Windows, never the WSL launcher), spawns commands in a process group or Job Object with empty standard input and the session environment overlay, and terminates whole process trees; used by the Bash tool and the key helper, and, with the host environment and no overlay, by the prompt assembler's OS-version lookup (`sw_vers -productVersion` on macOS, `cmd /D /C ver` on Windows; C001-IF-012 §9 "Console on Windows", item 7). On Windows it also runs the session query of C001-IF-011 §8 for the permission engine: once per session, at the first check that needs it, the located Git Bash, started with the session environment, without start-up files and with a fixed script of builtins that takes no model input, prints its `HOME` and its mount table, under a 10 000 ms limit in its own Job Object; an interrupted run is not kept (Q-gitbashmap-01, Q-tildehome-01). On Windows, every process it starts, the shell of a Bash command, of a key-helper run or of the session query, and the OS-version lookup's `cmd /D /C ver`, which is no shell, starts so that no process of its tree is attached to the console of the runtime process; the pipes, the Job Object and its assignment order stay as they are (C001-IF-012 §9 "Console on Windows"; defect D-057, Q-winconsole-01; for the lookup defect D-066, Q-d066-01).
- **Realizes:** C001-REQ-0102, C001-REQ-0207, C001-REQ-0242, C001-REQ-0243, C001-REQ-0502, C001-REQ-0507, C001-REQ-0518, C001-REQ-0519, C001-REQ-0520, C001-REQ-0521, C001-REQ-0522, C001-REQ-0523, C001-REQ-0524, C001-REQ-0532, C001-REQ-0773, C001-REQ-0774, C001-REQ-0775, C001-REQ-1113, C001-NFR-002, C001-NFR-015
- **Interfaces:** C001-IF-012 (§9), C001-IF-011 (§8, session query)
- **Depends on:** none
- **Owned data:** shell location, process-group and Job Object handles, the session query run and its output until the permission engine takes it

## 3. Runtime flows
| Flow | Steps | Realizes |
|---|---|---|
| Query with tool use and permission prompt | 1 application or CLI sends a prompt (image data checked first); 2 turn setup: permission rules reloaded; then, at the first turn of a new persisted session and at each later turn while its transcript does not exist, project directory with `project.json`, `sessions/`, session lock (kept once taken) and transcript created; then the prompt's record appended and the prompt added to the history; a failure in this step ending the turn with `turn_setup_failed`, no request and the prompt kept neither in the history nor in the transcript (C001-IF-010 §1, §5; §6.2); 3 agent-loop request streams assistant messages; 4 stop `tool_use`; 5 input validated; 6 permission engine reaches the ask outcome with the narrowest suggested rule; 7 permission callback answers (CLI terminal prompt: typed-ahead input discarded, terminal state restored when earlier standard output held a control character, tool, input and the updates allow always saves shown, escaped); 8 updates applied to the target layer of their destination and saved; a changed input is validated and re-checked against deny rules; 9 tool runs; 10 results in one user message, transcript appended; 11 next request ends with `end_turn`; 12 result message | C001-REQ-0104, C001-REQ-0105, C001-REQ-0106, C001-REQ-0145, C001-REQ-0153, C001-REQ-0305, C001-REQ-0715, C001-REQ-0748, C001-REQ-0749, C001-REQ-0750, C001-REQ-0751, C001-REQ-0757, C001-REQ-0758, C001-REQ-0759, C001-REQ-0767, C001-REQ-0768, C001-REQ-0769, C001-REQ-0901, C001-REQ-0903, C001-REQ-1214, C001-REQ-1216, C001-REQ-1242, C001-REQ-1244, C001-REQ-1246, C001-REQ-1248; C001-TS-01006, C001-TS-01009, C001-TS-01088, C001-TS-0763, C001-TS-0764, C001-TS-0765, C001-TS-1234, C001-TS-1237, C001-TS-1238, C001-TS-1240 |
| Session start: settings, trust, credential, init | 1 options validated; 2 storage directory resolved (persisted session: `Error::Storage` when it cannot be, C001-IF-010 §1); 3 settings layers loaded; 4 trust decided (option, record, handler) for both project files, the handler asked only for sensitive keys in a loaded project file (CLI: typed-ahead input discarded, path and key names escaped), only a "trust and remember" answer recorded; 5 sensitive keys applied or withheld and reported; 6 credential and base URL selected; 7 new session ID, nothing created before the first turn's setup (C001-IF-010 §1); 8 system prompt and project context built; for the first environment block of the process (preset selected), the OS-version lookup run through the process runner on macOS and Windows, `unknown` when it gives no version (C001-IF-012 §9 "Console on Windows", item 7); 9 init message | C001-REQ-0119, C001-REQ-0203, C001-REQ-0205, C001-REQ-0206, C001-REQ-0237, C001-REQ-0801, C001-REQ-0811, C001-REQ-0822, C001-REQ-0823, C001-REQ-0825, C001-REQ-0826, C001-REQ-0830, C001-REQ-0833, C001-REQ-0901, C001-REQ-1106, C001-REQ-1107, C001-REQ-1113, C001-REQ-1114, C001-REQ-1115, C001-REQ-1218, C001-REQ-1219, C001-REQ-1242; C001-TS-0801, C001-TS-0829, C001-TS-0833, C001-TS-0834, C001-TS-0843, C001-TS-02004, C001-TS-02012, C001-TS-01036, C001-TS-1138, C001-TS-1241, C001-TS-1244, C001-TS-1248 |
| Compaction | 1 response context size reaches the threshold; 2 status `compacting`; 3 summary request; 4 history replaced; 5 system prompt rebuilt, project context and recent files re-injected; 6 status cleared (Q-compactorder-01); 7 compact boundary emitted and recorded; 8 next request | C001-REQ-1001, C001-REQ-1003, C001-REQ-1004, C001-REQ-1005, C001-REQ-1006, C001-REQ-1007, C001-REQ-1008, C001-REQ-1010; C001-TS-1001, C001-TS-1009, C001-TS-1012, C001-TS-1015, C001-TS-1017, C001-TS-1019, C001-TS-1023, C001-TS-1033 |
| Resume | 1 storage directory resolved (persisted session: `Error::Storage` when it cannot be), then ID checked and transcript found in any project; 2 session lock taken, persistence on or off, session-in-use error, or `Error::Storage` for another failure on the lock file; 3 records read (`Error::TranscriptUnreadable` when they cannot be); 4 recorded working directory becomes the primary working directory (warning when the `cwd` option differs, error when it no longer exists); 5 settings and trust of that directory; 6 dangling tool call closed, `Error::Storage` when its interrupted result cannot be appended (C001-IF-010 §1); 7 history from the last compaction, system prompt, model, mode and totals restored; 8 tools, directories and rules from the new options; 9 init and turns appended to the found transcript | C001-REQ-0904, C001-REQ-0911, C001-REQ-0912, C001-REQ-0913, C001-REQ-0914, C001-REQ-0915, C001-REQ-0916, C001-REQ-0917, C001-REQ-0918, C001-REQ-0919, C001-REQ-0920, C001-REQ-0929, C001-REQ-0930, C001-REQ-1105; C001-TS-0916, C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0922, C001-TS-0923, C001-TS-0924 |
| Interrupt during a Bash command | 1 interrupt (SDK call or Ctrl+C); 2 process tree terminated; 3 call closed with an interrupted result; 4 result `aborted_tools`; 5 queued messages start the next turn or the CLI waits for input | C001-REQ-0137, C001-REQ-0138, C001-REQ-0311, C001-REQ-0518, C001-REQ-1239, C001-REQ-1240, C001-NFR-002; C001-TS-01071, C001-TS-01073, C001-TS-0534, C001-TS-1289, C001-TS-1291 |
| List sessions (CLI) | 1 usage checks, the conflicts of `--list-sessions` first, then the flag values, a `-C` path that does not exist or is not a directory included (ERR-CLI-001, exit 2, as for a run); 2 `Options` with the `cwd` option and the diagnostic sink; without `-C`, `build()` captures the current directory (ERR-CFG-004 when it no longer exists, with option `cwd` and the path `.` when it cannot be read, C001-IF-001 §3; exit 3); 3 `list_sessions`: storage directory resolved, nothing created (ERR-STO-001, exit 3); 4 project key of the canonical working directory (ERR-CFG-004 when it is gone), its transcripts found by the first-line rule, no lock file opened, so no lock taken or tested (C001-IF-010 §5); 5 each transcript read: exchanges counted, first prompt taken; an unreadable one left out with the warning ERR-DIAG-016; 6 newest first, the continue order; 7 one line per session on standard output, text escaped or C001-IF-016 records; exit 0. No credential, settings, trust or model request (C001-IF-004 "Session list"; C001-IF-010 §4). Steps 3 to 6 are the SDK's `list_sessions`, the same for any application (C001-IF-001 §10) | C001-REQ-1258, C001-REQ-1259, C001-REQ-1260, C001-REQ-1261, C001-REQ-1262, C001-REQ-1263, C001-REQ-1264, C001-REQ-1265, C001-REQ-1266, C001-REQ-1267, C001-REQ-1208, C001-REQ-1209, C001-REQ-1226, C001-REQ-1235, C001-REQ-1236, C001-REQ-1242, C001-REQ-0931, C001-REQ-0932, C001-REQ-0933, C001-REQ-0934, C001-REQ-0936, C001-REQ-0940, C001-REQ-0941, C001-REQ-0942, C001-REQ-0943, C001-REQ-0944, C001-NFR-011, C001-NFR-013; C001-TS-1336, C001-TS-1337, C001-TS-1340, C001-TS-1341, C001-TS-1342, C001-TS-1356, C001-TS-1357, C001-TS-1358, C001-TS-1359, C001-TS-1360, C001-TS-1361, C001-TS-1362, C001-TS-1363, C001-TS-1364, C001-TS-1365, C001-TS-1366, C001-TS-1367, C001-TS-1368, C001-TS-1369, C001-TS-1370, C001-TS-1371, C001-TS-1378, C001-TS-1380, C001-TS-1382, C001-TS-0949, C001-TS-0950, C001-TS-0951, C001-TS-0952, C001-TS-0953, C001-TS-0954, C001-TS-0955, C001-TS-0956, C001-TS-0957, C001-TS-0961, C001-TS-0962, C001-TS-0963, C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973, C001-TS-0974, C001-TS-0975, C001-TS-0977 |
| CLI line-based conversation: resume display and session line | 1 `Client::connect` with resume or continue (Resume flow); 2 with a terminal attached (standard input and standard error) in the `text` format, `recent_exchanges(…, 3)` from the session store, no lock file opened (C001-IF-010 §5); 3 `resumed session <id>` and the last 3 exchanges on standard error, `  user: `, `  tool: ` and `  model: ` lines, escaped, or the ERR-CLI-010 warning; 4 turns of the conversation; 5 end by `exit`, end of input or Ctrl+C at the input prompt (close), by a termination signal (cancel), or by an SDK error after `Client::connect` has succeeded; 6 for a new session, the check `recent_exchanges(&options, &id, 0)`, read only, no lock file opened; 7 restore sequence when due; 8 `session <id>` as the last line, when the session was continued or resumed, or is a new session for which `recent_exchanges(&options, &id, 0)` succeeds; 9 exit 0, 143 or 3. Steps 5 to 9 apply to every line-based conversation; a new session whose check fails, for example one that ends before a user message was sent or whose turns all failed their setup, writes no session line (C001-IF-004 "Resume display", "Session line"; Q-cliexitid-02, Round 51; Q-cliexitid-03, Round 52). Step 2 is the SDK's `recent_exchanges`, the same for any application (C001-IF-001 §10) | C001-REQ-1254, C001-REQ-1255, C001-REQ-1256, C001-REQ-1257, C001-REQ-1270, C001-REQ-1268, C001-REQ-1269, C001-REQ-1209, C001-REQ-1211, C001-REQ-1212, C001-REQ-1227, C001-REQ-1228, C001-REQ-1234, C001-REQ-1242, C001-REQ-1248, C001-REQ-0935, C001-REQ-0936, C001-REQ-0937, C001-REQ-0938, C001-REQ-0939, C001-REQ-0940, C001-REQ-0941, C001-REQ-0942, C001-REQ-0943, C001-REQ-0944; C001-TS-1229, C001-TS-1265, C001-TS-1267, C001-TS-1281, C001-TS-1330, C001-TS-1338, C001-TS-1339, C001-TS-1343, C001-TS-1344, C001-TS-1345, C001-TS-1346, C001-TS-1347, C001-TS-1348, C001-TS-1349, C001-TS-1350, C001-TS-1351, C001-TS-1352, C001-TS-1353, C001-TS-1354, C001-TS-1355, C001-TS-1372, C001-TS-1373, C001-TS-1374, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1379, C001-TS-1381, C001-TS-1383, C001-TS-0958, C001-TS-0959, C001-TS-0960, C001-TS-0961, C001-TS-0962, C001-TS-0963, C001-TS-0964, C001-TS-0965, C001-TS-0966, C001-TS-0967, C001-TS-0968, C001-TS-0969, C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973, C001-TS-0974, C001-TS-0975, C001-TS-0976, C001-TS-0977 |

## 4. Data view
| Entity | Owner | Store | Retention |
|---|---|---|---|
| Messages, turns, pending inputs | C001-COMP-003 | Memory; persisted as transcript records | Session lifetime; transcript until the user deletes it |
| Transcript records | C001-COMP-007 | `projects/<key>/sessions/<id>.jsonl` (C001-IF-009, C001-IF-010); also read, without a lock, by the session listing and exchange reading (C001-IF-010 §4) | Until the user deletes them (no automatic clean-up) |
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
| Shell facts of the session: the Bash tool shell's `HOME` and, on Windows, the Git Bash mount table (C001-IF-011 §8) | C001-COMP-005; on Windows produced by the session query of C001-COMP-016 | Process memory | Session lifetime; on Linux and macOS from the session start, on Windows from the first check that needs them; output of a run that an interrupt or cancel stopped is not kept |

## 5. Deployment view
| Unit | Runs where | Contains |
|---|---|---|
| P-02 application process | Developer's or server host, Linux, macOS or Windows (C001-NFR-015); the application's tokio runtime | Library crates C001-COMP-001 to C001-COMP-014 and C001-COMP-016, linked statically |
| `oxigent` binary | User's terminal or CI job; its own multi-thread tokio runtime | C001-COMP-015 plus the library crates |
| Shell processes | Child processes of the runtime, one per Bash command or key-helper run, and on Windows the session query of C001-IF-011 §8, in their own process group or Job Object | bash, zsh, or Git Bash on Windows |
| OS-version lookup process | Child process of the runtime on macOS and Windows, started by C001-COMP-016 in its own process group or Job Object (C001-IF-012 §9 "Console on Windows", item 7) | `sw_vers -productVersion` on macOS, `cmd /D /C ver` on Windows |
| Storage directory | Local file system of the user running the process | C001-IF-010 files |
| Anthropic Messages API, web hosts | Remote, over HTTPS (rustls) | External |

No server component, no daemon, no telemetry endpoint (C001-CON-05). Publishing to crates.io waits
for the RK-1 review (C001-CON-11).

## 6. Cross-cutting concerns
| Concern | Approach |
|---|---|
| Security: secrets | `Secret` type with redacted `Debug` and `Display`; `env` values and key-helper output treated as secrets; error and diagnostic texts name sources, never values (C001-INV-13, C001-NFR-003); a URL in a text the runtime composes (error and diagnostic messages, `Debug` of the options) or in a library error text it inserts shows its user info as `***@`: the rejected base URL of ERR-CFG-016 masked value-wide, so a malformed value is covered, every other URL by the `://` rule, and output of a command or tool carried in a result passes through unchanged ([errors.md](../50-interfaces/errors.md), "URLs in texts"); as a last guard, the session's diagnostics replace each value of their secret list by `[redacted]` in a record's message before the sink, the list holding the session's API key or bearer token and each key that the key helper returns (`crates/oxigent-core/src/diagnostics.rs` › `Diagnostics::record`; Q-dod017obs-01, observations O1 and O2, §6.2) |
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
| User files outside the project | Model-requested tool calls read or write them, also through a linked directory or a case variant of a denied path, or through an "allow always" answer that widens access beyond the call on screen | Working directories, Read and Edit rules, `blockReadsOutside` / `blockWritesOutside`; paths checked in lexical and resolved form, the deepest existing ancestor resolved for new files, compared under the file system's case rule (C001-REQ-0737, C001-REQ-0738; C001-IF-011 §6, §8); a Bash word starting with `~`, and on Windows a Git Bash path without a drive, checked as the file the shell opens, through the shell's own `HOME` and mount table, and asking when that file cannot be determined (C001-IF-011 §8); relative Bash paths checked against every directory the shell can be in, from the Bash tool's current directory (C001-IF-011 §5 "Directory changes"); deny and ask rules also matched against a command's text with its quotes removed and `exec` and `env` stripped (C001-IF-011 §4.4); a callback-changed input re-checked against deny rules (C001-REQ-0767); suggestions name only the call's own target (for Glob and Grep the search directory, whose Read rule covers the paths below it), never a working directory, and the CLI prompt shows every update allow always saves, marking a rule that covers a whole directory (C001-IF-011 §3, §9; C001-IF-004) | Bash commands run with the user's rights; Bash rules are not a security boundary (RK-6): `sh -c`, `eval`, `env -S`, `sudo`, absolute command paths, variables, aliases and interpreters bypass command-text rules (C001-IF-011 §4.4 "Commands written another way"), and a `HOME` or mount table that a start-up file or the command itself changes is not seen (C001-IF-011 §8). Hard links: a hard link inside the working directories to a file outside them is checked as the link's own path, because neither form of C001-IF-011 §8 resolves hard links, so a Read, an `acceptEdits` write or a read-only command through such a link reaches the outside file with no prompt; making the link needs a command that an allow rule, the mode or the user approved, unless the link was there before. Changes between check and run: the check reads the file system once, before the call runs, so a file, link or repository folder that another process changes in between (a background process of an earlier approved command, another program of the user) is not seen (C001-IF-011 §5 "Repository check", item 7). The OS sandbox (RC-28) is later. On macOS the case rule is unknown for every path, because the pinned `nix` offers no safe `_PC_CASE_SENSITIVE` query (C001-IF-011 §6; C001-ADR-008, C001-T-003 outcome): both comparisons run and the stricter outcome applies, so a case variant of an allowed path or of a working directory gets a prompt where it would have matched. This costs prompts, not protection; accepted until the dependency offers the query (Q-macoscase-01, answered by P-01 in Round 12). |
| Agent configuration (trust, approvals, shell start-up files, git configuration) | Model writes `.oxigent`, `.claude`, `.bashrc` or `.git` (or `.GIT` on a case-insensitive file system, `.claude.` on Windows) to widen its own rights, or writes a folder that git takes as a repository, whose `config` names a program that a read-only `git` subcommand runs | Protected paths need the user or `bypassPermissions` (C001-INV-07), names compared under the case rule (C001-REQ-0742) and, on Windows, as Windows opens them (C001-IF-011 §8 "Text of the forms"); the start-up files that the default `.bashrc` sources (`.bash_aliases`, `.bashrc.d/`) protected (C001-IF-011 §6); read-only `git` only in a repository found through a protected `.git` entry, not in a partial clone, not with `GIT_DIR` in the session environment, and not in a command that writes a file named `HEAD` (C001-IF-011 §5 "Repository check"; Q-gitconfig-01) | Bash commands not recognised as writes (for example `python -c`) still need approval only by rule or prompt. Start-up file definitions: the functions, aliases and options that the user's start-up files define, and the configuration of a repository's `.git/` directory and of the user's git files, apply as the user wrote them; a function named `ls` in `.bashrc`, a `cdable_vars` or `CDPATH` set there, a `core.fsmonitor` in `.git/config`, and the drivers of that configuration that a model-written `.gitattributes` selects all run with read-only commands (RK-6; C001-IF-011 §5). Changing those files needs the user, because their names are protected |
| Settings committed to a repository | A collaborator's `.claude/settings.json` or committed `.claude/settings.local.json` allows commands, sets `env` to redirect API traffic, or adds a key helper | Workspace trust withholds the sensitive keys of both files; the handler is asked only for keys in a loaded file; trust only from the storage directory; a refusal is never recorded, so it cannot be turned into a silent default; no permission update can remove a rule of these files (C001-INV-07, C001-INV-08, C001-REQ-0770, Q-trustlocal-01, Q-trustno-01; C001-IF-011 §10) | A user who trusts a folder accepts its settings |
| The user's approval decision | Model-steered tool input, a folder name, or key names and rule texts of an untrusted settings file printed as warnings just before a prompt, carry terminal control or bidirectional characters that disguise or fake the approval or trust prompt; model-steered result text on standard output leaves terminal state (concealed or same-colour text, palette, character set, scroll region, autowrap) that hides a later prompt; a line typed ahead answers a prompt the user has not seen | Visible escapes in every value written to standard error, only the app's fixed texts excepted (C001-REQ-1242; C001-IF-004 "Escaping of untrusted text"); once standard output has received a control character, a fixed restore sequence on standard error before every later prompt, at the input prompt and at exit (C001-IF-004 "Terminal state"); typed-ahead input and unread terminal input, terminal replies included, discarded when a prompt appears, prompt answers never queued (Q-typeahead-02; C001-IF-004 "Terminal input") | The user must still read the prompt. Result text on standard output stays unescaped as data for scripts (C001-REQ-1202); what the restore sequence does not reset remains: a window title, a clipboard write (OSC 52), a cleared screen, terminal-specific sequences outside the list, and terminal replies that join the next line at the input prompt. Text that reaches the terminal through another program (for example `tee`) can arrive after the restore sequence written at exit. Under Git Bash's mintty without a pseudo console the terminal's input flush fails and is best-effort (Q-mintty-01, C001-ADR-010; C001-IF-004 "Terminal input"): a partial line typed before the prompt and held by the MSYS pseudo-terminal layer survives and joins the prompt's answer; queued lines are still discarded and the restore sequence is still written (C001-IF-004 "Terminal state") |
| Credentials | Leak through logs, errors, transcripts, output | C001-INV-13; owner-only file modes | Secrets present in tool output the model reads (for example `cat .env`) land in transcripts, which are owner-only |
| Network | Model exfiltrates data through web calls, or reaches local services or cloud metadata credentials through WebFetch | Every web call approved by the user, a user rule or a user-selected mode; no built-in allow list (C001-INV-14); loopback, unspecified, link-local (169.254.0.0/16, fe80::/10) and dotless hosts and the cloud metadata addresses `100.100.100.200` (Alibaba Cloud) and `fd00:ec2::254` (AWS) refused in every spelling whatever approved the call, resolved addresses checked and pinned on direct connections, redirects re-checked and capped at 10 (C001-REQ-0612, C001-REQ-0614, Q-webfetch-01, Q-webfetch-02; C001-IF-012 §10); page requests connect directly by default, so a proxy cannot resolve a checked name to another address (C001-REQ-0628, Q-proxy-01); no read-only `git` subcommand in a partial clone or in a repository whose configuration includes other files, and a redirection to `/dev/tcp/` or `/dev/udp/` asks (C001-REQ-0735; C001-IF-011 §4.6, §5 "Repository check" item 5, §7) | Approved calls and Bash commands with network access (when allowed by rule) can carry data out. Private-network hosts (RFC 1918), the rest of unique-local fc00::/7 and the rest of the shared address space 100.64.0.0/10 (RFC 6598: VPN and carrier-grade NAT hosts) are reachable after approval by decision (Q-webfetch-01, Q-webfetch-02), and so is a metadata service of another provider at an address outside the refused list. Addresses reached through translation prefixes (for example NAT64 `64:ff9b::/96`) are not refused. With the application's proxy opt-in, only the literal-host checks apply: a name that resolves to a refused address is reachable through the proxy (documented weaker check, C001-IF-001 §7); the CLI app gives the opt-in only when its user sets `OXIGENT_WEBFETCH_PROXY` (C001-REQ-1247; C001-IF-004) |
| Host application | Panics, environment changes, runaway processes | No panic on recoverable conditions; host environment untouched; process trees killed; spawned tasks contained (C001-INV-12, C001-CON-18) | A custom tool handler can block a thread; handlers are trusted code |
| Host machine resources: process trees of Bash commands and the key helper | A command leaves processes running after a stop (interrupt, cancel, timeout, drop) or after the host process ends | Unix: a process group per command, SIGTERM and SIGCONT, 500 ms grace, SIGKILL, the call ended only when the group is empty; Windows: a Job Object with kill-on-close and kill-on-drop, terminated on stop, the call ended only when the job is empty (C001-REQ-0518, C001-NFR-002; C001-IF-012 §9; C001-ADR-003). Job Object assignment: the child starts suspended and is assigned to its job before any of its code runs (C001-T-003 outcome, `docs/dependencies.md`), so no child escapes the job and no residual risk remains on this point | Accepted (C001-ADR-003, recorded under Q-specrev-01): on Unix a command that calls `setsid` or `setpgid` leaves the process group and survives the stop; a process in uninterruptible sleep cannot be killed within the C001-NFR-002 bound; when the host process dies abruptly, Unix process groups are not cleaned up (Windows jobs are, through kill-on-close). A directory report file of a host process that died abruptly stays in the temporary directory, holding at most a directory path (C001-IF-012 §9) |
| `bypassPermissions` | Enabled by a file or as root | C001-INV-09 | A user who opts in accepts unprompted execution. Under RK-6, that mode also approves a Bash command that cannot be parsed or nests past the bound and a redirection or `tee` target whose file cannot be determined, unless a deny or ask rule matches the command or another part of it; no rule is checked against the file such a target names or the parts of such a command, so a deny rule for them does not stop it (`make > $OUT` under `Edit(//etc/**)` with `OUT` holding `/etc/x`), as it does not stop `sh -c` (Q-bypassunresolved-01, accepted by P-01 in Round 38 of the 10-spec questions log; C001-IF-011 §4.6 "In every mode but `bypassPermissions`") |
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
  log). Superseded by the revision for D-012 below.

Settled in the same revision, applying P-01's answer in Round 24 of the 10-spec questions log:

- a Bash call with a subcommand whose leading assignment no allow rule can match carries the
  suggestions as built: an empty list, or rules for its other subcommands, which do not approve
  the call (`FOO=bar make && cargo build` gets `Bash(cargo build)`). The partial list is defect
  D-013, folded into D-012 and fixed with it (Q-bashassignsuggest-01, critic CR-52; C001-IF-011 §9
  "Excluded Bash calls"). Superseded by the revision for D-013 below.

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

Settled in the revision for defects D-012 and D-013 (2026-12-04, Round 29 of the 10-spec
questions log), taken by the architect for D-012:

- **Bash suggestions name their targets.** After a `Bash` rule for each subcommand not yet
  approved, the Bash suggestion holds the Read or Edit rule of each redirection or `tee` target
  whose own check reached the ask outcome, one rule per path form where the forms differ. The
  update is built from the decision of the same call, so suggestion and decision cannot disagree
  (C001-IF-011 §9 "Bash suggestions", C001-IF-001 §8). The rule kind and form follow from earlier
  decisions, not from a new choice: §4.6 checks a target as a Read or Edit call, a `Write(...)`
  rule with a specifier never matches (C001-REQ-0723), and §9 suggests the narrowest rule, the
  file and not its directory (C001-REQ-0768 for reads).
- **Targets no rule approves.** A target that §4.6 cannot resolve, or whose own check an ask rule
  or a protected path sent to the ask outcome, leaves the list empty, also when the request's
  decision reason names another part of the command (C001-IF-011 §9 "Excluded Bash calls").

Settled in the same revision, applying P-01's answers in Round 30 of the 10-spec questions log:

- **D-013: exact rule with the assignment** (Q-bashassignrule-01). A subcommand whose leading
  assignments are not all safe literal ones (C001-REQ-0732) keeps them for allow matching, with
  nothing stripped, and matches only an allow rule whose specifier equals its whole matching text
  exactly; wildcards and a bare `Bash` rule never match it, it is not read-only, and deny and ask
  rules still match it with every assignment removed (C001-REQ-0731). Its suggested rule is that
  exact text: `FOO=bar make && cargo build` gets `[Bash(FOO=bar make), Bash(cargo build)]`
  (C001-IF-011 §4.3, §9 "Bash suggestions").
- **D-019: redirections are not part of the matching text** (Q-redirmatchtext-01). The matching
  text of a subcommand is its words alone, wherever its redirections stand, so a deny rule such
  as `Bash(rm -rf *)` matches `rm -rf build 2>/dev/null` (C001-REQ-0728; C001-IF-011 §4.4).
  Defect D-019 records the suspected as-built gap; C001-T-134, the task split from C001-T-133
  (Q-t133split-01), tests it first and fixes it.
- **Rules that cannot be written** (Q-parenpath-01). A suggestion with a rule whose path or Bash
  matching text holds unbalanced parentheses, which the rule grammar cannot write, is dropped:
  the request carries an empty list (C001-IF-011 §9 "Rules that cannot be written",
  C001-IF-001 §8). As built the rule is carried, not dropped, so the drop is a code change
  (Q-parenpath-02).

Taken by the architect in the same revision:

- **Subcommands of assignments only.** A subcommand made of assignments only (`LANG=C`,
  `FOO=bar`) keeps them for allow matching, as a subcommand with an unsafe assignment does, so it
  also gets an exact rule (`Bash(LANG=C)`). Rejected alternative: leave it without a matching text
  for allow rules, which no allow rule could approve and which would need one more exclusion of
  C001-REQ-0749 for a harmless command.
- **Wrappers stay with kept assignments.** In a subcommand that keeps its assignments, no wrapper
  is stripped either (`FOO=bar timeout 5 make` gets `Bash(FOO=bar timeout 5 make)`), so the rule
  is the subcommand's text as written. Rejected alternative: strip the wrappers that follow the
  assignments, which would make the exact rule differ from the text the user sees.
- **Read-only commands with a redirection.** A redirection does not take a subcommand out of the
  read-only set; §4.6 checks its target (C001-REQ-0734 lists no such exclusion, as built). The
  wording of C001-IF-011 §5 is clarified to say so.
- **Braces in suggested paths.** `{` and `}` join the characters escaped in a suggested path, as
  the matcher reads `{a,b}` as alternatives (C001-IF-011 §9 "Paths in suggested rules"); the
  scheduling of the code change is Q-braceescape-01.

Settled in the same revision, applying P-01's answers in Round 31 of the 10-spec questions log:

- **Unwritable rules are dropped** (Q-parenpath-02, "Drop it, check in T-133"). The built code
  carries a suggested rule whose path or matching text has unbalanced parentheses; C001-T-133
  makes `add_rules` return no update when a rule's text does not parse back to the same rule, so
  the CLI app never saves an entry it cannot read again (C001-IF-011 §9 "Rules that cannot be
  written").
- **Braces escaped in suggested paths** (Q-braceescape-01; defect D-020, C001-REQ-0749):
  C001-T-133 adds `{` and `}` to `escape_pattern` (C001-IF-011 §9 "Paths in suggested rules").
- **Git Bash paths without a drive** (Q-gitbashmount-01, "Log a defect, fix in T-133"; defect
  D-021, C001-REQ-0736, C001-REQ-0738). On Windows, a Bash redirection or `tee` target or path
  operand such as `/tmp/x` is checked as the file that Git Bash's mount table names, not as
  `C:/tmp/x`; the design is settled in Round 32 (below).

Settled in the same revision, applying P-01's answers in Round 32 of the 10-spec questions log:

- **D-021: session table from the shell** (Q-gitbashmap-01, "Session table from the shell";
  C001-REQ-0774, split from C001-REQ-0773 after critic CR-78). The
  session's Git Bash prints its own mount table (`/proc/mounts`) once per session, at the first
  check that needs it, with the session's environment and without start-up files; the engine
  maps each such path by the longest mount point; without a table, each such path cannot be
  resolved and asks (C001-IF-011 §4.6, §5, §8 "Git Bash paths without a drive"; how its lines are
  read: D-038, Round 39 below). It is the
  source the directory report already relies on, the shell's own path conversion (`pwd -W`,
  C001-REQ-0525), which therefore needs no change. Rejected candidates of the hand-back, whose
  scores are in the Round 32 entry: the Git installation's `/etc/fstab` read by the runtime, a
  fixed default table, no mapping with every such path unresolvable, and a table written by the
  epilogue of each command, which the command could forge. Taken by the architect within that
  design: the 10 000 ms time limit, the lazy start (no extra process for a session that never
  needs it), the failure kept for the session, and the file tools left unmapped because the
  runtime, not Git Bash, opens their paths. The catalogue follows: C001-COMP-016 runs the
  session query, and C001-COMP-005 depends on C001-COMP-016 (§2, §8.1). Threat model (§6.1): the
  query runs before the call is approved, but runs only the located Git Bash with a fixed script
  that takes no model input, writes no file and makes no network call.
- **D-022: `~` is the shell's `HOME`** (Q-tildehome-01, "Defect, fix in T-133 with D-021"). A
  Bash path operand, redirection target or `tee` operand that starts with an unquoted `~` names
  the file under the `HOME` of the command's shell, not under the runtime's home directory
  (C001-IF-011 §8 "`~` in Bash words"). The design follows from Q-gitbashmap-01 and the session
  environment of C001-IF-001 §11, with no new choice for P-01. On Linux and macOS, bash and zsh
  take `HOME` unchanged from the environment the runtime builds, so the engine reads it there and
  no process is started. On Windows, Git Bash sets and converts `HOME` during its own start, so
  the session query of D-021 prints it first, in the same run. Rejected: the runtime deriving
  the Windows value from `HOME`, `HOMEDRIVE`, `HOMEPATH` and `USERPROFILE`, which re-implements
  Git for Windows' start-up as the rejected `/etc/fstab` candidate re-implements its mount rules;
  a second query for `HOME` alone, one more process for an answer the first run gives.

Taken by the architect in the same revision, within the D-022 design:

- **`HOME` first, NUL-terminated.** The session query's output starts with a `HOME` record that
  a NUL byte ends, which no environment value holds (C001-REQ-0526), so a `HOME` with spaces or
  line feeds is read whole; an output without that record counts as no output (C001-IF-011 §8,
  "Git Bash paths without a drive", items 3 and 6).
- **An unusable `HOME` asks.** An unset, empty or relative `HOME`, and on Windows a session
  without query output, make each `~` word unresolvable: a target asks with no suggestion, an
  operand counts as outside the working directories. Rejected alternative: imitate the shell
  (the user account's home for an unset `HOME`, `/x` for `~/x` under an empty one, a path below
  the current directory under a relative one), which needs an account lookup on every platform
  for configurations that only the `env` option, `env_unset` or `empty_base_env(true)` create.
- **Other tilde prefixes ask.** `~user`, `~+`, `~-`, `~N`, a tilde prefix with a quoted
  character, and an argument written as an assignment with an unquoted `~` after its `=` or a
  `:`, which bash expands too, cannot be resolved. As built, `~user/…` counts as a path below the
  working directory, so `cat ~u/.ssh/id_ed25519` is approved as read-only while the shell reads
  the key in `u`'s home directory; C001-T-134 closes that with D-022 (C001-IF-011 §8, code note of "`~` in Bash words"). Rejected alternative: look
  up account home directories as the shell does, which needs an account database query per
  platform and Git for Windows' emulation of it.
- **A quoted tilde is literal.** `'~/x'`, `"~/x"` and `\~/x` are paths below the shell's current
  directory, as the shell reads them; the rule is decided on the word as written, before its
  quotes are removed.
- **Rule patterns unchanged.** A `~/p` pattern of a Read or Edit rule stays anchored at the
  runtime's home directory (C001-REQ-0737; C001-IF-011 §3, §8); only the words that the shell
  expands follow its `HOME`.
- **Changes not seen.** A `HOME` that a start-up file or the command itself sets is not seen
  (RK-6), as a mount made during the session is not (§6.1).

Settled in the same revision, applying P-01's answers in Round 33 of the 10-spec questions log:

- **D-023: words the shell evaluates** (Q-readonlyeval-01, "Log a defect, fix in T-133"). The
  read-only set approves no command in which bash or zsh can evaluate a word as a variable name or
  an arithmetic expression, because the analysis evaluates neither and a subscript runs the
  command substitutions written in it, quoted or not. `printf` with an option, with `%n`, or with
  a numeric conversion and an argument that is not a number word, and `test` or `[` with `-v`,
  `-R` or an arithmetic operator beside such a word, are not read-only; a command that holds
  `(( … ))`, an arithmetic `for`, a `[[ … ]]` with one of those operators, or a parameter or
  arithmetic expansion in a word outside its subcommands gets no read-only approval at all. Such a
  command falls to the normal decision order (C001-IF-011 §5 "Words the shell evaluates").
- **Path-resolution task** (Q-t133split-01, "Split in two tasks"). The code notes of D-019, D-021,
  D-022 and D-023 in C001-IF-011 name the task split from C001-T-133, which the planner numbered
  C001-T-134; the notes of D-020 and of the unwritable rules keep C001-T-133.

Taken by the architect within the D-023 design:

- **Number words, not subscripts.** An operand that the shell may evaluate must be a number word
  (`42`, `-1`, `3.5`), not merely free of `[`: a plain name is evaluated through its value, which a
  `for` loop of the same command can set to an array element
  (`for v in 'a[$(cmd)]'; do [[ v -eq 0 ]]; done`). Rejected alternative: exclude only operands
  that name an array element, which that loop passes.
- **One rule for bash and zsh.** zsh evaluates the operands of `test` and `[` and the arguments of
  `printf`'s numeric conversions as arithmetic expressions and assigns through `%n`; bash does
  none of these. The rules apply whatever the session's shell. Rejected alternative: rules per
  shell, which make the engine depend on the located shell and double the tests, for forms that
  read-only commands rarely need.
- **Constructs take the read-only set from the whole command.** `[[ … ]]`, `(( … ))` and an
  arithmetic `for` are no subcommands (C001-IF-011 §4.2), so the exclusion applies to the command:
  none of its subcommands counts as read-only. Allow rules still decide on the subcommands alone,
  as the normal decision order does; whether they should also stop there is Q-evalallow-01.
- **Literal words written down.** The as-built rule that every word of a read-only subcommand is
  literal (no expansion, no glob character) is now stated in C001-IF-011 §5; it already keeps
  `echo $((v))` and `echo ${x@P}` out of the set, so item 3 of "Words the shell evaluates" needs to
  cover only the words outside subcommands.

Found in the same review: command substitutions not found inside the operands of parameter
expansions, arithmetic expansions, arithmetic `for` headers and `case` patterns (C001-IF-011
§4.2), and `(` and brace expansion not treated as expansions in literal words (C001-IF-011 §4.6,
§5 "Literal words"), Q-analysisgaps-01; read-only commands that read files the check does not
see, Q-readonlypaths-01; allow rules and the constructs of D-023, Q-evalallow-01. Settled in
Round 34 (below).

Settled in the same revision, applying P-01's answers in Round 34 of the 10-spec questions log:

- **D-024, D-025: fixed with D-023** (Q-analysisgaps-01, "Defects, fix with D-023"). The code
  notes of C001-IF-011 §4.2 and §5 "Literal words" name C001-T-134; the behaviour they fix was
  already specified.
- **D-027: exact rule for the construct** (Q-evalallow-01). The parts of a command that evaluate
  outside its simple commands, `(( … ))`, an arithmetic `for` header, an evaluating `[[ … ]]`,
  `for`, `select` or `case` header, a here-string or here-document with an evaluating expansion,
  and a coprocess header, are **evaluating constructs**: each counts as a subcommand that deny and
  ask rules match as a pattern, that no allow rule approves except one equal to its matching text,
  that is never read-only, and that the suggestion names by that exact rule (C001-IF-011 §4.2,
  §4.4, §9). The matching text is the construct as written, white space runs reduced, the same for
  every rule kind.
- **D-026: inputs the analysis does not see** (Q-readonlypaths-01, "Defect, design now, new
  task"). A subcommand run by a bare `xargs` is never read-only; options that name a file read as
  data are path operands, options that name a list of further files or follow symbolic links
  below a directory operand exclude the subcommand; commands that read the current directory
  without an operand have the operand `.`; relative paths resolve against every directory the
  shell can be in at that point, from the Bash tool's session directory through the command's
  `cd`, `pushd`, `popd` and `chdir`, and a change whose target cannot be resolved (`cd -`, a stack
  entry, two operands, a non-literal or non-existent target, a relative target under a `CDPATH`
  of the session environment, after another change, or inside a loop or function body) makes the
  later relative paths unresolvable (C001-IF-011 §5 "Inputs the analysis does not see",
  "Directory changes"). The code note names C001-T-135, the new task before C001-M-06.
- **The walk goes on in this revision** (Q-revisionbound-01, "Keep going in this revision"). The
  results are below.

Taken by the architect within the D-026 and D-027 designs:

- **Allow rules keep stripping `xargs`.** `Bash(cat *)` approves `… | xargs cat`, as C001-REQ-0730
  and the reference do; only the read-only set stops there, because it judges operands and
  `xargs` hides them. Rejected alternative: keep `xargs` in the matching text for allow rules,
  which changes the parity behaviour of C001-REQ-0730 for a rule the user wrote.
- **Possible directories, not one.** A directory change counts whether or not it runs, and
  relative paths must lie inside against the start directory and every target before them; a
  relative target after another change, or inside a loop or function body, cannot be resolved.
  Rejected alternatives: follow the control flow (`&&`, `||`, subshells, loops), which needs an
  interpreter; and make every relative path after any `cd` unresolvable, which asks for the
  common `cd src && cat main.rs`.
- **A `cd` target must exist.** bash's `cdable_vars` and zsh's `CDABLE_VARS`, which a start-up
  file can set, turn a missing directory into a variable lookup. `CDPATH` is taken from the
  session environment, as `HOME` is on Linux and macOS (D-022); one set by a start-up file is not
  seen (RK-6).
- **Constructs, not whole commands.** Since an evaluating construct is a subcommand that is never
  read-only, the D-023 rule that took the read-only set from the whole command is replaced: the
  other subcommands are judged on their own (`(( 1 + 1 )) && ls` keeps `ls` read-only), so the
  exact rule of the construct is the only rule the suggestion adds.
- **Evaluating expansions, defined once.** Arithmetic expansions and the parameter expansions that
  evaluate (a subscript, an indirection, a transformation, a substring, an assignment, zsh's
  flags, zsh's unbraced subscript) are evaluating; a plain `$name` or `${name:-word}` is not
  (C001-IF-011 §5 item 1). This narrows the D-023 rule for words outside subcommands, which took
  every parameter expansion, so that `cat <<EOF` with `$HOME` in its body stays read-only and
  needs no multi-line exact rule. Rejected alternative: keep every parameter expansion, which
  would make each such here-document an evaluating construct under any allow rule.
- **A `for` list value with a subscript.** A `for` or `select` header whose list value holds `[`
  followed by `$` or a backquote is an evaluating construct, because the loop gives that value to
  a name that an exactly approved `[[ v -eq 0 ]]` would then evaluate. Rejected alternative: leave
  the header out, so that a saved `Bash([[ v -eq 0 ]])` approves the same construct after any loop
  that sets `v`.

Found in the same walk, settled by the existing rules (C001-IF-011; each code note names its
defect and task since Round 35, Q-bashgapsfix-01 below):

- **Redirections of compound commands and function bodies** are file accesses (§4.6; D-028). As
  built they are not checked at all: `{ echo hi; } > .git/hooks/pre-commit` is approved as
  read-only.
- **Spellings of options** (§5; D-029): one-letter options grouped in one word, attached values
  and unique prefixes of long options are recognised, as the tools accept them; added exclusions
  `rg --hostname-bin`, `tree -R`, `file -C`, `sort -T`, git `--bare`; `rg --files` operands are
  paths. As built, `sort -uo .git/hooks/pre-commit in.txt` and `git grep --open='sh -c id' x` are
  approved as read-only. Wrapper options of §4.3 follow the same rule.
- **Bare `Bash` and `*` deny and ask rules match every Bash call** (§2, §4.4 "Empty matching
  text"; D-030), as §2 already stated; as built they miss commands without a matching text.
- **Nesting bound** (§4.1, C001-NFR-009; D-031): a text nested more than 64 levels is
  unparseable, so the parser cannot overflow the stack and abort the host process (suspected, to
  be confirmed by a test first). Since Round 39 each `case` counts 8 levels (D-040, below).
- **Targets the shell does not open as files** (§4.6; D-032): `/dev/tcp/…`, `/dev/udp/…` and
  zsh's `>!` cannot be resolved. With them: a word starting with `=` (zsh) is not literal and a
  process substitution word is no path operand (D-025); a named file descriptor `{name}>` assigns
  `name` (§5 item 2; D-023).
- **Relative Bash paths resolve against the shell's directory** (§8, as already stated); as built
  they resolve against the primary working directory. Fixed with D-026.
- **File tests are path operands** (`test`, `[`, and the file tests of `[[ … ]]`), as
  C001-REQ-0734 reads. Fixed with D-026.
- **Windows name normalisation** (§8 "Text of the forms"; D-033): stream suffixes and trailing
  dots and spaces are removed as Windows removes them, so `.claude./settings.json` is a protected
  path.
- **Protected start-up files** (§6; D-034): `.bash_aliases` and `.bashrc.d/`, which the default
  `~/.bashrc` of Debian, Ubuntu, Fedora and RHEL sources.

Settled in the same revision, applying P-01's answers in Round 35 of the 10-spec questions log:

- **D-035: repository check in the engine** (Q-gitconfig-01, "Repository check in engine"). A
  `git` subcommand stays read-only only when, walking up from each directory it can start in, a
  `.git` entry is reached before any folder that holds `HEAD`, its git directory is or lies below
  a directory named `.git` in both path forms, it is no partial clone, the session environment
  sets no `GIT_DIR`, and the command writes no file named `HEAD`; `--bare` is excluded
  (C001-IF-011 §5 "Repository check", §7). Git therefore stays read-only in normal repositories, whose configuration is
  protected, and the check needs no git process and no git version. Rejected candidates of the
  hand-back, whose scores are in the Round 35 entry: git never read-only, a fixed git environment
  (`safe.bareRepository=explicit`, `GIT_NO_LAZY_FETCH=1`, git 2.38 or later), keeping the rule as
  specified under RK-6, and read-only git only in a trusted folder.
- **Evaluating subcommands: exact rule** (Q-evalwords-01, "Exact rule, every evaluating cmd";
  folded into D-027). The forms of C001-IF-011 §5 item 2, `let`, a subcommand with a word whose
  value holds a subscript, and one with a word that holds an evaluating expansion match an allow
  rule only by equality with their matching text, as an evaluating construct does; the suggestion
  names that exact rule (C001-IF-011 §4.2 "Evaluating subcommands", §9).
- **D-036: deny and ask rules see through the cheap forms** (Q-denyrewrite-01, "Close the cheap
  forms"). Deny and ask rules also match a subcommand's unquoted matching text, its words with
  quotes and escapes removed, in which `exec` and `env` are stripped with the other wrappers;
  allow rules and the read-only set are unchanged (C001-IF-011 §4.3, §4.4 "Texts for deny and ask
  rules").
- **Seven defects, split by code area** (Q-bashgapsfix-01). D-028, D-030, D-031 and D-032 go to
  C001-T-134; D-029, D-033 and D-034 go to C001-T-135; both write their tests first and come
  before C001-M-06. The architect assigned D-035 to C001-T-135 and D-036 to C001-T-134, and D-027
  to C001-T-134, since the answers to Q-gitconfig-01, Q-denyrewrite-01 and Q-evalallow-01 name no
  task; the planner confirmed them (`20-plan/handoff.md`). C001-IF-011 §11 lists every open defect
  of the Bash analysis with its sections, its task and who assigned it, the code that two tasks
  share, and the order of the tasks.

Taken by the architect within these designs:

- **A `HEAD` entry marks a repository folder.** The walk treats any folder that holds an entry
  named `HEAD` as a bare repository, a wider test than git's (which also needs `objects/` and
  `refs/`, or a `commondir` file, and a valid `HEAD`), so a near miss costs a prompt and never an
  approval, and the test does not depend on the git version. Rejected alternative: imitate git's
  test, which a version of git can change.
- **A write of `HEAD` in the same command.** The check runs before the command, so
  `echo 'ref: refs/heads/main' > x/HEAD; git -C x status` would turn `x` into a repository after
  the check. A redirection or `tee` target named `HEAD` therefore takes the read-only set from
  every `git` subcommand of the command. A command that runs with no allow rule, no
  `bypassPermissions` and no answer of the user creates files only through such targets.
  Rejected alternative: any write in a folder that the walk visits, which
  would also take `git log > log.txt` out of the set.
- **The git directory must be protected.** A `.git` link to another folder, a `.git` file that
  names a folder elsewhere, or a common directory outside a `.git` directory makes git read a
  `config` whose name is not protected, so such a repository is not read-only. Linked worktrees
  and submodules keep their git directories below `.git` and stay read-only. Rejected
  alternative: follow any `.git` file, whose target the model may be able to write.
- **Partial clone by text.** The engine looks for `promisor` or `partialclone` in the text of the
  repository's `config` and `config.worktree` and for `.promisor` pack files, with no
  configuration parser and no git process. Rejected alternative: ask git (`git config`), one more
  process per check and a dependency on the git version. Includes are not followed; since the
  critic fixes below, a `config` that includes other files makes git not read-only instead.
- **`GIT_DIR` in the session environment.** git then takes the repository from it without a
  walk, so no `git` subcommand is read-only; the variable comes only from the user (C001-IF-001
  §11), and a command that sets it keeps its assignment (C001-IF-011 §4.3).
- **One subscript test.** "A word whose value holds a subscript" uses the test that already
  decides a `for` list (a `[` followed later by a `$` or a backquote). Rejected alternative: a
  test for a leading `name[`, which misses `declare -i 'x=1+a[$(id)]'`. The cost first stated
  here ("under `Bash(sed *)`, `sed -n '/[a-z]$/p' notes.txt` asks once") understated it, as critic
  CR-79 found: applied to every command, the test took common `awk`, `sed`, `jq`, `perl` and
  `git commit` calls away from wildcard and bare `Bash` allow rules, each new call asking again
  in the CLI app (its exact rule approves only itself) and being denied in unattended runs with
  no callback (C001-REQ-0703). P-01 limited it to builtins that take a name (Round 37, below).
- **Two texts for deny and ask rules.** Rules match the text as written, with `exec`, `env` and
  the quotes kept, and the unquoted, stripped text, so a rule that names `env` or quotes still
  matches. `env -S` ends the stripping, as it reads its command from a string as `sh -c` does.
  Rejected alternative: replace the text as written by the unquoted one, which would make
  `Bash(env *)` miss `env FOO=1 make`.

Settled in the same revision, applying P-01's answers in Round 37 of the 10-spec questions log
(the critic's re-review, CR-76 to CR-91):

- **D-037: `>&WORD` is a write** (Q-dupredirect-01, "Defect, path-resolution task"). `[N]>&WORD`
  whose WORD is not a duplication is a write of the file WORD, checked as an Edit call and
  suggested like `&>`; a duplication is `[N]>&` or `[N]<&` followed by digits, digits and `-`, or
  `-`; a WORD that is not literal cannot be resolved (C001-IF-011 §4.6, §9). C001-T-134 writes
  the tests first; as built, `redirect.rs` › `access_of` already takes the main form as a write.
- **Builtins that take a name** (Q-subscripttest-01, "Builtins that take a name"; folded into
  D-027). The value test of an evaluating subcommand applies only when its command name is `read`,
  `unset`, `declare`, `typeset`, `local`, `export`, `readonly`, `mapfile`, `readarray`,
  `getopts`, `wait`, zsh's `vared` or zsh's `print -v`; the `for` list test of the evaluating
  constructs stays (C001-IF-011 §4.2). Cost: a call of one of these builtins whose word holds a
  subscript with a substitution needs its exact rule; `Bash(awk *)`, `Bash(sed *)`, `Bash(jq *)`
  and `Bash(git commit *)` keep approving the calls they approved before this revision.

Taken by the architect in the same fixes:

- **The nesting bound counts the whole analysis** (CR-80). A re-parsed text counts one level and
  starts at the level at which it stands, so 64 levels bound the stack depth of the analysis.
  Rejected alternative: keep a bound per text and bound the product with `MAX_DEPTH`, which needs
  a second limit and a test of the product, and still lets the depth grow with each kind of
  re-parsed text that D-024 adds.
- **Exact levels for the boundary kinds** (CR-81). A subshell, a group and an `if … fi` count
  exactly one level, so the 64-level rows of the scenarios have one expected outcome; the other
  kinds keep the freedom to over-count, except `case`, which counts exactly 8 since Round 39
  (D-040, below). Rejected alternative: let those rows accept either outcome, which makes the
  boundary untestable.
- **A command of redirections only is no subcommand for allow rules** (CR-82). `> out.txt` needs
  no approval of its own; §4.6 checks its target, and a command with nothing else has no
  subcommand and asks with no suggestion. Under the approved text, `Bash(*)`, a bare `Bash` allow
  rule and `Bash(> out.txt)` approved it. Now none does: in mode `acceptEdits` it asks, and with
  no callback it is denied (C001-REQ-0703); `: > out.txt` stays approvable, and `Bash(> out.txt)`
  is ignored with a warning (CR-83, next bullet; critic CR-95). Deny and ask rules still see it,
  with the empty text. "Rules that cannot be written" now covers any rule whose text does not parse
  back to itself, which is the test the C001-T-133 code note already describes. Rejected
  alternative: approve a command of redirections only when its targets are approved, which
  needs an exception to "at least one subcommand" in C001-REQ-0727 and C001-REQ-0749 for a form
  that `: > out.txt` already covers.
- **Bash rules that name a redirection are ignored with a warning** (CR-83). A Bash rule of any
  behaviour whose specifier, parsed as a command, carries a redirection (here-documents and
  here-strings excepted, so that the exact rules of evaluating constructs stay) is ignored with
  the existing warning `permissions.rule_never_matches` (ERR-DIAG-006, fix "Use Edit(...) or
  Read(...) rules"); no new code is needed. The test parses the specifier rather than looking
  for a `>` character, so `Bash((( n > 1 )))` and `Bash([[ a < b ]])` stay. Rejected
  alternatives: keep such deny and ask rules in force with a new warning code, which needs a new
  `DiagnosticCode` and an `errors.md` row for rules that match only quoted operator characters;
  state the change in the parity notes only, which leaves the user's deny rule silently weaker.
- **A `.git` directory must hold `HEAD` to end the walk** (CR-84). Otherwise the walk tests the
  directory that holds it, as git does, so an empty `x/.git/` cannot hide a model-written bare
  repository in `x`. A damaged `.git` that holds `HEAD` stays under RK-6, because only the user
  can make one (C001-IF-011 §5 "Repository check", item 3).
- **Includes make git not read-only** (CR-86). A repository `config` or `config.worktree` whose
  text holds `[include` (which also finds `[includeIf`) costs a prompt, so an included file cannot
  name a promisor remote unseen; the residual of §6.1 is dropped and C001-REQ-0735 holds as
  stated. Rejected alternative: follow the includes, which needs a configuration parser and the
  conditions of `includeIf`.
- **Order of C001-T-133 and C001-T-134** (CR-90). The order of `20-plan/handoff.md` stays.
  C001-T-133 builds the text of a subcommand that keeps its assignments from its words, as D-013
  creates it; the rows of C001-TS-07511 and C001-TS-07512 that `20-plan/60-test-plan.md` places in
  C001-TC-112 run in C001-T-134, which builds the other texts without redirections (C001-IF-011
  §11 "Order of the tasks"). Rejected alternatives:
  C001-T-133 builds every text without redirections, which moves the D-019 code against P-01's
  split (Q-t133split-01); reverse the order, which leaves C001-T-134's scenarios waiting for the
  target rules of D-012.

Settled in the same revision, applying P-01's answer in Round 38 of the 10-spec questions log:

- **Bypass approves what no rule can check** (Q-bypassunresolved-01, "Bypass approves them, as
  built"; critic CR-77). A Bash command that cannot be parsed or nests past the bound, and a
  redirection or `tee` target whose file cannot be determined, reach the ask outcome in every
  mode except `bypassPermissions`, where C001-REQ-0706 approves them unless a deny or ask rule
  matches the command or another part of it (C001-IF-011 §4.1, §4.6 "In every mode but
  `bypassPermissions`", §8 "Git Bash paths without a drive" item 6; C001-SPEC-STATES §3). It is
  the built behaviour (`engine.rs` › `Inner::bash_call`): no defect and no code change, so
  C001-T-134 keeps its scope. Cost, under RK-6 (§6.1): in that mode a deny rule for the file a
  variable target names (`make > $OUT`) or for a part of an unparseable command does not stop
  it, as it does not stop `sh -c`. Not chosen, with the scores of the Round 38 entry: asking before
  the mode in every mode, which makes an unattended `bypassPermissions` run with no callback deny
  every command that writes to a path held in a variable (`sort "$f" > "$f.out"`,
  C001-REQ-0703) and needs a code change; asking in bypass only when a deny rule could apply,
  which adds a condition and a code change; and approving unparseable commands but asking for
  unresolvable targets, which splits one rule with no principle.

Settled in the same revision, applying P-01's answers in Round 39 of the 10-spec questions log
(defects D-038 to D-040, raised by C001-T-134; C001-IF-011 §11 lists their sections and task):

- **D-038: mount lines read from the right** (Q-mountparse-01, "Split right, refuse
  ambiguity"). Git for Windows writes a space inside a mount line's fields as it is, so the
  reader of the session query removes the four fixed fields from the right and splits the rest
  where a drive or UNC path is left; a line that two splits fit leaves the session without a
  table (C001-IF-011 §8 "Git Bash paths without a drive", items 3 and 6). Not chosen: a mount
  point without spaces, which maps a user's `/etc/fstab` mount point with a space to the wrong
  file; the output of the `mount` program, as ambiguous and one more program; one `cygpath` call
  per path, one process per path. Recorded with it, without a question: as observed in D-038,
  `/tmp` was mounted on the Windows user's temporary directory (`usertemp`) although the session
  environment's `TMP` and `TEMP` named another directory, and no rule depends on it; `/cygdrive/…`
  is no drive form (C001-IF-011 §8, item 3).
- **D-039: a builtin may evaluate the subscript** (P-01's request in Round 39). C001-IF-011 §4.2
  "Evaluating subcommands" item 3 now says "may evaluate", since bash evaluates the subscript of
  `unset 'a[$(…)]'` only for an existing array; the rule is unchanged.
- **D-040: a `case` counts 8 levels** (Q-casenesting-01, "Each case counts 8 levels"). The parse
  time of brush-parser 0.5.0 grows exponentially with nested `case` commands, so at most 8 nest
  within the bound and a deeper text is unparseable without being parsed (C001-IF-011 §4.1).
  Not chosen: a time limit on the parse, since a thread cannot be stopped and an abandoned parse
  keeps a core busy; accepting the risk, which lets a model-written command stall the permission
  check; patching or forking brush-parser, a fork to maintain.

Settled in the revision opened on 2026-12-06, applying P-01's answers in Rounds 48 and 50 to 52
of the 10-spec questions log (Q-clireplay-01, Q-clilist-01, Q-cliexitid-01; Q-clireplay-02,
Q-sessionhelpers-01; Q-cliexitid-02, Q-clilistjson-01; Q-cliexitid-03):

- **Session reading in the SDK, not in the CLI app.** The listing and the resume display read
  transcripts through two new facade functions, `list_sessions` and `recent_exchanges`, which call
  the session store without opening a session (C001-IF-001 §10; C001-IF-010 §4). Both are public
  SDK functions for every application (Q-sessionhelpers-01, "Add the two SDK functions", answered
  by P-01 in Round 50); they bring forward part of the session helpers that C001-DEC-005 defers,
  and the other helpers stay deferred (C001-IF-001 §10). C001-COMP-014
  now depends on C001-COMP-007 for them. Not chosen: the CLI app reading the storage directory
  itself, which breaks C001-DEC-004 and the one-reader rule of C001-IF-009 (the transcript format
  belongs to the session store), and would copy the project key, collision rule and first-line
  rule into the app; a `Client` method, which needs an open session, a credential and a lock, all
  of which the listing must avoid; hidden CLI-only functions, which bend "built on the public
  crates only" of C001-IF-004 (the option P-01 did not take in Q-sessionhelpers-01).
- **Readers take no lock.** Neither function opens or tests a session lock (C001-REQ-0941). A
  probe with `try_lock` would take the lock for a moment and could make a concurrent resume fail
  with ERR-SES-002 (C001-IF-010 §5).
- **The listing follows the continue rules** (C001-REQ-0931). Same project directory, same
  transcript rule, same order, I/O failures counted as no match. The first entry is therefore the
  session that `--continue` picks, unless that transcript is unreadable: an unreadable transcript
  is left out with the warning diagnostic `session.transcript_unreadable` (ERR-DIAG-016;
  C001-REQ-0933), which the CLI app writes as a `warning:` line (C001-REQ-1266). The diagnostic goes through the options' sink, the
  SDK's one warning mechanism (C001-IF-001 §12), so `SessionSummary` needs no error state.
- **One turn count for list and display.** A turn is an exchange: a prompt record and the records
  after it up to the next prompt record (C001-IF-010 §4; the exchange of the C001-CAP-12
  conventions). A turn killed or ended by a termination signal therefore still counts and shows.
- **Display formats.** Times are in UTC, RFC 3339 with whole seconds, so that the output needs no
  time-zone data and is the same on every machine. Prompt starts have their white space trimmed
  and runs of it reduced to one space, then are cut at 50 characters with the marker `...`
  (C001-REQ-1259); the JSON record carries the same prompt start without visible escapes
  (C001-REQ-1260). Tool inputs of the resume display are cut at 80 characters with the same
  marker (C001-REQ-1256). Prompts and replies of the resume display are shown in full, whatever
  their length (C001-REQ-1255; Q-clireplay-02, "Show in full", answered by P-01 in Round 50). The
  display needs a terminal attached, standard input and standard error both (C001-REQ-1254,
  C001-REQ-1257). User, tool and model lines carry indented
  prefixes, distinct from the approval prompt's labels. Tool inputs are written as compact JSON
  with sorted object keys, an order that does not depend on serde_json's features (C001-IF-004
  "Resume display").
- **Session line only for a session that can be resumed.** The session line comes after the
  restore sequence, so that a terminal left in a concealing state shows it. It is written when the
  session was continued or resumed, or is a new session for which `recent_exchanges(&options,
  &id, 0)` succeeds; otherwise no line is written (C001-REQ-1268, C001-REQ-1269; Q-cliexitid-02,
  "Leave it out", Round 51; Q-cliexitid-03, "Follow exactly", Round 52). The check uses the public
  API, reads only and takes no lock (C001-IF-001 §10), so the CLI app still reads no storage
  itself, and it runs once, at the end, after the session is closed or cancelled. Not chosen:
  "a `Client::send` returned `Ok`", which names an ID that `--resume` rejects when every turn
  failed its setup or was cut short before the transcript was created; deciding from turn
  results, which a termination signal during the first turn precedes; always writing the line
  with a "(not saved)" mark, which needs the same check and a second line format.

Residual under RK-6, stated in §6.1: hard links to files outside the working directories; a
file, link or repository folder changed between the check and the run; the functions, aliases and
options of the user's start-up files, the configuration of a repository's `.git/` directory and of
the user's git files, and the drivers of that configuration that a `.gitattributes` file selects;
the forms that deny and ask rules still miss (`sh -c`, `eval`, `env -S`, `sudo`, absolute
command paths, variables, aliases); and, in `bypassPermissions`, the unparseable commands and
unresolvable targets that the mode approves with no rule checked against them.

Settled in the revision opened on 2026-12-07 for defect D-057, the outside cause of defect D-052,
applying P-01's answer in Round 53 of the 10-spec questions log (Q-winconsole-01, "All three"):

- **Console on Windows: one rule in the process runner.** The Bash tool, the key helper and the
  session query all start their Git Bash through C001-COMP-016
  (`crates/oxigent-core/src/process/runner.rs` › `run`, called from `oxigent-tools`
  `bash/mod.rs` and from `oxigent-core` `credential/helper.rs`, `permission/gitbash.rs` and, since
  the revision for defect D-066 (below), `prompt/environment.rs` for the OS-version lookup), so
  the rule of C001-IF-012 §9 "Console on Windows" (C001-REQ-0532, C001-REQ-0242, C001-REQ-0775,
  C001-REQ-1113) is one change there that every start gets; C001-COMP-012, C001-COMP-010, the
  session query's caller and C001-COMP-009 keep their calls. Not chosen: the rule in each caller, which four code paths would
  repeat and a later caller could miss.
- **Mechanism: candidate for a 20-plan ADR.** The requirements name the process creation flag
  `CREATE_NO_WINDOW` as the expected mechanism and leave the choice to 20-plan; the G2 revise row
  of 2026-12-07 in `change.md` names it too. Fit with C001-ADR-003, checked in the pinned
  `process-wrap` 11.0.0 (`src/tokio/job_object.rs` › `JobObject::pre_spawn`,
  `src/tokio/creation_flags.rs` › `CreationFlags`): the Job Object wrapper sets the creation
  flags of the command itself, `CREATE_SUSPENDED` for the assignment plus the flags of a
  `CreationFlags` wrapper, so a flag set directly on the inner command is replaced and has no
  effect. The flag must go through the `CreationFlags` wrapper, which needs the crate's
  `creation-flags` feature, not among the features pinned now (`tokio1`, `job-object`,
  `kill-on-drop`, `process-group`; C001-T-003 outcome); the feature brings no new crate. Other
  mechanisms the ADR can weigh: `DETACHED_PROCESS`, which leaves the shell with no console at all,
  so what a console program it starts then gets depends on the MSYS2 runtime; a new console with
  a hidden window, which needs the window show state of the start-up information, offered by
  `std` only as an unstable API (to confirm in the ADR), hence `unsafe` code on stable Rust
  (C001-CON-16); a pseudo console, the same or a new dependency. To verify on the
  Windows runner with the pinned Git for Windows: that the job still empties when the tree ends,
  also with the console host process that Windows starts for the shell's own console; that
  C001-NFR-002 still holds; and the closing condition of D-057 and D-052, 100 Windows CLI jobs
  under CPU load without a hang (Q-winconsole-02).

Settled in the same revision, applying P-01's answer in Round 54 of the 10-spec questions log
(Q-helperinterrupt-01, "Interrupt ends it"; critic CR-142):

- **A key-helper run ends on the turn's interrupt and cancel signal.** C001-COMP-003 makes the
  turn's signal exist from the start of setup and hands it, through the turn-start seam
  (`crates/oxigent-core/src/session/mod.rs` › `TurnStart::turn_start`), to every key-helper run
  of the turn; C001-COMP-010 runs the helper under it and C001-COMP-016 stops the tree as for a
  Bash command (C001-REQ-0518), so the turn ends only after the tree is gone (C001-REQ-0243). Two
  gaps in the code today: the setup hook runs before `Pending::begin_turn` registers the turn's
  token, so `Client::interrupt` during setup returns at once (`session/pending.rs` ›
  `Pending::interrupt`), and the facade's wiring runs the setup attempts under a fresh token that
  nothing cancels (`crates/oxigent/src/start.rs` › `HelperHook::run`), which cancel does not
  reach either. A setup run stopped this way ends the turn with `turn_setup_failed` and no further
  attempt of C001-REQ-0210. The rerun of C001-REQ-0208 already runs under the request's token, a
  child of the turn's (`SwappableClient::send`), so an interrupt there ends the turn with
  `aborted_streaming` as during a response. Not chosen: a time limit on helper runs, which
  overturns Q-helpertimeout-01; dropping the setup future, which relies on kill-on-drop and does
  not wait for the tree to be gone before the turn ends.

Settled in the revision opened on 2026-12-09 for defect D-066 and the two observations of the
C001-DOD-017 review record, applying P-01's answers in Round 57 of the 10-spec questions log
(Q-d066-01, "Route through the runner"; Q-dod017obs-01, "Fix both"):

- **OS-version lookup through the process runner.** C001-COMP-009 starts the lookup's program
  (`cmd /D /C ver` on Windows, `/D` so that no AutoRun command of the registry runs before `ver`;
  `sw_vers -productVersion` on macOS) only through C001-COMP-016's `run`, so the console rule
  above holds for it as a fourth start (C001-REQ-1113; C001-IF-012 §9 "Console on Windows",
  item 7). The program is no shell and needs no Git Bash. Not chosen:
  reading a file on macOS (Q-d066-01 option 2) and a new crate on Windows (option 3). **Point for
  the D-066 task:** the lookup is awaited on the caller's runtime once at session start, before the
  block is built, and creates no runtime and no thread of its own (C001-CON-15; §6 "Performance").
  The first D-066 commit fe20914 still ran it on a current-thread runtime of its own; the rework
  under C001-T-072 removes that (mailbox cnd-0068).
- **User info of URLs masked in error and diagnostic texts** (observation O1). The rule of
  [errors.md](../50-interfaces/errors.md) "URLs in texts" is applied where a text is made, before
  it reaches an error value, a message, a tool result, a transcript or a sink, and not by the
  diagnostics scrubber, which knows only the values on its secret list and never reaches `Error`
  `Display`. It finds the user info in the text with two rules. The `<url>` of ERR-CFG-016, which
  is invalid by definition, is masked value-wide: from the end of a leading `<scheme>://`, or from
  its first character, up to and including its last `@`, so a malformed value (`http//u:p@x`,
  `//u:p@x`, a space in the password, `u:p@h/v1?next=https://x`) is covered too. A library error
  text that the runtime inserts, such as a connection failure that embeds the request URL, gets
  the `://` rule, which masks the authority's user info of each `<scheme>://` URL and matches no
  text without `://`; no generic `user:pass@` match runs over all texts. Output of a command or
  tool carried in a result (ERR-TOOL-019, custom tool results) is not a text the runtime composes
  and passes through unchanged. `ConfigErrorKind::InvalidBaseUrl::url` stores the masked form
  (C001-IF-001 §13), and the `Debug` of `Options` shows `base_url` masked (C001-IF-001 §3).
- **Key-helper key on the diagnostics secret list** (observation O2). C001-COMP-010 adds each key
  the key helper returns to the secret list of the session's diagnostics (§6 "Security:
  secrets"). Today the list is fixed when the session's diagnostics are built
  (`crates/oxigent/src/start.rs`, `Diagnostics::with_secrets`), before the helper runs at the
  first turn's setup, so the list must accept a value added later; a refreshed key
  (C001-REQ-0208) is added too and the earlier one stays on the list.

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
  C001_COMP_014 --> C001_COMP_007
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
  C001_COMP_005 --> C001_COMP_016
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
- [sequences/list-sessions.md](sequences/list-sessions.md) — list sessions (CLI)
- [sequences/cli-resume-display-exit.md](sequences/cli-resume-display-exit.md) — CLI line-based conversation: resume display and session line
