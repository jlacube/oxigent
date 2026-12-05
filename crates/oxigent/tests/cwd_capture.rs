//! C001-TS-01092 (C001-T-027): the working directory is captured when the options are built.
//! The test changes the process working directory, so it runs alone in its own test binary
//! (other tests, such as the trybuild driver, resolve paths against that directory).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::Path;

use futures_util::StreamExt;
use oxigent::{Message, Options, SystemMessage, query};
use oxigent_it::mock_api::{MockApi, Response, fixtures};

#[tokio::test]
async fn ts_01092_the_working_directory_is_captured_when_the_options_are_built() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT));
    let tmp = {
        let d = std::env::temp_dir().join(format!("oxigent-cwd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("temp");
        d
    };
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).expect("a");
    std::fs::create_dir_all(&b).expect("b");
    let original = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&a).expect("into a");
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("NO_PROXY", "*")
        .build()
        .expect("built");
    std::env::set_current_dir(&b).expect("into b");
    let messages: Vec<_> = query("Hi", options).collect().await;
    std::env::set_current_dir(original).expect("restore");
    let Ok(Message::System(SystemMessage::Init(init))) = &messages[0] else {
        panic!("init first: {:?}", messages[0]);
    };
    assert_eq!(
        Path::new(&init.cwd).canonicalize().expect("init cwd"),
        a.canonicalize().expect("a")
    );
}
