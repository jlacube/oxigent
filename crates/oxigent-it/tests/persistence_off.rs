//! C001-TC-072 (C001-T-071): queries with transcript persistence off through `query()` and
//! `Client` against the mock Messages API server: C001-TS-0932 to C001-TS-0935 (C001-REQ-0925 to
//! C001-REQ-0927; C001-IF-010 §7). C001-TS-03020, C001-TS-03038 and the module checks of the
//! per-query directory run in `crates/oxigent-core/tests/persistence_off.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{Client, Message, OptionsBuilder, query};
use oxigent_it::mock_api::{MockApi, Response};
use serde_json::{Value, json};
use support::{scrubbed, temp_dir, text_response, tool_call};

/// A Bash command whose standard output, 40 000 characters, is above the 30 000-character limit.
const BIG: &str = "yes x | head -c 40000";

fn builder(api: &MockApi, cwd: &Path, storage: &Path) -> OptionsBuilder {
    scrubbed("persistence-off")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(cwd)
        .storage_dir(storage)
        .persist_session(false)
        .allowed_tools(["Bash", "Read"])
}

/// Every file under `dir` with its bytes; empty when `dir` does not exist.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.insert(path.clone(), Vec::new());
                pending.push(path);
            } else {
                files.insert(path.clone(), std::fs::read(&path).unwrap());
            }
        }
    }
    files
}

/// The spill file named by the first string of `value` that holds the spill marker.
fn spill_path(value: &Value) -> Option<PathBuf> {
    const MARKER: &str = "full output saved to ";
    match value {
        Value::String(s) => s.find(MARKER).map(|i| {
            let rest = &s[i + MARKER.len()..];
            PathBuf::from(&rest[..rest.find(']').unwrap()])
        }),
        Value::Array(items) => items.iter().find_map(spill_path),
        Value::Object(map) => map.values().find_map(spill_path),
        _ => None,
    }
}

/// The spill file of the request at `index`.
fn spilled_in(api: &MockApi, index: usize) -> PathBuf {
    let body = &api.requests()[index].body;
    spill_path(&body["messages"]).unwrap_or_else(|| panic!("no spill marker: {body}"))
}

/// The per-query directory of C001-REQ-0926 under the system temporary directory.
fn assert_per_query(dir: &Path) {
    let name = dir.file_name().unwrap().to_string_lossy();
    assert!(name.starts_with("oxigent-spill-"), "{}", dir.display());
    assert_eq!(dir.parent().unwrap(), std::env::temp_dir());
}

/// Pushes the Bash call that spills, then `then`.
fn push_spill(api: &MockApi, tool_use_id: &str, then: Response) {
    api.push(Response::sse(&tool_call(
        "msg_s",
        tool_use_id,
        "Bash",
        &json!({"command": BIG}),
    )));
    api.push(then);
}

async fn drain(
    stream: &mut (impl futures_util::Stream<Item = Result<Message, oxigent::Error>> + Unpin),
) {
    while stream.next().await.is_some() {}
}

async fn until_result(
    stream: &mut (impl futures_util::Stream<Item = Result<Message, oxigent::Error>> + Unpin),
) {
    while let Some(item) = stream.next().await {
        if matches!(item.unwrap(), Message::Result(_)) {
            return;
        }
    }
    panic!("the stream ended before a result");
}

