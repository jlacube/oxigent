---
id: "C001-SPEC-SEQ-cli-resume-display-exit"
artifact: spec/sequence
change: "CHG-001"
phase: 10-spec
status: draft
---
# CLI line-based conversation: resume display and session line (realizes the scenarios in the list below)

`oxigent --resume <id>` (or `--continue`) with a terminal attached, text format, then a
line-based conversation that the user ends. The session start itself is the Resume flow
([resume.md](resume.md)). Display layout: C001-IF-004 "Resume display" (C001-REQ-1254 to
C001-REQ-1257, C001-REQ-1270); session line: C001-IF-004 "Session line" (C001-REQ-1268,
C001-REQ-1269); exchange rules: C001-IF-010 §4 "Exchanges"; SDK function `recent_exchanges`:
C001-IF-001 §10 (C001-REQ-0935 to C001-REQ-0944), the same for any application. The session-line
part applies to every line-based conversation: the line is written when the session was continued
or resumed, or is a new session for which `recent_exchanges(&options, &id, 0)` succeeds
(Q-cliexitid-02, "Leave it out", Round 51; Q-cliexitid-03, "Follow exactly", Round 52). The ends
are `exit`, end of input and Ctrl+C at the input prompt (exit 0), a termination signal (exit 143),
and an SDK error after `Client::connect` has succeeded (exit 3). The display part applies only to `-c` and `-r`
with a terminal attached (standard input and standard error both) in the `text` format
(Q-clireplay-01, Q-cliexitid-01, Round 48 of the 10-spec questions log; prompts and replies in
full, Q-clireplay-02, Round 50).

Scenarios realized:

- CLI app (C001-CAP-12): C001-TS-1229, C001-TS-1265, C001-TS-1267, C001-TS-1281, C001-TS-1330,
  C001-TS-1338, C001-TS-1339, C001-TS-1343, C001-TS-1344, C001-TS-1345, C001-TS-1346,
  C001-TS-1347, C001-TS-1348, C001-TS-1349, C001-TS-1350, C001-TS-1351, C001-TS-1352,
  C001-TS-1353, C001-TS-1354, C001-TS-1355 (resume display); C001-TS-1372, C001-TS-1373,
  C001-TS-1374, C001-TS-1375, C001-TS-1376, C001-TS-1377, C001-TS-1379, C001-TS-1381,
  C001-TS-1383 (session line).
- SDK `recent_exchanges` (C001-CAP-09): C001-TS-0958, C001-TS-0959, C001-TS-0960, C001-TS-0961,
  C001-TS-0962, C001-TS-0963, C001-TS-0964, C001-TS-0965, C001-TS-0966, C001-TS-0967,
  C001-TS-0968, C001-TS-0969, C001-TS-0970, C001-TS-0971, C001-TS-0972, C001-TS-0973,
  C001-TS-0974, C001-TS-0975, C001-TS-0976, C001-TS-0977.

```mermaid
sequenceDiagram
  %% Flow: CLI line-based conversation: resume display and session line — realizes C001-TS-1229, C001-TS-1265, C001-TS-1267, C001-TS-1281, C001-TS-1330, C001-TS-1338, C001-TS-1339, C001-TS-1343 to C001-TS-1355, C001-TS-1372 to C001-TS-1377, C001-TS-1379, C001-TS-1381, C001-TS-1383, C001-TS-0958 to C001-TS-0977
  participant USER as Terminal user
  participant C001_COMP_015 as CLI app
  participant C001_COMP_014 as SDK facade
  participant C001_COMP_007 as Session store
  USER->>C001_COMP_015: oxigent --resume id (stdin and stderr terminals, -o text)
  C001_COMP_015->>C001_COMP_014: Client::connect(options with resume(id))
  Note over C001_COMP_014,C001_COMP_007: Resume flow: lookup, lock, records, warnings, trust prompt
  alt start fails (no session, in use, storage)
    C001_COMP_014-->>C001_COMP_015: Err(error)
    C001_COMP_015-->>USER: error: ... (code), exit 3, no display and no session line
  end
  C001_COMP_014-->>C001_COMP_015: Ok(client, stream), init message
  C001_COMP_015->>C001_COMP_014: recent_exchanges(&options, &client.session_id(), 3)
  C001_COMP_014->>C001_COMP_007: find transcript as a resume does, read records, no lock file opened
  C001_COMP_007-->>C001_COMP_014: last 3 exchanges (one per prompt record), oldest first
  alt read fails
    C001_COMP_014-->>C001_COMP_015: Err(error)
    C001_COMP_015-->>USER: stderr: resumed session id, then warning: cannot show the last exchanges: ... (ERR-CLI-010)
  else read succeeds
    C001_COMP_014-->>C001_COMP_015: Ok(exchanges)
    C001_COMP_015-->>USER: stderr: resumed session id
    loop each exchange, oldest first
      C001_COMP_015-->>USER: stderr: "  user: " lines in full, "  tool: name input" lines (input cut to 80), "  model: " lines in full, all escaped
    end
  end
  loop turns of the conversation
    USER->>C001_COMP_015: line at the input prompt
    C001_COMP_015->>C001_COMP_014: Client::send(line), result, text on stdout
  end
  alt exit, end of input or Ctrl+C at the input prompt
    USER->>C001_COMP_015: exit / Ctrl+D / Ctrl+C
    C001_COMP_015->>C001_COMP_014: Client::close()
  else termination signal (SIGTERM, Ctrl+Break) at any moment
    USER->>C001_COMP_015: SIGTERM
    C001_COMP_015->>C001_COMP_014: cancel the running query
  else SDK error after Client::connect has succeeded (C001-TS-1383)
    C001_COMP_014-->>C001_COMP_015: Err(error)
    C001_COMP_015-->>USER: stderr: error: ... (code), before any session line
  end
  alt continued or resumed session (-c, -r), as in this flow
    Note over C001_COMP_015: no check, the lookup found a transcript
  else new session (no -c, no -r)
    C001_COMP_015->>C001_COMP_014: recent_exchanges(&options, &client.session_id(), 0)
    C001_COMP_014->>C001_COMP_007: find and read the transcript, no lock file opened, create nothing
    C001_COMP_014-->>C001_COMP_015: Ok(empty list) or Err(error)
  end
  opt standard output received a control character and stderr is a terminal
    C001_COMP_015-->>USER: stderr: restore sequence
  end
  opt continued or resumed, or a new session for which recent_exchanges(&options, &id, 0) succeeded
    C001_COMP_015-->>USER: stderr: session id (last line)
  end
  Note over USER,C001_COMP_015: a new session whose check fails writes no session line, for example no message sent (C001-TS-1379) or every turn ended before its setup created the transcript (C001-TS-1381)
  C001_COMP_015-->>USER: exit 0, 143 after a termination signal, or 3 after an SDK error
```
