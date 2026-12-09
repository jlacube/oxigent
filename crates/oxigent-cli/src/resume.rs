//! The resume display (C001-T-143; C001-IF-004 "Resume display", C001-REQ-1254 to C001-REQ-1257,
//! C001-REQ-1270): after a continue or a resume, at a terminal in the `text` format, standard
//! error gets `resumed session <id>` and the session's last three exchanges before the first new
//! turn.
//!
//! The display reads `oxigent::recent_exchanges(&options, &id, 3)`. Per exchange, oldest first:
//! each prompt line as `  user: <line>`, each tool call as `  tool: <name> <input>` (compact JSON,
//! keys sorted at every depth, cut to 80 Unicode scalar values with `...`), each reply line as
//! `  model: <line>`. Prompts and replies are split at line feeds (a carriage return right before
//! one is dropped) and written whole; every value is escaped after the split and the cut. When the
//! exchanges cannot be read, the first line is followed by `warning: cannot show the last
//! exchanges: <Display text> (<code>)` (ERR-CLI-010), and the run goes on.

use std::io::Write;

use oxigent::{Exchange, Options, SessionId};

use crate::escape::StderrText;

/// The number of exchanges shown.
const SHOWN: usize = 3;

/// The cut of a tool input, in Unicode scalar values.
const CUT: usize = 80;

/// Whether a run shows the display: `-c` or `-r`, the `text` format, and a terminal attached
/// (standard input and standard error both terminals).
pub(crate) fn wanted(
    continue_or_resume: bool,
    text_format: bool,
    stdin_terminal: bool,
    stderr_terminal: bool,
) -> bool {
    continue_or_resume && text_format && stdin_terminal && stderr_terminal
}

/// Writes the display of session `id` to `err`.
pub(crate) async fn display(options: &Options, id: &SessionId, err: &mut impl Write) {
    let mut text = StderrText::fixed("resumed session ");
    text.push_value(&id.to_string());
    text.push_fixed("\n");
    match oxigent::recent_exchanges(options, id, SHOWN).await {
        Ok(exchanges) => {
            for exchange in &exchanges {
                push_exchange(&mut text, exchange);
            }
        }
        Err(error) => {
            text.push_fixed("warning: cannot show the last exchanges: ");
            text.push_value(&error.to_string());
            text.push_fixed(" (");
            text.push_fixed(error.code());
            text.push_fixed(")\n");
        }
    }
    crate::write_err_to(err, &text);
}

/// The lines of one exchange: prompt, tool calls, reply.
fn push_exchange(text: &mut StderrText, exchange: &Exchange) {
    push_lines(text, "  user: ", &exchange.prompt);
    for call in &exchange.tool_calls {
        text.push_fixed("  tool: ");
        text.push_value(&call.name);
        text.push_fixed(" ");
        text.push_value(&cut(&sorted_json(&call.input)));
        text.push_fixed("\n");
    }
    if let Some(reply) = &exchange.reply {
        push_lines(text, "  model: ", reply);
    }
}

/// `value` split at line feeds (a carriage return right before one dropped), each line after
/// `prefix`; an empty line is the prefix alone. The escape comes after the split.
fn push_lines(text: &mut StderrText, prefix: &'static str, value: &str) {
    let parts: Vec<&str> = value.split('\n').collect();
    let last = parts.len() - 1;
    for (i, part) in parts.into_iter().enumerate() {
        let line = if i < last {
            part.strip_suffix('\r').unwrap_or(part)
        } else {
            part
        };
        text.push_fixed(prefix);
        text.push_value(line);
        text.push_fixed("\n");
    }
}

/// The first 80 Unicode scalar values of `input`, followed by `...` when it was longer.
fn cut(input: &str) -> String {
    let mut chars = input.chars();
    let head: String = chars.by_ref().take(CUT).collect();
    if chars.next().is_some() {
        format!("{head}...")
    } else {
        head
    }
}

