//! C001-TC-072 (C001-T-071): per-query temporary spill directories of a query whose persistence
//! is off (C001-REQ-0926, C001-REQ-0927; C001-IF-010 §7). C001-TS-03020 and C001-TS-03038 run
//! through the session with the mocked model client and the "lookup_order" fixture, with module
//! checks of the directory. C001-TS-0932 to C001-TS-0935 need the facade's options and its Bash
//! and Read tools and run in `crates/oxigent-it/tests/persistence_off.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::{
    Behavior, Fixture, call, collect, prompt, response, results_of_request, spec_fixtures, text,
};
use oxigent_core::session::start_query;
use oxigent_core::store::spill::SpillDir;
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{ImageSource, ToolResultContent};
use serde_json::{Value, json};

/// Runs one "lookup_order" call returning `content` with a per-query spill directory; returns
/// request 2's first tool result text and the spill directory.
async fn run_lookup(content: Vec<ToolResultContent>) -> (String, Arc<SpillDir>) {
    let fixture = Fixture::lookup_order(Behavior::Content(content, false));
    let mut spec = spec_fixtures(std::slice::from_ref(&fixture));
    let spill = Arc::new(SpillDir::temporary());
    spec.spill = Some(Arc::clone(&spill));
    let mock = Arc::new(MockModelClient::new());
    mock.push(response(
        "msg_1",
        &[call("t1", "lookup_order", json!({"order_id": "7"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    collect(start_query(spec, client, prompt("Go"))).await;
    let results = results_of_request(&mock, 1);
    let blocks: Vec<Value> = results[0]["content"].as_array().unwrap().clone();
    (blocks[0]["text"].as_str().unwrap().to_owned(), spill)
}

fn path_after(block_text: &str, prefix: &str) -> PathBuf {
    let start = block_text.find(prefix).unwrap() + prefix.len();
    PathBuf::from(block_text[start..].trim_end_matches(']').trim())
}

/// The per-query directory of C001-REQ-0926: `oxigent-spill-<16 hex>` directly under the system
/// temporary directory.
fn assert_per_query(dir: &Path) {
    let name = dir.file_name().unwrap().to_str().unwrap();
    let hex = name.strip_prefix("oxigent-spill-").unwrap();
    assert_eq!(hex.len(), 16, "{name}");
    assert!(
        hex.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
    assert_eq!(dir.parent().unwrap(), std::env::temp_dir());
}

fn bmp() -> ToolResultContent {
    // "Qk0A/xA=" is the base64 of the five bytes 42 4d 00 ff 10.
    ToolResultContent::Image {
        source: ImageSource::new("image/bmp", "Qk0A/xA=".to_owned()),
    }
}

#[tokio::test]
async fn ts_03020_with_persistence_off_the_image_goes_to_the_per_query_directory() {
    let (text, spill) = run_lookup(vec![bmp()]).await;
    let path = path_after(&text, "Image saved to ");
    let dir = path.parent().unwrap();
    assert_eq!(Some(dir), spill.created());
    assert_per_query(dir);
    // C001-REQ-0927: removed when the query ended.
    assert!(!dir.exists(), "{}", dir.display());
}

#[tokio::test]
async fn ts_03038_with_persistence_off_the_spill_file_goes_to_the_per_query_directory() {
    let full = "y".repeat(60_000);
    let (text, spill) = run_lookup(vec![ToolResultContent::Text { text: full }]).await;
    let path = path_after(&text, "full output saved to ");
    let dir = path.parent().unwrap();
    assert_eq!(Some(dir), spill.created());
    assert_per_query(dir);
    assert!(!dir.exists(), "{}", dir.display());
}

#[test]
fn module_check_a_per_query_directory_is_created_on_the_first_spill_and_removed_on_drop() {
    let spill = SpillDir::temporary();
    assert!(spill.is_temporary());
    assert!(spill.created().is_none());
    let file = spill.write("toolu_1.txt", b"spilled").unwrap();
    let dir = spill.created().unwrap().to_path_buf();
    assert_per_query(&dir);
    assert_eq!(std::fs::read(&file).unwrap(), b"spilled");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }
    drop(spill);
    assert!(!dir.exists());
    // Two queries never share a directory (C001-TS-0934 at module level).
    let (a, b) = (SpillDir::temporary(), SpillDir::temporary());
    let (da, db) = (a.dir().unwrap(), b.dir().unwrap());
    assert_ne!(da, db);
    a.remove();
    assert!(!da.exists() && db.exists());
    drop(b);
    assert!(!db.exists());
}

#[test]
fn module_check_a_persistent_directory_is_kept() {
    let root = std::env::temp_dir().join(format!("oxigent-keep-{}", std::process::id()));
    let cwd = root.join("cwd");
    std::fs::create_dir_all(&cwd).unwrap();
    let spill = SpillDir::persistent(
        &root.join("store"),
        &cwd,
        oxigent_protocol::SessionId::new_random(),
    );
    let dir = spill.dir().unwrap();
    spill.remove();
    drop(spill);
    assert!(dir.exists());
    std::fs::remove_dir_all(root).unwrap();
}
