//! The mock Messages API server as a process (C001-T-012, `src/mock_api/standalone.rs`): it starts
//! from a script, prints its base URL, serves the scripted responses, logs each request as one
//! JSON line and exits when its standard input closes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Command, Stdio};

fn post(base: &str) -> String {
    let address = base.trim_start_matches("http://");
    let mut socket = TcpStream::connect(address).expect("connect");
    let body = r#"{"model":"claude-opus-5-5","stream":true}"#;
    write!(
        socket,
        "POST /v1/messages HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .expect("write");
    let mut answer = String::new();
    socket.read_to_string(&mut answer).expect("read");
    answer
}

#[test]
fn mock_api_process_serves_its_script_and_logs_requests() {
    let dir = std::env::temp_dir().join(format!("oxigent-mock-api-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let script = dir.join("script.json");
    let log = dir.join("requests.jsonl");
    let _ = std::fs::remove_file(&log);
    std::fs::write(
        &script,
        r#"{"responses": [
            {"fixture": "text"},
            {"status": 429, "error": {"type": "rate_limit_error", "message": "slow down"},
             "headers": {"retry-after": "7"}}
        ]}"#,
    )
    .expect("script");

    let mut child = Command::new(env!("CARGO_BIN_EXE_mock-api"))
        .arg("--script")
        .arg(&script)
        .arg("--log")
        .arg(&log)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn mock-api");
    let mut line = String::new();
    BufReader::new(child.stdout.take().expect("stdout"))
        .read_line(&mut line)
        .expect("listening line");
    let base = line
        .trim()
        .strip_prefix("LISTENING ")
        .expect("LISTENING <url>")
        .to_owned();

    let first = post(&base);
    assert!(first.starts_with("HTTP/1.1 200"), "{first}");
    assert!(first.contains("event: message_start"));
    assert!(first.contains(r#""text":"Hello""#));
    let second = post(&base);
    assert!(second.starts_with("HTTP/1.1 429"), "{second}");
    assert!(second.to_ascii_lowercase().contains("retry-after: 7"));

    drop(child.stdin.take());
    let status = child.wait().expect("exits");
    assert!(status.success(), "{status}");

    let lines: Vec<serde_json::Value> = std::fs::read_to_string(&log)
        .expect("log")
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON line"))
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["path"], "/v1/messages");
    assert_eq!(lines[0]["body"]["model"], "claude-opus-5-5");
    let _ = std::fs::remove_dir_all(&dir);
}
