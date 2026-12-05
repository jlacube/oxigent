//! C001-T-054: spill directories, result spilling, image saving and the read grant of step 1a
//! (C001-REQ-0309, C001-REQ-0321, C001-REQ-0324; C001-IF-010 §7, C001-IF-012 §2).
//!
//! Results run through the session with the mocked model client and the "lookup_order" fixture;
//! the read-back scenarios run through the dispatcher and the permission engine with a stand-in
//! Read tool that returns the file's content (the Read tool is C001-T-055). C001-TS-03047 (a Grep
//! result spilled, a Read result not spilled) needs the Grep and Read tools and runs with them
//! (C001-T-060, C001-T-055); the rule that exempts Read is checked here at the spill function.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use common::{
    Behavior, Fixture, call, collect, prompt, response, results_of_request, spec_fixtures, text,
};
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::gate::{CallbackDecision, GateCallback};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::session::start_query;
use oxigent_core::store::spill::SpillDir;
use oxigent_core::tools::dispatch::{
    CallContext, CallOutput, DispatchTool, Dispatcher, ToolCall, ToolHandler,
};
use oxigent_core::tools::schema::compile;
use oxigent_core::tools::spill;
use oxigent_model::mock::MockModelClient;
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{
    ImageSource, PermissionMode, RuleBehavior, SessionId, ToolResultBlock, ToolResultContent,
};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-spill-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

/// Runs one "lookup_order" call returning `content`; returns request 2's tool result blocks and
/// the session's spill directory.
async fn run_lookup(content: Vec<ToolResultContent>) -> (Vec<Value>, Arc<SpillDir>, PathBuf) {
    let (cwd, storage) = (temp("cwd"), temp("store"));
    let fixture = Fixture::lookup_order(Behavior::Content(content, false));
    let mut spec = spec_fixtures(std::slice::from_ref(&fixture));
    let spill = Arc::new(SpillDir::persistent(&storage, &cwd, spec.session_id));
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
    (
        results[0]["content"].as_array().unwrap().clone(),
        spill,
        storage,
    )
}

fn image(media_type: &str, bytes: &[u8]) -> ToolResultContent {
    ToolResultContent::Image {
        source: ImageSource::new(media_type, encode(bytes)),
    }
}

