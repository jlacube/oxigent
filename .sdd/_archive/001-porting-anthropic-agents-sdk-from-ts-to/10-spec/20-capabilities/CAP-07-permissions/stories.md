---
id: "C001-CAP-07"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Permissions"
---
# C001-CAP-07 — Permissions: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-07.

### C001-US-0701 — Choose a permission mode
- **As a** P-02 Rust SDK developer
- **I want** to start a query in one of the modes `default`, `acceptEdits`, `dontAsk` or `bypassPermissions`, with `bypassPermissions` available only after an explicit opt-in
- **So that** the agent's autonomy matches my use case
- **Value / outcome:** one switch for the level of autonomy
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-07
- **Context & notes:** F-12 is kept in part with these four modes (C001-DEC-005). `bypassPermissions` needs an explicit opt-in, is refused when running as root, and deny rules still apply in it (F-12, RC-24). A query starts in `default`; in `default`, a call that needs approval with no permission callback is denied (F-12, RC-24). A default mode from `.claude/settings.json` or `.claude/settings.local.json` applies only after workspace trust (Q-trustlocal-01), and `bypassPermissions` never comes from project or local settings (RC-24, C001-DEC-009). A mode the user selects counts as approval only for the calls it approves: `acceptEdits` approves file edits only, and of the modes only `bypassPermissions` approves web calls without a rule (C001-DEC-006, Q-acceptedits-01).
- **Out of scope:** `auto` mode and its classifier (RC-27); `plan` mode and its tools (RC-23).
- **Requirements:** C001-REQ-0701, C001-REQ-0702, C001-REQ-0703, C001-REQ-0704, C001-REQ-0705, C001-REQ-0706, C001-REQ-0707, C001-REQ-0708, C001-REQ-0709
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-12; RC-24; C001-DEC-005, C001-DEC-006

### C001-US-0702 — Change the permission mode during a session
- **As a** P-02 Rust SDK developer
- **I want** to switch the permission mode of a running multi-turn session and learn which mode is in effect afterwards
- **So that** my users can grant or withdraw autonomy without restarting the session
- **Value / outcome:** autonomy that follows the conversation
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-07
- **Context & notes:** F-15 set permission mode is kept (C001-DEC-005); it reports the mode now in effect (F-15). It needs the multi-turn `Client` (C001-US-0103). Status messages carry the permission mode (F-06).
- **Requirements:** C001-REQ-0710, C001-REQ-0711, C001-REQ-0712, C001-REQ-0713
- **Traces to:** C001-GOAL-01; F-06, F-12, F-15; RC-24; C001-DEC-005

### C001-US-0703 — Allow, ask or deny tool calls by rule
- **As a** P-02 Rust SDK developer
- **I want** allow, ask and deny rules, each a tool name or a tool name with a specifier, taken from options and settings and evaluated deny first, then ask, then the mode, then allow
- **So that** I pre-approve safe operations and block dangerous ones
- **Value / outcome:** declarative policy for tool use
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-07
- **Context & notes:** Evaluation order of F-12 and RC-24 without hooks (hooks are RC-36, later). A bare tool name in a deny rule removes the tool from the model's context (RC-24); the allow list auto-approves and is not a whitelist (F-12); tool-name globs per F-12. Parameter-level rules `Tool(param:value)`; `Edit(...)` covers every file-writing tool and a `Read(...)` deny also blocks Edit and Write on the path (RC-10). Rules from files follow settings precedence and workspace trust (C001-CAP-08).
- **Requirements:** C001-REQ-0714, C001-REQ-0715, C001-REQ-0716, C001-REQ-0717, C001-REQ-0718, C001-REQ-0719, C001-REQ-0720, C001-REQ-0721, C001-REQ-0722, C001-REQ-0723, C001-REQ-0724, C001-REQ-0725
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-12; RC-10, RC-24

