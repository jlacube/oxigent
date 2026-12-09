---
id: "C001-SPEC-SEQ-session-start"
artifact: spec/sequence
change: "CHG-001"
phase: 10-spec
status: draft
---
# Session start: settings, trust, credential, init (realizes C001-TS-0801, C001-TS-0829, C001-TS-0833, C001-TS-0834, C001-TS-0843, C001-TS-02004, C001-TS-02012, C001-TS-01036, C001-TS-1138, C001-TS-1241, C001-TS-1244, C001-TS-1248)

The CLI app selects the `user`, `project` and `local` sources and registers a trust handler
(C001-IF-004). `.claude/settings.json` or `.claude/settings.local.json`, both loaded, holds an
`env` key and the trust record does not hold the folder; a sensitive key in a file whose source is
not selected would not call the handler (C001-IF-001 §9). Only a "trust and remember" answer is
recorded; after a "do not trust" answer the next run asks again (Q-trustno-01). With no terminal
attached the handler answers "do not trust" without asking (Q-trustcli-01, confirmed in Round 8).
New session: the primary working directory is the `cwd` option. A resumed session uses its
recorded directory instead, before settings load ([resume.md](resume.md), C001-IF-001 §10).
The storage directory is resolved before settings load and before any session lookup
(C001-IF-010 §1; C001-SPEC-STATES §5, Resolving). A new session creates nothing in session storage at start: its project
directory, `sessions/`, session lock and transcript, with the `session_start` and `system_prompt`
records, are created at the first turn's setup ([query-tool-permission.md](query-tool-permission.md);
C001-IF-010 §1, §5; Q-transcriptcreate-01).
Trust states: C001-SPEC-STATES §4; session states: §5.

```mermaid
sequenceDiagram
  %% Flow: session start — realizes C001-TS-0801, C001-TS-0829, C001-TS-0833, C001-TS-0834, C001-TS-0843, C001-TS-02004, C001-TS-02012, C001-TS-01036, C001-TS-1138, C001-TS-1241, C001-TS-1244, C001-TS-1248
  participant C001_COMP_015 as CLI app
  participant C001_COMP_014 as SDK facade
  participant C001_COMP_003 as Agent runtime
  participant C001_COMP_006 as Settings and trust
  participant C001_COMP_010 as Credential resolver
  participant C001_COMP_007 as Session store
  participant C001_COMP_009 as Prompt assembler
  participant C001_COMP_016 as Process runner
  C001_COMP_015->>C001_COMP_014: OptionsBuilder::connect()
  C001_COMP_014->>C001_COMP_014: build(): validate options
  alt invalid option
    C001_COMP_014-->>C001_COMP_015: Err(Error::Config), exit code 3
  end
  C001_COMP_014->>C001_COMP_003: open session
  C001_COMP_003->>C001_COMP_007: resolve the storage directory
  alt persisted session, no storage_dir option and no home directory
    C001_COMP_007-->>C001_COMP_003: not resolvable
    C001_COMP_003-->>C001_COMP_015: Err(Error::Storage) ERR-STO-001 cannot use ~/.oxigent, exit code 3
  end
  C001_COMP_003->>C001_COMP_006: load user, shared project, local and saved-permission layers
  C001_COMP_006->>C001_COMP_006: parse strictly, skip invalid entries with warnings
  C001_COMP_006->>C001_COMP_006: trust option? no. trust.json holds the canonical path? no
  C001_COMP_006->>C001_COMP_006: sensitive keys in the loaded project files: env
  C001_COMP_006->>C001_COMP_015: TrustHandler::decide(folder, ["env"])
  C001_COMP_015->>C001_COMP_015: discard typed-ahead input, ask on standard error, folder path and key names escaped
  alt user answers yes
    C001_COMP_015-->>C001_COMP_006: TrustAndRemember
    C001_COMP_006->>C001_COMP_006: add path and trusted_at to trust.json (lock, atomic replace)
    C001_COMP_006-->>C001_COMP_003: effective settings with every honoured key of both files
  else user answers anything else, or no terminal is attached
    C001_COMP_015-->>C001_COMP_006: DoNotTrust
    C001_COMP_006->>C001_COMP_006: write nothing, the next run asks again
    C001_COMP_006-->>C001_COMP_003: effective settings, env of both files withheld, deny and ask rules kept
    C001_COMP_003-->>C001_COMP_015: informational message naming env (no values), printed escaped
  end
  C001_COMP_003->>C001_COMP_010: select credential (options, environment with env overlay, apiKeyHelper), empty values skipped
  alt no source set to a non-empty value
    C001_COMP_010-->>C001_COMP_003: none
    C001_COMP_003-->>C001_COMP_015: Err(Error::MissingCredential), exit code 3
  end
  C001_COMP_010-->>C001_COMP_003: credential and its source
  C001_COMP_003->>C001_COMP_003: base URL: option, else ANTHROPIC_BASE_URL, else default
  alt ANTHROPIC_BASE_URL not an absolute http or https URL
    C001_COMP_003-->>C001_COMP_015: Err(Error::Config) ERR-CFG-016, exit code 3
  end
  C001_COMP_003->>C001_COMP_007: new session ID
  C001_COMP_007-->>C001_COMP_003: session ID, no file created before the first turn's setup
  C001_COMP_003->>C001_COMP_009: build system prompt (preset, environment block) and project context
  opt preset selected, first environment block of the process, macOS or Windows (Linux reads /proc/sys/kernel/osrelease)
    C001_COMP_009->>C001_COMP_016: OS-version lookup, sw_vers -productVersion or cmd /D /C ver (C001-REQ-1113)
    C001_COMP_016->>C001_COMP_016: start in own process group or Job Object, on Windows off the runtime's console
    C001_COMP_016-->>C001_COMP_009: standard output and exit status, process tree gone
    C001_COMP_009->>C001_COMP_009: version, or unknown when the lookup gives none (C001-REQ-1114)
  end
  C001_COMP_009-->>C001_COMP_003: snapshot and context block
  C001_COMP_003-->>C001_COMP_015: init message (session ID, cwd, model, mode, tools, credential source, version)
```