fn encode(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(A[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn path_in(block_text: &str, prefix: &str) -> PathBuf {
    let start = block_text.find(prefix).unwrap() + prefix.len();
    let rest = &block_text[start..];
    PathBuf::from(rest.trim_end_matches(']').trim())
}

#[tokio::test]
async fn spill_images_of_other_media_types_are_saved_ts_03019() {
    let bytes = [0x42, 0x4d, 0x00, 0xff, 0x10];
    for media_type in ["image/bmp", "image/svg+xml", "image/tiff"] {
        let (blocks, spill, _) = run_lookup(vec![image(media_type, &bytes)]).await;
        assert_eq!(blocks.len(), 1, "{media_type}: {blocks:?}");
        assert_eq!(blocks[0]["type"], "text", "no image block");
        let text = blocks[0]["text"].as_str().unwrap();
        let path = path_in(text, "Image saved to ");
        assert!(
            path.starts_with(spill.dir().unwrap()),
            "{media_type}: {}",
            path.display()
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{media_type}");
    }
}

#[tokio::test]
async fn spill_a_hostile_media_type_stays_inside_ts_03021() {
    let (blocks, spill, storage) = run_lookup(vec![image("image/../../../evil", b"x")]).await;
    let path = path_in(blocks[0]["text"].as_str().unwrap(), "Image saved to ");
    assert!(path.starts_with(spill.dir().unwrap()), "{}", path.display());
    // Nothing named evil anywhere under the storage directory's parent.
    let parent = storage.parent().unwrap();
    for entry in std::fs::read_dir(parent).unwrap().flatten() {
        assert!(!entry.file_name().to_string_lossy().contains("evil"));
    }
}

#[tokio::test]
async fn spill_custom_tool_text_above_50000_characters_ts_03037() {
    for (length, ch) in [(50_001, 'a'), (50_000, 'a'), (50_001, 'é')] {
        let full: String = std::iter::repeat_n(ch, length).collect();
        let (blocks, spill, _) =
            run_lookup(vec![ToolResultContent::Text { text: full.clone() }]).await;
        let text = blocks[0]["text"].as_str().unwrap();
        if length > 50_000 {
            let marker = "\n… [output truncated; full output saved to ";
            let preview = &text[..text.find(marker).unwrap()];
            assert_eq!(preview.chars().count(), 2_000, "{ch}");
            assert!(preview.chars().all(|c| c == ch));
            let path = path_in(text, "full output saved to ");
            assert!(path.starts_with(spill.dir().unwrap()));
            assert_eq!(std::fs::read_to_string(path).unwrap(), full, "{ch}");
        } else {
            assert_eq!(text, full);
            assert!(
                spill.dir().unwrap().read_dir().unwrap().next().is_none(),
                "no spill file"
            );
        }
    }
}

#[test]
fn spill_read_and_bash_results_are_not_spilled_by_this_rule() {
    // C001-TS-03047, Read row at the rule: Read and Bash set their own limits.
    let (cwd, storage) = (temp("rule-cwd"), temp("rule-store"));
    let spill = SpillDir::persistent(&storage, &cwd, SessionId::new_random());
    let big: String = "x".repeat(60_000);
    for tool in ["Read", "Bash", "Grep"] {
        let mut block = ToolResultBlock::new(
            "t9",
            vec![ToolResultContent::Text { text: big.clone() }],
            false,
        );
        spill::apply(&mut block, tool, &spill);
        let ToolResultContent::Text { text } = &block.content[0] else {
            panic!()
        };
        assert_eq!(text.len() == 60_000, tool != "Grep", "{tool}");
    }
}

// ---- Step 1a: reading spill files back --------------------------------------------------------

/// A stand-in Read tool: returns the file's content.
struct ReadStub;

impl ToolHandler for ReadStub {
    fn name(&self) -> &str {
        "Read"
    }
    fn read_only(&self) -> bool {
        true
    }
    fn call(
        &self,
        input: Value,
        _ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        Box::pin(async move {
            let path = input["file_path"].as_str().unwrap_or_default().to_owned();
            let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            Ok(CallOutput {
                content: vec![ToolResultContent::Text { text }],
                is_error: false,
                error_kind: None,
            })
        })
    }
}

struct World {
    cwd: PathBuf,
    storage: PathBuf,
    p: PathBuf,
    q: PathBuf,
}

fn world() -> World {
    let (cwd, storage) = (temp("w-cwd"), temp("w-store"));
    let mine = SpillDir::persistent(&storage, &cwd, SessionId::new_random());
    let other = SpillDir::persistent(&storage, &cwd, SessionId::new_random());
    let p = mine.write("t1.txt", b"spilled output P").unwrap();
    let q = other.write("t2.txt", b"spilled output Q").unwrap();
    World { cwd, storage, p, q }
}

fn engine(
    w: &World,
    rules: &[(RuleBehavior, String)],
    callback: Option<GateCallback>,
) -> PermissionEngine {
    let mut set = RuleSet::new();
    for (b, t) in rules {
        set.add_text(Layer::Options, *b, t, &Diagnostics::disabled())
            .unwrap();
    }
    let engine = PermissionEngine::new(EngineConfig {
        rules: set,
        dirs: WorkingDirs::new(DirForms::of(&w.cwd, &w.cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(PermissionMode::Default, false)),
        cwd: w.cwd.clone(),
        home: None,
        shell_home: None,
        callback,
        diagnostics: Diagnostics::disabled(),
    });
    engine.set_spill_dir(w.p.parent().unwrap());
    engine
}

fn counting(deny: bool) -> (GateCallback, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&calls);
    let callback: GateCallback = Arc::new(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            Ok(if deny {
                CallbackDecision::Deny {
                    message: "denied".into(),
                    interrupt: false,
                }
            } else {
                CallbackDecision::Allow {
                    updated_input: None,
                    updates: Vec::new(),
                }
            })
        })
    });
    (callback, calls)
}

async fn read(engine: PermissionEngine, w: &World, path: &Path) -> (ToolResultBlock, usize) {
    let d = Dispatcher::new(
        vec![DispatchTool {
            handler: Arc::new(ReadStub),
            schema: Arc::new(compile(&json!({"type": "object"})).unwrap()),
        }],
        Arc::new(engine),
        SessionId::new_random(),
        w.cwd.clone(),
    );
    let mut out = d
        .dispatch(
            vec![ToolCall {
                id: "r1".into(),
                name: "Read".into(),
                input: json!({"file_path": path.to_string_lossy()}),
            }],
            &CancellationToken::new(),
        )
        .await;
    (out.results.remove(0), out.denials.len())
}

fn block_text(block: &ToolResultBlock) -> String {
    block
        .content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn absolute_rule(dir: &Path) -> String {
    let text = dir.display().to_string().replace('\\', "/");
    let text = text.strip_prefix("//?/").unwrap_or(&text).to_owned();
    format!("//{}/**", text.strip_prefix('/').unwrap_or(&text))
}

#[tokio::test]
async fn spill_reading_back_without_a_prompt_ts_03041() {
    let w = world();
    let (callback, calls) = counting(true);
    let (block, _) = read(engine(&w, &[], Some(callback)), &w, &w.p).await;
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(block_text(&block), "spilled output P");
}

#[tokio::test]
async fn spill_a_deny_rule_still_wins_ts_03042() {
    let w = world();
    let rule = format!("Read({})", absolute_rule(&w.storage));
    let (block, denials) = read(engine(&w, &[(RuleBehavior::Deny, rule)], None), &w, &w.p).await;
    assert!(block.is_error);
    assert!(
        block_text(&block).contains("Permission denied"),
        "{}",
        block_text(&block)
    );
    assert_eq!(denials, 1, "the result lists the denial");
}

#[tokio::test]
async fn spill_other_paths_are_not_auto_allowed_ts_03043() {
    let w = world();
    let sneaky = w.p.parent().unwrap().join("..").join("other").join("x.txt");
    for target in [w.q.clone(), sneaky] {
        let (callback, calls) = counting(true);
        let (block, _) = read(engine(&w, &[], Some(callback)), &w, &target).await;
        assert_eq!(calls.load(Ordering::SeqCst), 1, "{}", target.display());
        assert!(
            block.is_error && block_text(&block).contains("denied"),
            "{}",
            target.display()
        );
    }
}

#[tokio::test]
async fn spill_an_ask_rule_does_not_stop_the_read_back_ts_03049() {
    let w = world();
    let (callback, calls) = counting(true);
    let (block, _) = read(
        engine(&w, &[(RuleBehavior::Ask, "Read".into())], Some(callback)),
        &w,
        &w.p,
    )
    .await;
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(block_text(&block), "spilled output P");
}

/// A row of C001-TS-0792: rules, target and outcome.
type Row<'a> = (Vec<(RuleBehavior, String)>, &'a Path, &'static str);

#[tokio::test]
async fn spill_step_1a_sits_between_deny_and_ask_ts_0792() {
    let w = world();
    let storage_rule = format!("Read({})", absolute_rule(&w.storage));
    let rows: Vec<Row<'_>> = vec![
        (vec![(RuleBehavior::Ask, "Read".into())], &w.p, "silent"),
        (
            vec![(RuleBehavior::Ask, storage_rule.clone())],
            &w.p,
            "silent",
        ),
        (
            vec![
                (RuleBehavior::Deny, storage_rule.clone()),
                (RuleBehavior::Ask, "Read".into()),
            ],
            &w.p,
            "denied",
        ),
        (vec![(RuleBehavior::Ask, "Read".into())], &w.q, "asked"),
    ];
    for (rules, target, expected) in rows {
        let (callback, calls) = counting(true);
        let (block, _) = read(engine(&w, &rules, Some(callback)), &w, target).await;
        let calls = calls.load(Ordering::SeqCst);
        let seen = match (block.is_error, calls) {
            (false, 0) => "silent",
            (true, 0) => "denied",
            (true, 1) => "asked",
            other => panic!("{other:?}"),
        };
        assert_eq!(seen, expected, "{rules:?}");
    }
}
