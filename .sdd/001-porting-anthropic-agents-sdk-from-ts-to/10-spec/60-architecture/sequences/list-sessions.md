---
id: "C001-SPEC-SEQ-list-sessions"
artifact: spec/sequence
change: "CHG-001"
phase: 10-spec
status: draft
---
# List sessions (CLI) (realizes the scenarios in the list below)

`oxigent --list-sessions` in directory `/a`, text format. No session is opened: no credential,
settings, trust, lock or model request (C001-IF-004 "Session list"). Listing rules: C001-IF-010 §4
"Listing"; SDK function: C001-IF-001 §10; JSON record: C001-IF-016 (Q-clilist-01, Round 48 of the
10-spec questions log). The SDK part, from `list_sessions` on, is the same for any application
(C001-REQ-0931 to C001-REQ-0934, C001-REQ-0940 to C001-REQ-0944).

Scenarios realized:

- CLI app (C001-CAP-12): C001-TS-1336, C001-TS-1337, C001-TS-1340, C001-TS-1341, C001-TS-1342,
  C001-TS-1356, C001-TS-1357, C001-TS-1358, C001-TS-1359, C001-TS-1360, C001-TS-1361,
  C001-TS-1362, C001-TS-1363, C001-TS-1364, C001-TS-1365, C001-TS-1366, C001-TS-1367,
  C001-TS-1368, C001-TS-1369, C001-TS-1370, C001-TS-1371, C001-TS-1378, C001-TS-1380,
  C001-TS-1382.
- SDK `list_sessions` (C001-CAP-09): C001-TS-0949, C001-TS-0950, C001-TS-0951, C001-TS-0952,
  C001-TS-0953, C001-TS-0954, C001-TS-0955, C001-TS-0956, C001-TS-0957, C001-TS-0961,
  C001-TS-0962, C001-TS-0963, C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973,
  C001-TS-0974, C001-TS-0975, C001-TS-0977.

Exit statuses (C001-REQ-1267): a `-C` path that does not exist or is not a directory is the usage
error of a run, exit 2 (C001-TS-1370, as C001-TS-1264); without `-C`, a current directory that no
longer exists is ERR-CFG-004, exit 3 (C001-TS-1380), with option `cwd` and the path `.` when
`build()` cannot read it (C001-IF-001 §3, C001-IF-004 "Session list" item 4); a storage directory that cannot be resolved
is ERR-STO-001, exit 3 (C001-TS-1371).

```mermaid
sequenceDiagram
  %% Flow: List sessions (CLI) — realizes C001-TS-1336, C001-TS-1337, C001-TS-1340, C001-TS-1341, C001-TS-1342, C001-TS-1356 to C001-TS-1371, C001-TS-1378, C001-TS-1380, C001-TS-1382, C001-TS-0949 to C001-TS-0957, C001-TS-0961 to C001-TS-0963, C001-TS-0970 to C001-TS-0975, C001-TS-0977
  participant USER as Terminal user or script
  participant C001_COMP_015 as CLI app
  participant C001_COMP_014 as SDK facade
  participant C001_COMP_007 as Session store
  USER->>C001_COMP_015: oxigent --list-sessions [-C /a] [-o text|json|jsonl]
  C001_COMP_015->>C001_COMP_015: usage checks, conflicts with PROMPT, -c, -r, -i first, then flag values and the -C path
  alt PROMPT, --continue, --resume or --interactive given
    C001_COMP_015-->>USER: error: the argument '--list-sessions' cannot be used with '...' (ERR-CLI-001), exit 2
  else an invalid flag value, or -C /a missing or not a directory
    C001_COMP_015-->>USER: error: invalid value '...' for '...' (ERR-CLI-001), nothing on stdout, exit 2
  end
  C001_COMP_015->>C001_COMP_014: Options::builder().cwd(/a when -C is given).diagnostics(sink).build()
  alt no -C and the current directory no longer exists
    C001_COMP_014-->>C001_COMP_015: Err(Error::Config) ERR-CFG-004, option cwd, path . when the directory cannot be read
    C001_COMP_015-->>USER: error: cwd: . does not exist or is not a directory (ERR-CFG-004), nothing on stdout, exit 3
  end
  C001_COMP_015->>C001_COMP_014: list_sessions(&options)
  C001_COMP_014->>C001_COMP_007: list(cwd, storage_dir, sink)
  C001_COMP_007->>C001_COMP_007: resolve the storage directory, create nothing
  alt no storage_dir option and no home directory
    C001_COMP_007-->>C001_COMP_014: not resolvable
    C001_COMP_014-->>C001_COMP_015: Err(Error::Storage) ERR-STO-001
    C001_COMP_015-->>USER: error: cannot use ~/.oxigent: no home directory (ERR-STO-001), exit 3
  end
  alt working directory gone since build()
    C001_COMP_014-->>C001_COMP_015: Err(Error::Config) ERR-CFG-004, option cwd
    C001_COMP_015-->>USER: error: ... (ERR-CFG-004), nothing on stdout, exit 3
  end
  C001_COMP_007->>C001_COMP_007: project key of the canonical working directory, transcripts of sessions/ by the first-line rule, no lock file opened, so no lock taken or tested (C001-TS-1382, C001-TS-0977)
  loop each transcript
    C001_COMP_007->>C001_COMP_007: read records (cut last line and unknown kinds skipped), count exchanges, take the first prompt
    alt invalid line or read failure
      C001_COMP_007-->>C001_COMP_015: diagnostic session.transcript_unreadable (ERR-DIAG-016), transcript left out
      C001_COMP_015-->>USER: stderr: warning: transcript path is unreadable, left out of the list: reason
    end
  end
  C001_COMP_007->>C001_COMP_007: order by modification time, newest first, ties larger file name first
  C001_COMP_007-->>C001_COMP_014: entries
  C001_COMP_014-->>C001_COMP_015: Ok(Vec of SessionSummary)
  loop each entry
    C001_COMP_015->>C001_COMP_015: prompt start: white space trimmed and runs reduced to one space, first 50 characters, ... when longer, then escaped (text) or JSON-escaped only in a C001-IF-016 record
    C001_COMP_015-->>USER: stdout: id  modified  n turns  prompt start
  end
  C001_COMP_015-->>USER: exit 0 (no line when the directory has no session)
```
