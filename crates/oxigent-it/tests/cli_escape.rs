//! Escaped values on the standard error of the `oxigent` binary (C001-REQ-1242, C001-TC-084):
//! the usage-error case of C001-T-082. C001-T-106 (C001-TS-1301, C001-TS-1304), C001-T-086
//! (C001-TS-1303) and C001-T-087 (C001-TS-1320, C001-TS-1321) add their scenarios. C001-TS-1302
//! drives the permission handler, not the binary: it is a `cfg(unix)` unit test of the handler in
//! `crates/oxigent-cli/src/prompts/permission.rs` (as C001-TS-1328 is for the trust handler).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

#[cfg(unix)]
use std::path::Path;
use std::time::Duration;

use oxigent_it::cli::{CliOutput, CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::json;
use support::{text_response, tool_call};

const WAIT: Duration = Duration::from_secs(90);

/// Runs `oxigent <prompt>` in the `pty` capture mode against a mock answering with a Bash call
/// `command`, then "Done."; answers "n" at the approval prompt. Returns the output.
async fn denied_bash(prompt: &'static str, command: String) -> CliOutput {
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_1",
        "Bash",
        &json!({ "command": command }),
    )));
    mock.push(Response::sse(&text_response("msg_2", "Done.")));
    let url = mock.base_url();
    tokio::task::spawn_blocking(move || {
        let mut p = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args([prompt, "--permission-mode", "default"])
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        p.wait_for_stderr("Allow? [y] once, [n] deny", WAIT)
            .unwrap();
        p.type_line("n").unwrap();
        p.wait(WAIT).unwrap()
    })
    .await
    .unwrap()
}

/// The names of the files in `<home>/repo`.
#[cfg(unix)]
fn repo_files(home: &Path) -> Vec<String> {
    std::fs::read_dir(home.join("repo"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

/// C001-TS-1304, on the three platforms: the escaped text passes ConPTY unchanged (probe part
/// (c) of C001-T-083).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_escape_ts_1304_ordinary_characters_next_to_the_escaped_ranges_are_shown_unchanged() {
    let out = denied_bash("Greet", "touch Grüße\u{a0}→ done.txt".to_owned()).await;
    let t = &out.terminal;
    assert!(t.contains("touch Grüße\u{a0}→ done.txt"), "{t:?}");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

/// C001-TS-1301 (C001-T-106), `@unix` (D-045). Output processing of the pty stays on, so each
/// U+000D directly before a line feed is removed before the raw characters are counted (critic
/// CR-108); the app's own U+000D in that row is followed by "x.txt" and stays counted.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_escape_ts_1301_approval_prompt_for_a_tool_input_holding_a_control_character() {
    let rows: [(&str, char); 9] = [
        ("\u{1b}[2K", '\u{1b}'),
        ("\u{d}", '\u{d}'),
        ("\u{0}", '\u{0}'),
        ("\u{7f}", '\u{7f}'),
        ("\u{85}", '\u{85}'),
        ("\u{9f}", '\u{9f}'),
        ("\u{202e}", '\u{202e}'),
        ("\u{2066}", '\u{2066}'),
        ("\u{61c}", '\u{61c}'),
    ];
    let mut failed = Vec::new();
    for (chars, c) in rows {
        let out = denied_bash("Do it", format!("touch safe{chars}x.txt && rm -rf ~")).await;
        let prompt = out.terminal.replace("\r\n", "\n");
        // The app's escape `\u{..}`, or the JSON string escape of the indented input.
        let app: String = c.escape_unicode().collect();
        let json = serde_json::to_string(&c.to_string()).unwrap();
        let json = json.trim_matches('"');
        let visible = prompt.contains(&app) || (json.starts_with('\\') && prompt.contains(json));
        let ran = repo_files(out.home()).iter().any(|f| f.starts_with("safe"));
        if !visible || prompt.contains(c) || !prompt.contains("rm -rf ~") || ran {
            failed.push(format!(
                "{c:?}: visible {visible}, raw {}, ran {ran}: {prompt:?}",
                prompt.contains(c)
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// C001-TS-1303 (C001-T-086), `@unix` (D-045): on Windows the `win_escape_` test of the trust
/// handler covers the folder path.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_escape_ts_1303_a_folder_path_in_the_trust_question_is_escaped() {
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::sse(&text_response("msg_1", "Hello.")));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let dir = cli.home().join("repo\u{202e}txt.gpj");
        let settings = dir.join(".claude").join("settings.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(&settings, json!({"env": {"FOO": "bar"}}).to_string()).unwrap();
        let mut p = cli
            .current_dir(dir)
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .arg("Say hello")
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        p.wait_for_stderr("Trust this folder? [y/N]:", WAIT)
            .unwrap();
        p.type_line("n").unwrap();
        p.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    let t = &out.terminal;
    assert!(t.contains("repo\\u{202e}txt.gpj"), "{t:?}");
    assert!(!t.contains('\u{202e}'), "{t:?}");
}

/// C001-TS-1320 and C001-TS-1321 (C001-T-087), `@unix` (D-045): on Windows the pseudo console
/// adds raw U+001B and U+0007 of its own to the terminal transcript; the `win_escape_` unit tests
/// of the diagnostics sink check the escaping there.
#[cfg(unix)]
mod reports {
    use oxigent_core::store::key::canonical_path;
    use serde_json::Value;

    use super::*;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cli_escape_ts_1320_a_settings_key_name_holding_esc_is_escaped_in_the_skipped_entry_warning()
     {
        let mock = MockApi::start().await.unwrap();
        mock.push(Response::sse(&text_response("msg_1", "Hello.")));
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