/// Compact JSON with the keys of every object, at every depth, in ascending order of their
/// Unicode scalar values, whatever the features of serde_json (critic CR-139). Strings and
/// numbers are written by serde_json, which escapes U+0000 to U+001F.
fn sorted_json(value: &serde_json::Value) -> String {
    let mut out = String::new();
    write_sorted(value, &mut out);
    out
}

fn write_sorted(value: &serde_json::Value, out: &mut String) {
    match value {
        serde_json::Value::Object(map) => {
            // `str` order is byte order, which is scalar-value order for UTF-8.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, key) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::Value::String(key.clone()).to_string());
                out.push(':');
                write_sorted(&map[key], out);
            }
            out.push('}');
        }
        serde_json::Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_sorted(item, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::*;

    /// The transcript helper of the capture tests (C001-T-143): the CLI crate cannot use
    /// `oxigent-it` or `oxigent-core` (C001-NFR-013), so it writes C001-IF-009 lines itself, into
    /// a project directory of the storage directory; `recent_exchanges` searches every project for
    /// an ID (C001-IF-010 §4). C001-T-144 reuses it.
    pub(crate) struct Store {
        pub root: PathBuf,
        pub storage: PathBuf,
        pub repo: PathBuf,
    }

    impl Store {
        pub fn new() -> Self {
            let root =
                std::env::temp_dir().join(format!("oxigent-capture-{}", SessionId::new_random()));
            let (storage, repo) = (root.join(".oxigent"), root.join("repo"));
            std::fs::create_dir_all(&repo).unwrap();
            Self {
                root,
                storage,
                repo,
            }
        }

        /// The options of the app's own builder for `<home>/repo`, plus the storage directory.
        pub fn options(&self) -> Options {
            let args = crate::args::CliArgs::default();
            crate::run::builder(&args, &crate::run::AppEnv::default())
                .cwd(&self.repo)
                .storage_dir(&self.storage)
                .build()
                .unwrap()
        }

        /// Writes session `id` whose records after `session_start` are the raw JSON `lines`.
        pub fn write_lines(&self, id: SessionId, lines: &[String]) -> PathBuf {
            let sessions = self
                .storage
                .join("projects")
                .join("capture")
                .join("sessions");
            std::fs::create_dir_all(&sessions).unwrap();
            let mut text = format!(
                "{}\n",
                record(
                    "session_start",
                    id,
                    json!({"oxigent_version": "0.1.0", "cwd": "/repo"})
                )
            );
            for line in lines {
                text.push_str(line);
                text.push('\n');
            }
            let path = sessions.join(format!("{id}.jsonl"));
            std::fs::write(&path, text).unwrap();
            path
        }

        /// Writes session `id` with the records `body`.
        pub fn write(&self, id: SessionId, body: &[Value]) -> PathBuf {
            let lines: Vec<String> = body.iter().map(Value::to_string).collect();
            self.write_lines(id, &lines)
        }
    }

    impl Drop for Store {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    pub(crate) fn record(kind: &str, id: SessionId, fields: Value) -> Value {
        let mut r = json!({"v": 1, "kind": kind, "ts": "2026-12-03T10:00:00Z", "session_id": id.to_string()});
        for (k, v) in fields.as_object().unwrap() {
            r[k] = v.clone();
        }
        r
    }

    pub(crate) fn message(id: SessionId, role: &str, origin: &str, content: Value) -> Value {
        let mut fields = json!({"uuid": SessionId::new_random().to_string(), "role": role,
            "origin": origin, "content": content});
        if role == "assistant" {
            fields["api_message_id"] = json!("msg_capture");
            fields["model"] = json!("claude-opus-5-5");
            fields["usage"] = json!({"input_tokens": 1, "output_tokens": 1});
        }
        record("message", id, fields)
    }

    fn text(t: &str) -> Value {
        json!({"type": "text", "text": t})
    }

    fn tool(name: &str, input: Value) -> Value {
        json!({"type": "tool_use", "id": "toolu_1", "name": name, "input": input})
    }

    pub(crate) fn prompt(id: SessionId, t: &str) -> Value {
        message(id, "user", "prompt", json!([text(t)]))
    }

    pub(crate) fn reply(id: SessionId, t: &str) -> Value {
        message(id, "assistant", "response", json!([text(t)]))
    }

    pub(crate) fn exchanges(id: SessionId, n: usize) -> Vec<Value> {
        (1..=n)
            .flat_map(|k| [prompt(id, &format!("P{k}")), reply(id, &format!("R{k}"))])
            .collect()
    }

    /// The display of the session written by `write`, as captured bytes.
    fn capture(write: impl FnOnce(&Store, SessionId)) -> (SessionId, String) {
        let store = Store::new();
        let id = SessionId::new_random();
        write(&store, id);
        let options = store.options();
        let mut err = Vec::new();
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(display(&options, &id, &mut err));
        (id, String::from_utf8(err).unwrap())
    }

    fn holds_raw_control(text: &str) -> bool {
        text.chars()
            .any(|c| c != '\n' && crate::escape::is_escaped_char(c))
    }

    // C001-TS-1339: the capture escapes transcript values.

    fn one_exchange(
        id: SessionId,
        prompt_text: &str,
        command: Option<&str>,
        reply_text: &str,
    ) -> Vec<Value> {
        let mut body = vec![prompt(id, prompt_text)];
        if let Some(command) = command {
            body.push(message(
                id,
                "assistant",
                "response",
                json!([tool("Bash", json!({"command": command}))]),
            ));
            body.push(message(id, "user", "tool_results", json!([text("result")])));
        }
        body.push(reply(id, reply_text));
        body
    }

    #[test]
    fn capture_ts_1339_escapes_transcript_values() {
        let rows: [(&str, &str, Option<&str>, &str, &str); 5] = [
            (
                "ESC and BEL in a prompt",
                "look\u{1b}]0;x\u{7}up",
                None,
                "R",
                "  user: look\\u{1b}]0;x\\u{7}up",
            ),
            (
                "a carriage return in a reply",
                "P",
                None,
                "x\ry",
                "  model: x\\u{d}y",
            ),
            (
                "U+202E in a reply",
                "P",
                None,
                "done\u{202e}txt",
                "  model: done\\u{202e}txt",
            ),
            (
                "U+009B in a tool input",
                "P",
                Some("echo\u{9b}x"),
                "R",
                "  tool: Bash {\"command\":\"echo\\u{9b}x\"}",
            ),
            (
                "ESC in a tool input",
                "P",
                Some("a\u{1b}b"),
                "R",
                "  tool: Bash {\"command\":\"a\\u001bb\"}",
            ),
        ];
        for (value, p, command, r, line) in rows {
            let (_, out) = capture(|s, id| {
                s.write(id, &one_exchange(id, p, command, r));
            });
            assert!(out.lines().any(|l| l == line), "{value}: {out:?}");
            assert!(!holds_raw_control(&out), "{value}: {out:?}");
        }
    }

    // C001-TS-1351: exact bytes, nine rows.

    #[test]
    fn capture_ts_1351_row_1_line_feeds() {
        let (id, out) = capture(|s, id| {
            s.write(
                id,
                &[
                    prompt(id, "line A\r\nline B\n\nline D"),
                    reply(id, "one\r\ntwo"),
                ],
            );
        });
        assert_eq!(
            out,
            format!(
                "resumed session {id}\n  user: line A\n  user: line B\n  user: \n  user: line D\n  model: one\n  model: two\n"
            )
        );
    }

    fn exchanges_display(id: SessionId, ks: &[usize]) -> String {
        let mut text = format!("resumed session {id}\n");
        for k in ks {
            text.push_str(&format!("  user: P{k}\n  model: R{k}\n"));
        }
        text
    }

    fn rows_by_count(n: usize, ks: &[usize]) {
        let (id, out) = capture(|s, id| {
            s.write(id, &exchanges(id, n));
        });
        assert_eq!(out, exchanges_display(id, ks), "{n} exchanges");
    }

    #[test]
    fn capture_ts_1351_row_2_zero_exchanges() {
        rows_by_count(0, &[]);
    }

    #[test]
    fn capture_ts_1351_row_3_one_exchange() {
        rows_by_count(1, &[1]);
    }

    #[test]
    fn capture_ts_1351_row_4_two_exchanges() {
        rows_by_count(2, &[1, 2]);
    }

    #[test]
    fn capture_ts_1351_row_5_three_exchanges() {
        rows_by_count(3, &[1, 2, 3]);
    }

    #[test]
    fn capture_ts_1351_row_6_four_exchanges() {
        rows_by_count(4, &[2, 3, 4]);
    }

    #[test]
    fn capture_ts_1351_row_7_five_exchanges() {
        rows_by_count(5, &[3, 4, 5]);
    }

    /// The one exchange of the Given of C001-TS-1349.
    pub(crate) fn ts_1349(id: SessionId) -> Vec<Value> {
        vec![
            prompt(id, "Read notes"),
            message(
                id,
                "assistant",
                "response",
                json!([tool("Read", json!({"file_path": "notes.txt"}))]),
            ),
            message(id, "user", "tool_results", json!([text("buy milk")])),
            message(
                id,
                "assistant",
                "response",
                json!([
                    tool("Bash", json!({"command": "wc -l notes.txt"})),
                    tool("Grep", json!({"pattern": "milk"}))
                ]),
            ),
            message(
                id,
                "user",
                "tool_results",
                json!([text("1 notes.txt"), text("notes.txt")]),
            ),
            reply(id, "Done."),
        ]
    }

    /// The two exchanges of the Given of C001-TS-1350.
    pub(crate) fn ts_1350(id: SessionId) -> Vec<Value> {
        vec![
            prompt(id, "Run it"),
            message(
                id,
                "assistant",
                "response",
                json!([
                    text("Let me check."),
                    tool("Read", json!({"file_path": "a.txt"}))
                ]),
            ),
            message(id, "user", "tool_results", json!([text("a")])),
            message(
                id,
                "assistant",
                "response",
                json!([tool("Bash", json!({"command": "sleep 60"}))]),
            ),
            message(
                id,
                "user",
                "interrupted",
                json!([text("The tool call was interrupted and did not complete.")]),
            ),
            prompt(id, "Next"),
            message(id, "user", "context", json!([text("CONTEXT-TEXT")])),
            reply(id, "Fine."),
        ]
    }

    #[test]
    fn capture_ts_1351_row_8_tool_calls() {
        let (id, out) = capture(|s, id| {
            s.write(id, &ts_1349(id));
        });
        assert_eq!(
            out,
            format!(
                "resumed session {id}\n  user: Read notes\n  tool: Read {{\"file_path\":\"notes.txt\"}}\n  tool: Bash {{\"command\":\"wc -l notes.txt\"}}\n  tool: Grep {{\"pattern\":\"milk\"}}\n  model: Done.\n"
            )
        );
    }

    #[test]
    fn capture_ts_1351_row_9_no_reply_text() {
        let (id, out) = capture(|s, id| {
            s.write(id, &ts_1350(id));
        });
        assert_eq!(
            out,
            format!(
                "resumed session {id}\n  user: Run it\n  tool: Read {{\"file_path\":\"a.txt\"}}\n  tool: Bash {{\"command\":\"sleep 60\"}}\n  user: Next\n  model: Fine.\n"
            )
        );
    }

    // C001-TS-1352: a long prompt and a long reply, whole.

    #[test]
    fn capture_ts_1352_long_texts_are_whole() {
        let lines: Vec<String> = (1..=250)
            .map(|k| format!("{:x<40}", format!("line {k:03}")))
            .collect();
        let long_reply = "y".repeat(5000);
        let (_, out) = capture(|s, id| {
            s.write(id, &[prompt(id, &lines.join("\n")), reply(id, &long_reply)]);
        });
        let users: Vec<&str> = out
            .lines()
            .filter_map(|l| l.strip_prefix("  user: "))
            .collect();
        assert_eq!(users, lines.iter().map(String::as_str).collect::<Vec<_>>());
        assert!(out.lines().any(|l| l == format!("  model: {long_reply}")));
        assert!(!out.contains("..."));
    }

    // C001-TS-1353: the tool line, six rows.

    fn tool_line(command_line: String) -> String {
        let (_, out) = capture(|s, id| {
            let call = format!(
                r#"{{"v":1,"kind":"message","ts":"2026-12-03T10:00:00Z","session_id":"{id}","uuid":"{u}","role":"assistant","origin":"response","content":[{{"type":"tool_use","id":"toolu_1","name":"Bash","input":{command_line}}}],"api_message_id":"m","model":"claude-opus-5-5","usage":{{"input_tokens":1,"output_tokens":1}}}}"#,
                u = SessionId::new_random()
            );
            s.write_lines(
                id,
                &[
                    prompt(id, "Do it").to_string(),
                    call,
                    message(id, "user", "tool_results", json!([text("ok")])).to_string(),
                    reply(id, "Done.").to_string(),
                ],
            );
        });
        let lines: Vec<&str> = out.lines().collect();
        let at = lines.iter().position(|l| *l == "  user: Do it").unwrap();
        assert_eq!(lines[at + 2], "  model: Done.", "{out:?}");
        lines[at + 1].to_owned()
    }

    fn command(text: &str) -> String {
        json!({"command": text}).to_string()
    }

    #[test]
    fn capture_ts_1353_tool_line_rows() {
        let a = |n| "a".repeat(n);
        assert_eq!(
            tool_line(command(&a(66))),
            format!("  tool: Bash {{\"command\":\"{}\"}}", a(66))
        );
        assert_eq!(
            tool_line(command(&a(67))),
            format!("  tool: Bash {{\"command\":\"{}\"...", a(67))
        );
        assert_eq!(
            tool_line(command(&"é".repeat(67))),
            format!("  tool: Bash {{\"command\":\"{}\"...", "é".repeat(67))
        );
        assert_eq!(
            tool_line(command("echo 1\necho 2")),
            "  tool: Bash {\"command\":\"echo 1\\necho 2\"}"
        );
        assert_eq!(
            tool_line(command(&format!("{}\u{9b}{}", a(60), "b".repeat(10)))),
            format!(
                "  tool: Bash {{\"command\":\"{}\\u{{9b}}{}...",
                a(60),
                "b".repeat(7)
            )
        );
        // The transcript line holds "timeout" before "command"; the display sorts the keys.
        assert_eq!(
            tool_line(format!(r#"{{"timeout":5000,"command":"{}"}}"#, a(60))),
            format!("  tool: Bash {{\"command\":\"{}\",\"timeo...", a(60))
        );
    }

    // Module tests: the key sort at every depth, the failure warning.

    #[test]
    fn sorted_json_sorts_the_keys_of_every_object_at_every_depth() {
        let value = json!({"b": {"z": 1, "a": [ {"y": 2, "x": 3} ]}, "a": null});
        assert_eq!(
            sorted_json(&value),
            r#"{"a":null,"b":{"a":[{"x":3,"y":2}],"z":1}}"#
        );
    }

    #[test]
    fn a_failed_read_writes_the_err_cli_010_warning_after_the_first_line() {
        let store = Store::new();
        let id = SessionId::new_random();
        let path = store.write_lines(id, &["not json".to_owned()]);
        let options = store.options();
        let mut err = Vec::new();
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(display(&options, &id, &mut err));
        let out = String::from_utf8(err).unwrap();
        let mut lines = out.lines();
        assert_eq!(lines.next(), Some(format!("resumed session {id}").as_str()));
        let warning = lines.next().unwrap();
        assert!(
            warning.starts_with("warning: cannot show the last exchanges: transcript ")
                && warning.ends_with("(ERR-SES-004)"),
            "{warning}"
        );
        let file = path.file_name().unwrap().to_str().unwrap();
        assert!(warning.contains(file), "{warning}");
        assert_eq!(lines.next(), None);
        let _ = Path::new("");
    }
}