### C001-US-0704 — Match Bash rules against every part of a compound command
- **As a** P-03 CLI app user
- **I want** Bash permission rules matched against each subcommand of a compound command, with fixed wrappers stripped and unparseable commands treated as needing approval
- **So that** an allow rule for `git status` cannot approve `git status && rm -rf build`
- **Value / outcome:** allow rules that mean what they say
- **Priority:** Must · **Size hint:** L · **Capability:** C001-CAP-07
- **Context & notes:** RC-25 (split operators, wrapper list, built-in read-only command set, redirection targets checked against path rules). Bash rules are not a security boundary (RC-25, RK-6); the sandbox is later (RC-28); threat model in [architecture.md §6.1](../../60-architecture/architecture.md#61-threat-model). Building or reusing a shell parser is an ADR candidate for 20-plan (C001-R-003 §G; C001-IF-011 §4.1). The Bash tool uses Git Bash on Windows (Q-winshell-01), so one Bash-syntax analysis serves every OS.
- **Requirements:** C001-REQ-0726, C001-REQ-0727, C001-REQ-0728, C001-REQ-0729, C001-REQ-0730, C001-REQ-0731, C001-REQ-0732, C001-REQ-0733, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736
- **Traces to:** C001-GOAL-03; F-12; RC-25; RK-6

### C001-US-0705 — Confine file access with path rules and working directories
- **As a** P-03 CLI app user
- **I want** file tools to work without prompts inside the working directory and the directories I add, path-scoped Read and Edit rules to apply, and protected paths such as `.git` and shell configuration files to need approval
- **So that** the agent cannot silently touch files outside my project or its sensitive configuration
- **Value / outcome:** a clear file-access boundary
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-07
- **Context & notes:** RC-26 (gitignore-style patterns; `//` absolute, `/` relative to the project root, `~/` home; added directories grant file access, not configuration discovery; protected-path list and per-mode behaviour; settings that block access outside the working directories). `Read(...)` deny applies to Grep and Glob on a best-effort basis (RC-26). On Windows, the session query that gives the shell's `HOME` and mount table does not share the console of the runtime process (defect D-057; Q-winconsole-01).
- **Requirements:** C001-REQ-0737, C001-REQ-0738, C001-REQ-0739, C001-REQ-0740, C001-REQ-0741, C001-REQ-0742, C001-REQ-0743, C001-REQ-0744, C001-REQ-0745, C001-REQ-0746, C001-REQ-0747, C001-REQ-0773, C001-REQ-0774, C001-REQ-0775
- **Traces to:** C001-GOAL-03; F-12; RC-26

### C001-US-0706 — Decide tool calls in code with a permission callback
- **As a** P-02 Rust SDK developer
- **I want** to register an async callback that receives each tool call no rule or mode resolved and returns allow, optionally with changed input or permission updates, or deny, with a message and optionally an interrupt
- **So that** my application can implement its own approval interface or policy
- **Value / outcome:** the `canUseTool` capability of the reference SDK
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-07
- **Context & notes:** F-12 `canUseTool` contract (called only when nothing earlier resolved the call; context with suggestions, blocked path, decision reason and tool-use ID; allow and deny results). The TypeScript SDK has no prompt timeout (F-12); the Rust behaviour is set in requirements. A changed input is validated and checked against deny rules again (C001-REQ-0751, C001-REQ-0767). Suggested updates are the narrowest that approve the call; a file read gets a path rule, never a new working directory (C001-REQ-0749, C001-REQ-0768). Callback style per C001-OA-002, relying on C001-AS-03; shape in C001-IF-001 §8. The CLI app's terminal prompt is built on this callback (C001-US-1204).
- **Out of scope:** routing of `AskUserQuestion` through the callback (RC-23, later).
- **Requirements:** C001-REQ-0703, C001-REQ-0748, C001-REQ-0749, C001-REQ-0750, C001-REQ-0751, C001-REQ-0752, C001-REQ-0753, C001-REQ-0754, C001-REQ-0755, C001-REQ-0756, C001-REQ-0767, C001-REQ-0768, C001-REQ-0772
- **Traces to:** C001-GOAL-01; F-12; RC-24; C001-DEC-002

### C001-US-0707 — Save approved permission updates for later sessions
- **As a** P-02 Rust SDK developer
- **I want** permission updates returned by my callback to be applied to their destination (this session, the project, the local project or my user settings) and saved where the runtime reads them again
- **So that** an approval given once is not asked again
- **Value / outcome:** fewer repeated prompts
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-07
- **Context & notes:** F-12 permission-update variants (add, replace and remove rules; set mode; add and remove directories) with destinations, and the entry limit of F-12. Updates with a project or local destination are saved to a per-project file under the app's own directory and read as a settings layer above `.claude/settings.local.json`; Claude Code's files are never written (C001-DEC-009 refinement, C001-NG-07). User-level settings live under the app's own directory (C001-DEC-009). Rules saved by the Rust app are not visible to Claude Code (C001-DEC-009). Own directory: `~/.oxigent` (Q-names-02). Each update acts only on its destination's own layer, so a callback cannot lift a deny rule of the query options or of a project's `.claude` files (C001-REQ-0769, C001-REQ-0770, C001-REQ-0771; Q-permupdate-01).
- **Requirements:** C001-REQ-0757, C001-REQ-0758, C001-REQ-0759, C001-REQ-0760, C001-REQ-0761, C001-REQ-0762, C001-REQ-0763, C001-REQ-0764, C001-REQ-0769, C001-REQ-0770, C001-REQ-0771
- **Traces to:** C001-GOAL-01; F-12; RC-24, RC-29; C001-DEC-009; C001-NG-07

### C001-US-0708 — Know which tool calls were denied
- **As a** P-02 Rust SDK developer
- **I want** each denied tool call reported as an event during the run and listed in the result with the tool, its input and the reason
- **So that** my application can explain why the agent could not act
- **Value / outcome:** transparent refusals
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-07
- **Context & notes:** F-07 permission denials in the result; the `permission_denied` event of RC-03 and F-06.
- **Requirements:** C001-REQ-0716, C001-REQ-0765, C001-REQ-0766
- **Traces to:** C001-GOAL-01; F-06, F-07, F-12; RC-03
