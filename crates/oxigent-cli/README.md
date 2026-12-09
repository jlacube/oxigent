# oxigent-cli

Command-line app built on the oxigent agent SDK. It builds the `oxigent` binary.

**Stability:** the crate exposes no library API. The `oxigent` binary's command-line interface
is specified in C001-IF-004. Only the `oxigent` facade and `oxigent-protocol` carry a
semantic-versioning promise for their Rust API.

## Output formats and schemas

`--output-format text|json|jsonl` chooses what standard output carries; prompts, warnings and
errors always go to standard error. The JSON formats have published schemas:

- `json`: one result record per turn,
  [`schemas/v1/cli-json-result.schema.json`](../../schemas/v1/cli-json-result.schema.json)
  (C001-IF-005);
- `jsonl`: every message of the run, one per line,
  [`schemas/v1/cli-jsonl-record.schema.json`](../../schemas/v1/cli-jsonl-record.schema.json)
  (C001-IF-006);
- `--list-sessions` in `json` or `jsonl`: one record per session,
  [`schemas/v1/cli-session-list.schema.json`](../../schemas/v1/cli-session-list.schema.json)
  (C001-IF-016).

Details: [`docs/output-formats.md`](../../docs/output-formats.md).

## Sessions

- **`--list-sessions`** lists the sessions of the working directory (the `-C` directory, else the
  current one), newest first, and exits. It reads only: no credential is needed, no session is
  opened and no model request is sent. In `text`, each line is
  `<session id>  <modified>  <turns>  <prompt start>`: the modification time in UTC
  (`YYYY-MM-DDTHH:MM:SSZ`), `1 turn` or `<n> turns`, and the first 50 characters of the first
  prompt with `...` when cut. In `json` and `jsonl`, one record per session (schema above). It
  cannot be combined with a prompt, `--continue`, `--resume` or `--interactive`.
- **Resume display.** With `--continue` or `--resume <SESSION_ID>`, the `text` format and a
  terminal on standard input and standard error, the app first writes `resumed session <id>` and
  the last 3 exchanges of the session to standard error (`  user: `, `  tool: `, `  model: `
  lines), then runs the new turn or waits for input.
- **Session line.** When a line-based conversation ends (`exit`, end of input or Ctrl+C at the
  input prompt, a termination signal, or an SDK error after the start), its last line on standard
  error is `session <id>`, the ID that `--resume` opens. It is written for a continued or resumed
  session, and for a new session whose transcript can be read back. A single-turn run and a
  listing write none.

Licensed under either of MIT or Apache-2.0, at your option.
