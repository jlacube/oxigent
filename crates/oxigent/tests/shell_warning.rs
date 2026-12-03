//! C001-TS-0545 and C001-TS-0546 (C001-TC-046, C001-TC-047; C001-T-048): the warning
//! `bash.git_bash_missing` at query start on Windows (C001-REQ-0524). The `nogitbash_` scenarios
//! run where Git for Windows is not installed: the `test-windows-no-gitbash` job hides the
//! installation and removes it from `PATH`; elsewhere they print a skip.
#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::{Arc, Mutex};

use futures_util::StreamExt;
use oxigent::{Diagnostic, Options, query};
use oxigent_it::mock_api::{MockApi, Response, fixtures};

/// What the child saw: per warning about Git Bash, the number of Messages API requests received
/// when it arrived; then the warning texts.
#[derive(Debug, Default)]
struct Seen {
    at_requests: Vec<usize>,
    texts: Vec<String>,
}

async fn start_query(tools: Option<Vec<&str>>) -> Seen {
    let api = Arc::new(MockApi::start().await.unwrap());
    api.push(Response::sse(fixtures::TEXT));
    let seen = Arc::new(Mutex::new(Seen::default()));
    let sink = Arc::clone(&seen);
    let probe = Arc::clone(&api);
    let cwd = std::env::temp_dir().join(format!("oxigent-shell-warning-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    let mut builder = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(cwd)
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .diagnostics(move |d: &Diagnostic| {
            if d.code.as_deref() == Some("bash.git_bash_missing") {
                let mut seen = sink.lock().unwrap();
                seen.at_requests.push(probe.requests().len());
                seen.texts.push(d.message.clone());
            }
        });
    if let Some(tools) = tools {
        builder = builder.tools(tools);
    }
    let messages: Vec<_> = query("Hi", builder.build().unwrap()).collect().await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    std::mem::take(&mut *seen.lock().unwrap())
}

/// Whether Git for Windows is found on this runner: the `nogitbash_` scenarios need a runner
/// without it (the `test-windows-no-gitbash` job hides it).
fn git_bash_found() -> bool {
    let found = oxigent_core::process::shell::locate(
        None,
        &oxigent_core::process::shell::HostEnv::from_process(),
    )
    .is_ok();
    if found {
        eprintln!("Git Bash is installed on this runner: scenario runs in test-windows-no-gitbash");
    }
    found
}

#[tokio::test]
async fn nogitbash_warning_at_query_start_ts_0545() {
    if git_bash_found() {
        return;
    }
    let seen = start_query(None).await;
    assert_eq!(
        seen.at_requests,
        [0],
        "one warning, before the first request"
    );
    assert!(seen.texts[0].contains("Git Bash"), "{seen:?}");
    assert!(
        seen.texts[0].contains("git_bash_path"),
        "names the option: {seen:?}"
    );
}

#[tokio::test]
async fn nogitbash_no_warning_when_bash_is_not_offered_ts_0546() {
    if git_bash_found() {
        return;
    }
    let seen = start_query(Some(vec!["Read", "Glob"])).await;
    assert!(seen.texts.is_empty(), "{seen:?}");
}

#[tokio::test]
async fn gitbash_no_warning_when_git_bash_is_found_ts_0546() {
    let seen = start_query(Some(vec!["Bash", "Read"])).await;
    assert!(seen.texts.is_empty(), "{seen:?}");
}
