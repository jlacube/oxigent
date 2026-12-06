//! Escaped values on the standard error of the `oxigent` binary (C001-REQ-1242, C001-TC-084):
//! the usage-error case of C001-T-082. C001-T-106 (C001-TS-1301, C001-TS-1302, C001-TS-1304),
//! C001-T-086 (C001-TS-1303) and C001-T-087 (C001-TS-1320, C001-TS-1321) add their scenarios.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::time::Duration;

use oxigent_it::cli::{CliRun, StdinMode, oxigent_binary};

/// C001-TS-1320 and C001-TS-1321 (C001-T-087), `@unix` (D-045): on Windows the pseudo console
/// adds raw U+001B and U+0007 of its own to the terminal transcript; the `win_escape_` unit tests
/// of the diagnostics sink check the escaping there.
#[cfg(unix)]
mod reports {
    use std::path::Path;

    use oxigent_core::store::key::canonical_path;
    use oxigent_it::mock_api::{MockApi, Response};
    use serde_json::{Value, json};

    use super::*;

    const WAIT: Duration = Duration::from_secs(90);

    fn text_response(text: &str) -> String {
        let events = [
            json!({"type": "message_start", "message": {"id": "msg_1", "type": "message",
                "role": "assistant", "model": "claude-opus-5-5", "content": [],
                "stop_reason": null, "stop_sequence": null,
                "usage": {"input_tokens": 5, "output_tokens": 1}}}),
            json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
            json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
            json!({"type": "content_block_stop", "index": 0}),
            json!({"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": null},
                "usage": {"output_tokens": 5}}),
            json!({"type": "message_stop"}),
        ];
        events
            .iter()
            .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
            .collect()
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cli_escape_ts_1320_a_settings_key_name_holding_esc_is_escaped_in_the_skipped_entry_warning()
     {
        let mock = MockApi::start().await.unwrap();
        mock.push(Response::sse(&text_response("Hello.")));
        let url = mock.base_url();
        let out = tokio::task::spawn_blocking(move || {
            let cli = CliRun::new(oxigent_binary());
            let home = cli.home().to_path_buf();
            let repo = home.join("repo");
            let entry = json!({"path": canonical_path(&repo).unwrap(),
                "trusted_at": "2026-12-06T00:00:00Z"});
            write(
                &home.join(".oxigent").join("trust.json"),
                &json!({"version": 1, "entries": [entry]}).to_string(),
            );
            write(
                &repo.join(".claude").join("settings.json"),
                &json!({"env": {"A\u{1b}[2J": 5}}).to_string(),
            );
            cli.base_url(&url)
                .stdin(StdinMode::Pty)
                .arg("Say hello")
                .terminal_size(50, 200)
                .run(WAIT)
        })
        .await
        .unwrap()
        .unwrap();
        let t = &out.terminal;
        let warning = t
            .lines()
            .any(|l| l.contains("warning: ") && l.contains("A\\u{1b}[2J"));
        assert!(warning, "{t:?}");
        // Standard output gets "Hello.", which holds no U+001B either.
        assert!(!t.contains('\u{1b}'), "{t:?}");
        assert_eq!(mock.requests().len(), 1, "{out:?}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cli_escape_ts_1321_an_error_report_is_escaped_while_the_json_record_keeps_the_raw_text()
     {
        const MESSAGE: &str = "bad\u{1b}]0;x\u{7}input";
        let mock = MockApi::start().await.unwrap();
        mock.push(Response::error(400, "invalid_request_error", MESSAGE));
        let url = mock.base_url();
        let out = tokio::task::spawn_blocking(move || {
            CliRun::new(oxigent_binary())
                .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
                .base_url(&url)
                .args(["Go", "--output-format", "json"])
                .terminal_size(50, 200)
                .spawn()
                .unwrap()
                .wait(WAIT)
                .unwrap()
        })
        .await
        .unwrap();
        let t = &out.terminal;
        assert!(t.contains("bad\\u{1b}]0;x\\u{7}input"), "{t:?}");
        assert!(!t.contains('\u{1b}') && !t.contains('\u{7}'), "{t:?}");
        let record: Value = serde_json::from_str(out.stdout.trim()).unwrap();
        assert!(
            record["result"].as_str().unwrap().contains(MESSAGE),
            "{record}"
        );
    }
}

#[test]
fn cli_escape_a_usage_error_shows_the_escape_of_u_001b() {
    let out = CliRun::new(oxigent_binary())
        .args(["Say hello", "--fro\u{1b}[31mbnicate"])
        .stdin(StdinMode::Closed)
        .run(Duration::from_secs(30))
        .unwrap();
    assert_eq!(out.exit.code, Some(2), "{out:?}");
    assert!(out.stderr.contains("'--fro\\u{1b}[31mbnicate'"), "{out:?}");
    assert!(
        !out.stderr.contains('\u{1b}'),
        "no raw ESC on standard error: {out:?}"
    );
}