#[tokio::test]
async fn ts_0932_run_without_a_transcript() {
    let root = temp_dir("p0932");
    let (cwd, storage) = (root.join("proj"), root.join("store"));
    std::fs::create_dir_all(&cwd).unwrap();
    std::fs::create_dir_all(&storage).unwrap();
    std::fs::write(storage.join("keep.txt"), "kept").unwrap();
    let before = snapshot(&storage);
    let api = MockApi::start().await.unwrap();
    let (client, mut stream) = Client::connect(builder(&api, &cwd, &storage).build().unwrap())
        .await
        .unwrap();
    for turn in ["one", "two"] {
        api.push(Response::sse(&tool_call(
            &format!("msg_{turn}"),
            &format!("toolu_{turn}"),
            "Bash",
            &json!({"command": format!("echo {turn}")}),
        )));
        api.push(Response::sse(&text_response(
            &format!("msg_{turn}_d"),
            "done",
        )));
        client.send(turn).await.unwrap();
        until_result(&mut stream).await;
    }
    client.close().await.unwrap();
    drain(&mut stream).await;
    assert_eq!(api.requests().len(), 4);
    assert_eq!(snapshot(&storage), before);
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn ts_0933_spill_location_with_persistence_off() {
    let root = temp_dir("p0933");
    let (cwd, storage) = (root.join("proj"), root.join("store"));
    std::fs::create_dir_all(&cwd).unwrap();
    let api = MockApi::start().await.unwrap();
    let (client, mut stream) = Client::connect(builder(&api, &cwd, &storage).build().unwrap())
        .await
        .unwrap();
    push_spill(
        &api,
        "toolu_big",
        Response::sse(&text_response("msg_1", "saved")),
    );
    client.send("spill").await.unwrap();
    until_result(&mut stream).await;
    let file = spilled_in(&api, 1);
    let dir = file.parent().unwrap().to_path_buf();
    assert_per_query(&dir);
    assert!(file.exists());
    // The model reads the spilled file back with Read.
    api.push(Response::sse(&tool_call(
        "msg_r",
        "toolu_read",
        "Read",
        &json!({"file_path": file.display().to_string().replace('\\', "/")}),
    )));
    api.push(Response::sse(&text_response("msg_2", "read")));
    client.send("read it").await.unwrap();
    until_result(&mut stream).await;
    let read = api.requests()[3].body["messages"].to_string();
    // Read numbers its lines: 20 000 lines of "x" end with line 20000.
    assert!(
        read.contains("20000"),
        "{}",
        &read[read.len().saturating_sub(400)..]
    );
    assert!(!read.contains("is_error\":true"), "{read}");
    assert!(
        snapshot(&storage)
            .keys()
            .all(|p| !p.to_string_lossy().contains("spill"))
    );
    client.close().await.unwrap();
    drain(&mut stream).await;
    assert!(!dir.exists());
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn ts_0934_concurrent_queries_do_not_share_a_spill_directory() {
    let root = temp_dir("p0934");
    let (cwd, storage) = (root.join("proj"), root.join("store"));
    std::fs::create_dir_all(&cwd).unwrap();
    let (a, b) = (
        MockApi::start().await.unwrap(),
        MockApi::start().await.unwrap(),
    );
    for api in [&a, &b] {
        push_spill(
            api,
            "toolu_big",
            Response::sse(&text_response("msg_1", "ok")),
        );
    }
    let run = |api: &MockApi| {
        let mut stream = query(
            "spill".to_owned(),
            builder(api, &cwd, &storage).build().unwrap(),
        );
        async move { drain(&mut stream).await }
    };
    tokio::join!(run(&a), run(&b));
    let (fa, fb) = (spilled_in(&a, 1), spilled_in(&b, 1));
    assert_eq!(fa.file_name(), fb.file_name(), "the same tool use ID");
    assert_ne!(fa.parent(), fb.parent());
    assert_per_query(fa.parent().unwrap());
    assert_per_query(fb.parent().unwrap());
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn ts_0935_spill_directory_removed_at_every_end() {
    for end in ["completion", "cancellation", "close"] {
        let root = temp_dir("p0935");
        let (cwd, storage) = (root.join("proj"), root.join("store"));
        std::fs::create_dir_all(&cwd).unwrap();
        let api = MockApi::start().await.unwrap();
        let options = builder(&api, &cwd, &storage).build().unwrap();
        let dir = if end == "completion" {
            push_spill(
                &api,
                "toolu_big",
                Response::sse(&text_response("msg_1", "ok")),
            );
            let mut stream = query("spill".to_owned(), options);
            drain(&mut stream).await;
            spilled_in(&api, 1).parent().unwrap().to_path_buf()
        } else {
            let (client, mut stream) = Client::connect(options).await.unwrap();
            push_spill(
                &api,
                "toolu_big",
                Response::sse(&text_response("msg_1", "ok")),
            );
            client.send("spill").await.unwrap();
            until_result(&mut stream).await;
            let dir = spilled_in(&api, 1).parent().unwrap().to_path_buf();
            assert!(dir.exists(), "{end}: spilled");
            if end == "cancellation" {
                // A turn in flight, cancelled by the application.
                api.push(
                    Response::sse(&text_response("msg_2", "late"))
                        .header_delay(Duration::from_secs(30)),
                );
                client.send("wait").await.unwrap();
                while api.requests().len() < 3 {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                client.cancel();
            } else {
                client.close().await.unwrap();
            }
            tokio::time::timeout(Duration::from_secs(20), drain(&mut stream))
                .await
                .unwrap_or_else(|_| panic!("{end}: the stream did not end"));
            dir
        };
        assert_per_query(&dir);
        assert!(!dir.exists(), "{end}: {}", dir.display());
        let _ = std::fs::remove_dir_all(root);
    }
}
