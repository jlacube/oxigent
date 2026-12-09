# Session transcript record format (C001-IF-009)

The authoritative definition is the JSON Schema
[`schemas/v1/transcript-record.schema.json`](../schemas/v1/transcript-record.schema.json)
(format version 1). This page summarises it.

## File

- One transcript per session: `projects/<key>/sessions/<session-id>.jsonl` under the storage
  directory (`~/.oxigent` unless the `storage_dir` option is set; C001-IF-010).
- JSON Lines, UTF-8, one record per line, each line ending with `\n` (C001-REQ-0905).
- The SDK's own format. Claude Code's transcript format is never written (C001-NG-07).

## Records

Every record holds `v` (the format version, 1), `kind`, `ts` (RFC 3339 time) and `session_id`.
The kinds:

| `kind` | Holds |
|---|---|
| `session_start` | The first line of every transcript: the SDK version and the working directory (`cwd`) |
| `system_prompt` | The system prompt the session sends; resume uses the last one (C001-REQ-1105) |
| `message` | One conversation message: `uuid`, `role`, `origin` and `content`; assistant messages also carry `api_message_id`, `model` and `usage` |
| `compaction` | A compaction boundary and its summary; resume keeps the history from the last one onward (C001-REQ-0912) |
| `turn_end` | The end of a turn: its terminal reason, the model, the permission mode and the totals that resume restores (C001-REQ-0913, C001-REQ-0915) |

## Writing and reading rules

- Records are appended only (C001-INV-10). Each is written with one write call and a flush,
  before the next model request or the end of the turn (C001-REQ-0903).
- Readers skip a final line without `\n` (a write cut by a kill or a failed append) and records
  of an unknown kind. Any other invalid line makes the transcript unreadable (ERR-SES-004).
- Before it appends, the session store removes such a cut final line, so it never joins the next
  record.
- A file whose first line is not a complete `session_start` record is not a transcript.

Reading stored sessions without opening them: `oxigent::list_sessions` and
`oxigent::recent_exchanges` (C001-IF-001 §10).
