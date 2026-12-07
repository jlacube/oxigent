//! The SDK side of an oracle run (C001-T-096; C001-DEC-003).
//!
//! Built as an example of the unpublished `oxigent-it` crate, so no published crate gains a
//! dependency (C001-CON-01): `cargo build --release -p oxigent-it --example oracle_sdk_side`.
//!
//! Usage: `oracle_sdk_side <request.json>`. The request holds:
//!
//! - `prompt`, `model`, `cwd`, `storage_dir`;
//! - `allowed_tools` (optional), `max_turns` (optional);
//! - `probe_log`: the approval-probe log file; `decisions`: tool name to `"allow"` or `"deny"`,
//!   with `"*"` as the default (`allow` when unset).
//!
//! The base URL comes from `ANTHROPIC_BASE_URL` (the runner's gateway) and the credential from the
//! environment, as for any SDK application. Each message is printed as one JSON line on standard
//! output (the wire form of C001-IF-005), and each permission request is logged and answered
//! through the permission callback, the SDK half of the approval probe (SW-C-05).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // a test tool (C001-T-018)

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

use futures_util::StreamExt;
use oxigent::{Options, PermissionDecision, PermissionRequest, query};
use serde_json::{Value, json};

#[tokio::main]
async fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: oracle_sdk_side <request.json>");
    let request: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("request file")).expect("JSON");
    let text = |key: &str| request[key].as_str().map(str::to_owned);
    let decisions = Arc::new(request["decisions"].clone());
    let probe_log = text("probe_log").map(PathBuf::from);
    let mut builder = Options::builder()
        .cwd(text("cwd").expect("cwd"))
        .storage_dir(text("storage_dir").expect("storage_dir"))
        .persist_session(true);
    if let Some(model) = text("model") {
        builder = builder.model(model);
    }
    if let Ok(base_url) = std::env::var("ANTHROPIC_BASE_URL") {
        builder = builder.base_url(base_url);
    }
    if let Some(tools) = request["allowed_tools"].as_array() {
        builder = builder.allowed_tools(tools.iter().filter_map(Value::as_str).map(str::to_owned));
    }
    if let Some(turns) = request["max_turns"].as_u64() {
        builder = builder.max_turns(u32::try_from(turns).expect("max_turns"));
    }
    let builder = builder.can_use_tool(move |req: PermissionRequest| {
        let decisions = Arc::clone(&decisions);
        let probe_log = probe_log.clone();
        async move {
            let decision = decisions[req.tool_name.as_str()]
                .as_str()
                .or_else(|| decisions["*"].as_str())
                .unwrap_or("allow")
                .to_owned();
            if let Some(log) = probe_log {
                let line = json!({"side": "sdk", "tool_name": req.tool_name, "input": req.input,
                                  "decision": decision});
                let mut file = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(log)
                    .expect("probe log");
                writeln!(file, "{line}").expect("probe log write");
            }
            Ok(if decision == "allow" {
                PermissionDecision::Allow {
                    updated_input: None,
                    updates: Vec::new(),
                }
            } else {
                PermissionDecision::Deny {
                    message: "Denied by the oracle approval probe.".to_owned(),
                    interrupt: false,
                }
            })
        }
    });
    let options = match builder.build() {
        Ok(options) => options,
        Err(e) => {
            println!(
                "{}",
                json!({"type": "error", "code": e.code(), "message": e.to_string()})
            );
            std::process::exit(2);
        }
    };
    let mut stream = query(text("prompt").expect("prompt"), options);
    let mut out = std::io::stdout().lock();
    while let Some(item) = stream.next().await {
        let line = match item {
            Ok(message) => message.to_json(),
            Err(e) => json!({"type": "error", "code": e.code(), "message": e.to_string()}),
        };
        writeln!(out, "{line}").expect("stdout");
    }
}
