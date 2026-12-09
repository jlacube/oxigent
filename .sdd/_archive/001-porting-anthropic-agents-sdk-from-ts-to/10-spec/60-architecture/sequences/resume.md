---
id: "C001-SPEC-SEQ-resume"
artifact: spec/sequence
change: "CHG-001"
phase: 10-spec
status: draft
---
# Resume (realizes C001-TS-0916, C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0922, C001-TS-0923, C001-TS-0924)

Resume without fork of a session whose previous process died while a tool ran. The session was
recorded under directory `/a`; the resuming query's `cwd` option is `/b`. The session runs in its
recorded directory `/a`, and its new records go to the transcript where it was found (C001-IF-001
§10, C001-IF-010 §4). An I/O failure on the lock file, other than a held lock, or on the append
of the interrupted result fails the start with `Error::Storage` (C001-IF-010 §1;
Q-resumestorage-01), and so does a storage directory that cannot be resolved, checked before the
lookup. Session states: C001-SPEC-STATES §5; storage rules: C001-IF-010 §4 and §5;
records: C001-IF-009.

```mermaid
sequenceDiagram
  %% Flow: resume — realizes C001-TS-0916, C001-TS-0917, C001-TS-0918, C001-TS-0919, C001-TS-0920, C001-TS-0922, C001-TS-0923, C001-TS-0924
  participant APP as Application
  participant C001_COMP_014 as SDK facade
  participant C001_COMP_003 as Agent runtime
  participant C001_COMP_007 as Session store
  participant C001_COMP_006 as Settings and trust
  participant C001_COMP_005 as Permission engine
  participant C001_COMP_002 as Model client
  APP->>C001_COMP_014: Client::connect(options with cwd /b and resume(id))
  C001_COMP_014->>C001_COMP_003: open session
  C001_COMP_003->>C001_COMP_007: resolve the storage directory, before the lookup
  alt persisted session, no storage_dir option and no home directory
    C001_COMP_007-->>C001_COMP_003: not resolvable
    C001_COMP_003-->>APP: Err(Error::Storage) ERR-STO-001 cannot use ~/.oxigent
  end
  C001_COMP_003->>C001_COMP_007: find(id)
  C001_COMP_007->>C001_COMP_007: parse id as UUID, search every project, project of /b first
  alt not a UUID or no transcript (an unreadable directory holds none)
    C001_COMP_007-->>C001_COMP_003: not found
    C001_COMP_003-->>APP: Err(Error::SessionNotFound)
  end
  C001_COMP_007->>C001_COMP_007: open or create sessions/id.lock in the project of /a, try_lock
  alt lock held by another query or process
    C001_COMP_007-->>C001_COMP_003: in use
    C001_COMP_003-->>APP: Err(Error::SessionInUse)
  else lock file cannot be opened, created or locked for another reason
    C001_COMP_007-->>C001_COMP_003: I/O error naming the lock file
    C001_COMP_003-->>APP: Err(Error::Storage) ERR-STO-001
  end
  C001_COMP_007->>C001_COMP_007: read records, skip a cut last line
  C001_COMP_007-->>C001_COMP_003: history from the last compaction, last system prompt, last turn_end with cwd /a
  C001_COMP_003->>C001_COMP_003: recorded directory /a becomes the primary working directory
  alt /a no longer exists or is not a directory
    C001_COMP_003-->>APP: Err(Error::Config) ERR-CFG-004, option resume
  end
  C001_COMP_003->>C001_COMP_003: cwd option /b differs: warning session.cwd_restored naming /a and /b
  C001_COMP_003->>C001_COMP_006: load settings layers and decide trust for /a
  C001_COMP_006-->>C001_COMP_003: effective settings of /a
  C001_COMP_003->>C001_COMP_003: last response has a tool_use without result
  C001_COMP_003->>C001_COMP_007: append interrupted tool result (not rerun)
  alt append fails
    C001_COMP_007-->>C001_COMP_003: I/O error naming the transcript
    C001_COMP_003->>C001_COMP_007: release the session lock
    C001_COMP_003-->>APP: Err(Error::Storage) ERR-STO-001
  end
  C001_COMP_003->>C001_COMP_005: restore mode unless set by options
  alt recorded bypassPermissions without opt-in
    C001_COMP_005-->>C001_COMP_003: default mode, warning diagnostic
  end
  C001_COMP_003->>C001_COMP_003: restore model and totals, tools, directories and rules from the new options
  C001_COMP_003-->>APP: init message with the same session ID and cwd /a
  APP->>C001_COMP_014: Client::send(prompt)
  C001_COMP_003->>C001_COMP_002: request with restored history and recorded system prompt, whose environment block names /a
  C001_COMP_003->>C001_COMP_007: append the new turn's records to the transcript found in the project of /a
```
