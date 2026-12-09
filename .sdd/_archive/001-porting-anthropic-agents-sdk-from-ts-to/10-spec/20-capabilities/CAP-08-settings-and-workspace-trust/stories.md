---
id: "C001-CAP-08"
artifact: spec/stories
change: "CHG-001"
phase: 10-spec
status: draft
capability: "Settings and workspace trust"
---
# C001-CAP-08 — Settings and workspace trust: user stories

Scope of the capability: [scope.md §1](../../10-context/scope.md#1-in-scope), row C001-CAP-08.
File locations follow C001-DEC-009 and C001-CON-04.

### C001-US-0801 — Choose which settings sources are loaded
- **As a** P-02 Rust SDK developer
- **I want** to state which settings sources (user, project, local) a query loads, including none
- **So that** my embedded agent behaves the same on every machine and for every tenant
- **Value / outcome:** reproducible embedded behaviour
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-08
- **Context & notes:** F-24 is kept (C001-DEC-005). When the developer sets nothing, `query()` loads no settings file; the CLI app loads the user, project and local sources with the saved-permission layer (Q-settingsdefault-01; the TypeScript SDK loads all three, ideation OQ-5). Settings sources also decide CLAUDE.md loading (F-25, C001-US-1103). No managed-policy tier and no Claude Code user-level file is read in CHG-001 (Q-policyfiles-01).
- **Requirements:** C001-REQ-0801, C001-REQ-0802, C001-REQ-0803, C001-REQ-0804, C001-REQ-0805, C001-REQ-0806, C001-REQ-0807, C001-REQ-0808, C001-REQ-0809
- **Traces to:** C001-GOAL-01, C001-GOAL-03; F-24; RC-29; C001-DEC-005, C001-DEC-009

### C001-US-0802 — Use a project's existing Claude Code settings files
- **As a** P-03 CLI app user
- **I want** the runtime to read my project's `.claude/settings.json` and `.claude/settings.local.json` and merge them with the other layers in a documented precedence
- **So that** my existing project setup works without changes
- **Value / outcome:** zero-migration adoption for repositories set up for Claude Code
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-08
- **Context & notes:** C001-DEC-009 (read project files, never write them, C001-NG-07). Precedence and merge rules of RC-29 (local over shared project over user; list keys such as permission rules merge; keys that never apply from a repository file). The app's saved-permissions file is a layer above `.claude/settings.local.json` (C001-DEC-009, C001-US-0707). Project files are read from the working directory with no parent fallback (F-09, F-24). Invalid entries are skipped with a warning (RC-29) through the diagnostics channel (C001-US-0111). Keys of later features are ignored; requirements list the honoured keys.
- **Requirements:** C001-REQ-0804, C001-REQ-0805, C001-REQ-0806, C001-REQ-0810, C001-REQ-0811, C001-REQ-0812, C001-REQ-0813, C001-REQ-0814, C001-REQ-0815, C001-REQ-0816, C001-REQ-0817, C001-REQ-0818, C001-REQ-0819
- **Traces to:** C001-GOAL-03; F-24; RC-29; C001-DEC-009; C001-NG-07

### C001-US-0803 — Keep my user-level settings in the app's own directory
- **As a** P-03 CLI app user
- **I want** my personal settings (default model, permission rules, environment) kept in a user-level file under the app's own directory, in a documented format
- **So that** my preferences apply to every project without touching Claude Code's files
- **Value / outcome:** personal defaults across projects
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-08
- **Context & notes:** C001-DEC-009 (user-level settings under the app's own directory, own documented format). Own directory: `~/.oxigent` (Q-names-02). Claude Code's user-level files are not read (Q-policyfiles-01).
- **Requirements:** C001-REQ-0803, C001-REQ-0807, C001-REQ-0810, C001-REQ-0828
- **Traces to:** C001-GOAL-03; F-24; RC-29; C001-DEC-009

### C001-US-0804 — Pass settings programmatically
- **As a** P-02 Rust SDK developer
- **I want** to pass settings as a value in the query options, applied as their own layer above the file sources
- **So that** my application configures the runtime without writing files
- **Value / outcome:** file-free configuration for services
- **Priority:** Should · **Size hint:** S · **Capability:** C001-CAP-08
- **Context & notes:** F-24 `settings` option (the flag-settings layer: overrides scalar file values, adds permission rules to file rules). Invalid settings input fails with a typed error (F-24, C001-US-0109). There is no managed-policy tier in CHG-001 (Q-policyfiles-01); the TypeScript `managedSettings` option is later.
- **Requirements:** C001-REQ-0812, C001-REQ-0820, C001-REQ-0821
- **Traces to:** C001-GOAL-01; F-24; RC-29

### C001-US-0805 — Trust a folder before its project settings can widen permissions
- **As a** P-03 CLI app user
- **I want** deny and ask rules from a repository's `.claude/settings.json` and `.claude/settings.local.json` to apply at once, and their allow rules, default permission mode, additional directories, `env` and `apiKeyHelper` to apply only after I have trusted that folder once
- **So that** a settings file someone else committed cannot approve network calls, run a script or redirect my API key without my consent
- **Value / outcome:** safe use of cloned repositories
- **Priority:** Must · **Size hint:** M · **Capability:** C001-CAP-08
- **Context & notes:** C001-DEC-009 refinement (Q-trust-01); the trust record is kept under the app's own directory `~/.oxigent` (Q-names-02) and holds trusted folders only (Q-trustno-01). A repository can commit `.claude/settings.local.json` too, so the same trust step governs it (Q-trustlocal-01, questions-log Round 7). An allow rule from an untrusted file is not user configuration under the constitution's user-initiated rule (C001-CON-05, C001-DEC-006). The CLI app asks the trust question (C001-US-1205); the SDK side is C001-US-0806.
- **Requirements:** C001-REQ-0822, C001-REQ-0823, C001-REQ-0824, C001-REQ-0825, C001-REQ-0826, C001-REQ-0827, C001-REQ-0828
- **Traces to:** C001-GOAL-03; F-12, F-24; RC-29; C001-DEC-006, C001-DEC-009; C001-CON-05

### C001-US-0806 — Decide workspace trust from my application
- **As a** P-02 Rust SDK developer
- **I want** to supply the trust decision for a folder through the SDK and to learn when sensitive project settings were withheld because the folder is not trusted
- **So that** my application asks its own users or applies its own policy instead of a terminal prompt
- **Value / outcome:** workspace trust for embedded and headless agents
- **Priority:** Must · **Size hint:** S · **Capability:** C001-CAP-08
- **Context & notes:** C001-DEC-009 (trust step in CHG-001, record under the app's own directory). Withheld keys are reported through diagnostics (C001-US-0111) or an informational message (F-06, informational subtype). Interface shape: C001-IF-001 §9.
- **Requirements:** C001-REQ-0829, C001-REQ-0830, C001-REQ-0831, C001-REQ-0832, C001-REQ-0833
- **Traces to:** C001-GOAL-01; F-06, F-24; RC-29; C001-DEC-009

### C001-US-0807 — Pick up settings changes during a session
- **As a** P-03 CLI app user
- **I want** changes I make to a settings file while a session runs to take effect in that session
- **So that** I can adjust rules without restarting a long conversation
- **Value / outcome:** parity with Claude Code's settings reload
- **Priority:** Could · **Size hint:** S · **Capability:** C001-CAP-08
- **Context & notes:** RC-29 (files are watched and reloaded during a session). Trust rules of C001-US-0805 apply to reloaded content. A reload applies permission rules and directories, and the proxy variables of `env` to the proxy rules only (Q-proxyreload-01, 10-spec questions-log Round 13).
- **Requirements:** C001-REQ-0834, C001-REQ-0835, C001-REQ-0836
- **Traces to:** C001-GOAL-03; F-24; RC-29
