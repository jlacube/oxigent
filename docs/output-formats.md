# Output formats of the `oxigent` CLI app

The CLI app writes results to standard output in one of three formats, chosen with
`--output-format` (C001-IF-004). Prompts, warnings and errors always go to standard error. The two
JSON formats and the session list each have a published JSON Schema (version 1):

| Format | Standard output | Schema |
|---|---|---|
| `text` (default) | The result text of each turn whose result is not an error, then a newline | — |
| `json` | One line per turn: the turn's result message as one JSON object (C001-REQ-1206) | [`schemas/v1/cli-json-result.schema.json`](../schemas/v1/cli-json-result.schema.json) (C001-IF-005) |
| `jsonl` | Every message of the run, one JSON object per line, in production order (C001-REQ-1207) | [`schemas/v1/cli-jsonl-record.schema.json`](../schemas/v1/cli-jsonl-record.schema.json) (C001-IF-006) |
| `--list-sessions` with `json` or `jsonl` | One record per session, newest first; both formats write the same lines (C001-REQ-1260) | [`schemas/v1/cli-session-list.schema.json`](../schemas/v1/cli-session-list.schema.json) (C001-IF-016) |

- These are the app's own documented formats. They are not compatible with Claude Code's
  `stream-json`, and the app reads no streamed JSON input (C001-CON-09).
- In `jsonl`, each message is serialised as the SDK's message type (C001-IF-003; schema
  [`schemas/v1/message.schema.json`](../schemas/v1/message.schema.json)).
- `--list-sessions` in `text` writes one line per session:
  `<session id>  <modified>  <turns>  <prompt start>` (C001-REQ-1259).

See also [`crates/oxigent-cli/README.md`](../crates/oxigent-cli/README.md) for the CLI's flags,
the resume display and the session line.
