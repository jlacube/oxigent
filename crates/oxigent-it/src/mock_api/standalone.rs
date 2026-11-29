//! The mock Messages API server as a process, for CLI tests (C001-T-012, C001-T-077).
//!
//! Usage: `mock-api --script <file.json> [--log <requests.jsonl>]`
//!
//! The script is `{"responses": [ ... ]}`, served in order. Each response has `status` (default
//! 200) and one body: `fixture` (a name of `fixtures/sse/`, for example `"text"`), `sse` (event
//! text), `error` (`{"type", "message"}`) or `json`; plus optional `headers` (an object),
//! `header_delay_ms`, `event_delay_ms` and `cut_after`. The process prints
//! `LISTENING http://127.0.0.1:<port>` on standard output, serves until its standard input closes,
//! and appends each request to the `--log` file as one JSON line.

use std::io::{BufRead, Write};
use std::time::Duration;

use oxigent_it::mock_api::{MockApi, Response, fixtures};
use serde_json::Value;

fn usage(message: &str) -> ! {
    eprintln!("mock-api: {message}\nusage: mock-api --script <file.json> [--log <requests.jsonl>]");
    std::process::exit(2);
}

fn response(spec: &Value) -> Result<Response, String> {
    let status = spec
        .get("status")
        .and_then(Value::as_u64)
        .and_then(|s| u16::try_from(s).ok())
        .unwrap_or(200);
    let mut response = if let Some(name) = spec.get("fixture").and_then(Value::as_str) {
        let (_, text) = fixtures::ALL
            .iter()
            .find(|(n, _)| *n == name)
            .ok_or_else(|| format!("unknown fixture {name:?}"))?;
        Response::sse(text)
    } else if let Some(text) = spec.get("sse").and_then(Value::as_str) {
        Response::sse(text)
    } else if let Some(error) = spec.get("error") {
        Response::error(
            status,
            error
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("api_error"),
            error.get("message").and_then(Value::as_str).unwrap_or(""),
        )
    } else if let Some(body) = spec.get("json") {
        Response::json(status, body)
    } else {
        return Err("a response needs fixture, sse, error or json".to_owned());
    };
    if let Some(headers) = spec.get("headers").and_then(Value::as_object) {
        for (name, value) in headers {
            response = response.header(name, value.as_str().unwrap_or_default());
        }
    }
    let millis = |key: &str| {
        spec.get(key)
            .and_then(Value::as_u64)
            .map(Duration::from_millis)
    };
    if let Some(delay) = millis("header_delay_ms") {
        response = response.header_delay(delay);
    }
    if let Some(delay) = millis("event_delay_ms") {
        response = response.event_delay(delay);
    }
    if let Some(n) = spec.get("cut_after").and_then(Value::as_u64) {
        response = response.cut_after(usize::try_from(n).unwrap_or(usize::MAX));
    }
    Ok(response)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut script = None;
    let mut log = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--script" => script = args.next(),
            "--log" => log = args.next().map(Into::into),
            other => usage(&format!("unknown argument {other:?}")),
        }
    }
    let script = script.unwrap_or_else(|| usage("--script is required"));
    let text = std::fs::read_to_string(&script)
        .unwrap_or_else(|e| usage(&format!("cannot read {script}: {e}")));
    let spec: Value =
        serde_json::from_str(&text).unwrap_or_else(|e| usage(&format!("{script}: {e}")));
    let api = MockApi::start_logging(log)
        .await
        .unwrap_or_else(|e| usage(&format!("cannot bind: {e}")));
    for item in spec
        .get("responses")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        api.push(response(item).unwrap_or_else(|e| usage(&e)));
    }
    println!("LISTENING {}", api.base_url());
    let _ = std::io::stdout().flush();
    // Serve until standard input closes.
    let _ = tokio::task::spawn_blocking(|| {
        let stdin = std::io::stdin();
        for _ in stdin.lock().lines() {}
    })
    .await;
}
