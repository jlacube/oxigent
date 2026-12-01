//! C001-T-043: the permission engine in the decision order of C001-REQ-0715. Scenarios
//! C001-TS-0724, C001-TS-0725, C001-TS-0726, C001-TS-0727, C001-TS-0731, C001-TS-0782,
//! C001-TS-0783, C001-TS-03028, C001-TS-01008 and C001-TS-03011, with stub tools under the
//! built-in names (`60-test-plan.md` §8 rule 3); module level: the stage order per example row of
//! C001-TS-0723 and C001-TS-0730 with the ask outcome as a value (C001-T-119 runs those two as
//! written, with the callback of C001-T-045).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use common::{
    Behavior, Echo, Fixture, call, collect, prompt, response, result_of, result_text,
    results_of_request, spec_fixtures, spec_with, text,
};
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, Outcome, PermissionEngine};
use oxigent_core::permission::gate::{
    CallbackDecision, CallbackRequest, GateCallback, GateDecision, GateRequest, PermissionGate,
};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::session::{start_client, start_query};
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{Message, PermissionMode, RuleBehavior, SessionId, SystemMessage};
use serde_json::{Value, json};

/// A fresh project directory with `src/a.rs`, `notes.txt` and `docs/`.
fn project(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "oxigent-order-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("src").join("a.rs"), "fn a() {}").unwrap();
    std::fs::write(root.join("notes.txt"), "notes").unwrap();
    std::fs::canonicalize(&root).unwrap()
}

fn engine(
    cwd: &Path,
    rules: &[(RuleBehavior, &str)],
    mode: PermissionMode,
    callback: Option<GateCallback>,
) -> PermissionEngine {
    let mut set = RuleSet::new();
    for (behavior, text) in rules {
        set.add_text(Layer::Options, *behavior, text, &Diagnostics::disabled())
            .unwrap();
    }
    PermissionEngine::new(EngineConfig {
        rules: set,
        dirs: WorkingDirs::new(DirForms::of(cwd, cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(mode, true)),
        cwd: cwd.to_path_buf(),
        home: None,
        callback,
        diagnostics: Diagnostics::disabled(),
    })
}

fn path_input(path: &Path) -> Value {
    json!({"file_path": path.to_string_lossy()})
}

fn is_deny(outcome: &Outcome, naming: &str) -> bool {
    matches!(outcome, Outcome::Deny(reason) if reason.contains(naming))
}

const ALLOW: RuleBehavior = RuleBehavior::Allow;
const ASK: RuleBehavior = RuleBehavior::Ask;
const DENY: RuleBehavior = RuleBehavior::Deny;
const DEFAULT: PermissionMode = PermissionMode::Default;

// ---- module level: the stage order -------------------------------------------------------------

#[test]
fn decision_order_stages_per_row_ts_0723() {
    let p = project("ts0723");
    let bash = |c: &str| json!({"command": c});
    type Row<'a> = (
        PermissionMode,
        Vec<(RuleBehavior, &'a str)>,
        &'a str,
        Value,
        &'a str,
    );
    let rows: Vec<Row> = vec![
        (
            DEFAULT,
            vec![(DENY, "Bash(git *)"), (ALLOW, "Bash(git status)")],
            "Bash",
            bash("git status"),
            "deny",
        ),
        (
            DEFAULT,
            vec![(ASK, "Bash(git push *)"), (ALLOW, "Bash(git push *)")],
            "Bash",
            bash("git push origin main"),
            "ask",
        ),
        (
            PermissionMode::AcceptEdits,
            vec![(ASK, "Edit(/src/**)")],
            "Edit",
            path_input(&p.join("src").join("a.rs")),
            "ask",
        ),
        (
            DEFAULT,
            vec![(ALLOW, "Bash(make release)")],
            "Bash",
            bash("make release"),
            "allow",
        ),
        (
            DEFAULT,
            vec![(DENY, "Read(/notes.txt)")],
            "Read",
            path_input(&p.join("notes.txt")),
            "deny",
        ),
        (
            DEFAULT,
            vec![],
            "Read",
            path_input(&p.join("notes.txt")),
            "allow",
        ),
        (DEFAULT, vec![], "Bash", bash("make release"), "ask"),
    ];
    for (mode, rules, tool, input, expected) in rows {
        let outcome = engine(&p, &rules, mode.clone(), None).decide(tool, &input);
        let got = match outcome {
            Outcome::Allow => "allow",
            Outcome::Deny(_) => "deny",
            Outcome::Ask(_) => "ask",
        };
        assert_eq!(got, expected, "{mode:?} {rules:?} {tool} {input}");
    }
}

#[test]
fn decision_order_edit_rules_govern_both_file_writing_tools_ts_0730() {
    let p = project("ts0730");
    let new = path_input(&p.join("src").join("new.rs"));
    let allow = engine(&p, &[(ALLOW, "Edit(/src/**)")], DEFAULT, None);
    assert_eq!(allow.decide("Write", &new), Outcome::Allow);
    let deny = engine(&p, &[(DENY, "Edit(/src/**)")], DEFAULT, None);
    assert!(is_deny(&deny.decide("Write", &new), "Edit(/src/**)"));
    assert!(is_deny(&deny.decide("Edit", &new), "Edit(/src/**)"));
}

#[test]
fn decision_order_read_deny_blocks_edit_and_write_ts_0731() {
    let p = project("ts0731");
    std::fs::write(p.join(".env"), "SECRET=1").unwrap();
    let e = engine(
        &p,
        &[(DENY, "Read(/.env)")],
        PermissionMode::AcceptEdits,
        None,
    );
    for tool in ["Write", "Edit"] {
        assert!(
            is_deny(&e.decide(tool, &path_input(&p.join(".env"))), "Read(/.env)"),
            "{tool}"
        );
    }
    assert_eq!(std::fs::read_to_string(p.join(".env")).unwrap(), "SECRET=1");
}

#[test]
fn decision_order_modes_and_protected_writes() {
    let p = project("modes");
    let inside = path_input(&p.join("src").join("b.rs"));
    let git = path_input(&p.join(".git").join("config"));
    let outside =
        json!({"file_path": std::env::temp_dir().join("oxigent-elsewhere.txt").to_string_lossy()});
    let accept = engine(&p, &[], PermissionMode::AcceptEdits, None);
    assert_eq!(accept.decide("Write", &inside), Outcome::Allow);
    assert!(
        matches!(accept.decide("Write", &git), Outcome::Ask(_)),
        "protected"
    );
    assert!(
        matches!(accept.decide("Write", &outside), Outcome::Ask(_)),
        "outside"
    );
    let bypass = engine(&p, &[], PermissionMode::BypassPermissions, None);
    assert_eq!(bypass.decide("Write", &git), Outcome::Allow);
    let bypass_deny = engine(
        &p,
        &[(DENY, "Edit(/.git/**)")],
        PermissionMode::BypassPermissions,
        None,
    );
    assert!(is_deny(
        &bypass_deny.decide("Write", &git),
        "Edit(/.git/**)"
    ));
    let allow_git = engine(&p, &[(ALLOW, "Edit(/.git/**)")], DEFAULT, None);
    assert!(
        matches!(allow_git.decide("Write", &git), Outcome::Ask(_)),
        "an allow rule does not lift protection"
    );
    // Bash: the strictest of the command and its file accesses (C001-IF-011 §4.6).
    let bash = |c: &str| json!({"command": c});
    assert_eq!(
        accept.decide("Bash", &bash("echo hi > out.txt")),
        Outcome::Allow
    );
    assert!(matches!(
        engine(&p, &[], DEFAULT, None).decide("Bash", &bash("echo hi > out.txt")),
        Outcome::Ask(_)
    ));
    assert!(matches!(
        accept.decide("Bash", &bash("echo x > .git/config")),
        Outcome::Ask(_)
    ));
    let secrets = engine(
        &p,
        &[(DENY, "Edit(/secrets/**)")],
        PermissionMode::AcceptEdits,
        None,
    );
    assert!(is_deny(
        &secrets.decide("Bash", &bash("cat notes.txt | tee secrets/k.txt")),
        "Edit(/secrets/**)"
    ));
    let env = engine(&p, &[(DENY, "Read(/.env)")], DEFAULT, None);
    assert!(is_deny(
        &env.decide("Bash", &bash("wc -l < .env")),
        "Read(/.env)"
    ));
    assert_eq!(
        engine(&p, &[], DEFAULT, None).decide("Bash", &bash("pwd && ls src | wc -l")),
        Outcome::Allow
    );
}

#[tokio::test]
async fn decision_order_the_ask_outcome_per_mode_and_callback() {
    let p = project("ask");
    let asked = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&asked);
    let callback: GateCallback = Arc::new(move |_r: CallbackRequest| {
        seen.fetch_add(1, Ordering::SeqCst);
        Box::pin(async {
            Ok(CallbackDecision::Allow {
                updated_input: None,
                updates: Vec::new(),
            })
        })
    });
    let request = || GateRequest {
        tool_name: "Bash".into(),
        input: json!({"command": "make release"}),
        tool_use_id: "t1".into(),
        session_id: SessionId::new_random(),
    };
    let with_callback = engine(&p, &[], DEFAULT, Some(Arc::clone(&callback)));
    assert!(matches!(
        with_callback.check(request()).await,
        GateDecision::Allow { .. }
    ));
    assert_eq!(asked.load(Ordering::SeqCst), 1, "the callback is asked");
    let dont_ask = engine(&p, &[], PermissionMode::DontAsk, Some(callback));
    assert!(
        matches!(dont_ask.check(request()).await, GateDecision::Deny { ref message, .. } if message.contains("dontAsk"))
    );
    assert_eq!(asked.load(Ordering::SeqCst), 1, "dontAsk never asks");
    let nobody = engine(&p, &[], DEFAULT, None);
    assert!(
        matches!(nobody.check(request()).await, GateDecision::Deny { ref message, .. } if message.contains("no permission callback"))
    );
    let failing: GateCallback = Arc::new(|_| Box::pin(async { Err("down".to_owned()) }));
    let failed = engine(&p, &[], DEFAULT, Some(failing));
    assert!(
        matches!(failed.check(request()).await, GateDecision::Deny { ref message, .. } if message.contains("down"))
    );
}

// ---- tool definitions ------------------------------------------------------------------------

/// The definitions the facade sends: those of the selected tools that no bare deny rule removes.
fn visible(names: &[&str], rules: &[(RuleBehavior, &str)]) -> Vec<String> {
    let mut set = RuleSet::new();
    for (behavior, text) in rules {
        set.add_text(Layer::Options, *behavior, text, &Diagnostics::disabled())
            .unwrap();
    }
    names
        .iter()
        .filter(|n| !set.removes_tool(n))
        .map(|n| (*n).to_owned())
        .collect()
}

const BUILT_IN: [&str; 8] = [
    "Read",
    "Write",
    "Edit",
    "Glob",
    "Grep",
    "Bash",
    "WebFetch",
    "WebSearch",
];

#[test]
fn decision_order_tool_definitions_under_deny_rules_ts_0725_ts_0727_ts_03028() {
    assert!(!visible(&BUILT_IN, &[(DENY, "WebSearch")]).contains(&"WebSearch".to_owned()));
    assert!(
        visible(&BUILT_IN, &[(DENY, "WebFetch(domain:example.com)")])
            .contains(&"WebFetch".to_owned())
    );
    assert_eq!(
        visible(&BUILT_IN, &[(ALLOW, "Bash(make release)")]),
        BUILT_IN,
        "allow rules are no whitelist"
    );
    assert_eq!(
        visible(&["Read"], &[(ALLOW, "Bash(git status)"), (ALLOW, "Write")]),
        ["Read"],
        "allow rules add no tool"
    );
    assert!(visible(&BUILT_IN, &[(DENY, "*")]).is_empty());
}

// ---- scenarios through the session -----------------------------------------------------------

/// A spec whose gate is the engine over a project directory.
fn spec_engine(tools: &[Echo], gate: PermissionEngine) -> oxigent_core::session::SessionSpec {
    let mut spec = spec_with(tools);
    spec.gate = Arc::new(gate);
    spec
}

#[tokio::test]
async fn decision_order_two_denied_calls_give_two_error_results_ts_0724() {
    let p = project("ts0724");
    let write = Echo::new("Write");
    let a = p.join("docs").join("a.md");
    let b = p.join("docs").join("b.md");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            call("t1", "Write", path_input(&a)),
            call("t2", "Write", path_input(&b)),
        ],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let mock = Arc::new(mock);
    let gate = engine(&p, &[(DENY, "Edit(/docs/**)")], DEFAULT, None);
    let messages = collect(start_query(
        spec_engine(std::slice::from_ref(&write), gate),
        mock.clone(),
        prompt("Go"),
    ))
    .await;
    let results = results_of_request(&mock, 1);
    assert_eq!(results.len(), 2, "one error result per tool-use ID");
    for (block, id) in results.iter().zip(["t1", "t2"]) {
        assert_eq!(block["tool_use_id"], id);
        assert_eq!(block["is_error"], true);
        assert!(result_text(block).contains("Edit(/docs/**)"), "{block}");
    }
    assert_eq!(write.calls(), 0);
    assert!(!a.exists() && !b.exists());
    assert_eq!(result_of(&messages).permission_denials.len(), 2);
}

#[tokio::test]
async fn decision_order_a_removed_tool_called_anyway_is_denied_ts_0726() {
    let p = project("ts0726");
    let search = Echo::new("WebSearch");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("t1", "WebSearch", json!({"query": "rust async"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("ok")], "end_turn"));
    let mock = Arc::new(mock);
    let gate = engine(&p, &[(DENY, "WebSearch")], DEFAULT, None);
    collect(start_query(
        spec_engine(std::slice::from_ref(&search), gate),
        mock.clone(),
        prompt("Search"),
    ))
    .await;
    assert_eq!(search.calls(), 0, "no request leaves");
    assert_eq!(results_of_request(&mock, 1)[0]["is_error"], true);
}

#[tokio::test]
async fn decision_order_permission_denied_message_fields_ts_0782() {
    let p = project("ts0782");
    let bash = Echo::new("Bash");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("toolu_07", "Bash", json!({"command": "rm -rf build"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("ok")], "end_turn"));
    let gate = engine(&p, &[(DENY, "Bash(rm *)")], DEFAULT, None);
    let messages = collect(start_query(
        spec_engine(std::slice::from_ref(&bash), gate),
        Arc::new(mock),
        prompt("Clean"),
    ))
    .await;
    let denied: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            Message::System(SystemMessage::PermissionDenied(d)) => Some(d),
            _ => None,
        })
        .collect();
    assert_eq!(denied.len(), 1);
    assert_eq!(denied[0].tool_name, "Bash");
    assert_eq!(denied[0].tool_use_id, "toolu_07");
    assert_eq!(denied[0].tool_input, json!({"command": "rm -rf build"}));
    assert!(
        denied[0].reason.contains("Bash(rm *)"),
        "{}",
        denied[0].reason
    );
    assert_eq!(bash.calls(), 0);
}

#[tokio::test]
async fn decision_order_denials_are_listed_per_turn_ts_0783() {
    let p = project("ts0783");
    let bash = Echo::new("Bash");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            call("t1", "Bash", json!({"command": "rm a"})),
            call("t2", "Bash", json!({"command": "rm b"})),
        ],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("both denied")], "end_turn"));
    mock.push(response("msg_3", &[text("turn 2")], "end_turn"));
    let gate = engine(&p, &[(DENY, "Bash(rm *)")], DEFAULT, None);
    let (handle, stream) = start_client(
        spec_engine(std::slice::from_ref(&bash), gate),
        Arc::new(mock),
    );
    // Turn 2 is sent after turn 1's result, so the two are separate turns.
    let mut stream = stream;
    let mut results = Vec::new();
    for turn in ["turn 1", "turn 2"] {
        handle.send(turn).await.unwrap();
        while let Some(message) = futures_util::StreamExt::next(&mut stream).await {
            if let Message::Result(r) = message {
                results.push(r);
                break;
            }
        }
    }
    handle.close().await;
    assert_eq!(results.len(), 2);
    let denials = &results[0].permission_denials;
    assert_eq!(denials.len(), 2);
    assert_eq!(denials[0].tool_use_id, "t1");
    assert_eq!(denials[1].tool_input, json!({"command": "rm b"}));
    assert!(
        denials
            .iter()
            .all(|d| d.tool_name == "Bash" && d.reason.contains("Bash(rm *)"))
    );
    assert!(results[1].permission_denials.is_empty());
}

#[tokio::test]
async fn decision_order_a_denied_call_is_not_run_ts_01008() {
    let p = project("ts01008");
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("toolu_02", "echo", json!({"text": "ping"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Denied")], "end_turn"));
    let mock = Arc::new(mock);
    let gate = engine(&p, &[(DENY, "echo")], DEFAULT, None);
    let messages = collect(start_query(
        spec_engine(std::slice::from_ref(&echo), gate),
        mock.clone(),
        prompt("Ping the tool"),
    ))
    .await;
    assert_eq!(echo.calls(), 0);
    let result = &results_of_request(&mock, 1)[0];
    assert_eq!(result["tool_use_id"], "toolu_02");
    assert_eq!(result["is_error"], true);
    let denials = &result_of(&messages).permission_denials;
    assert_eq!(denials.len(), 1);
    assert_eq!(denials[0].tool_name, "echo");
}

#[tokio::test]
async fn decision_order_valid_but_denied_by_a_rule_ts_03011() {
    let p = project("ts03011");
    let lookup = Fixture::lookup_order(Behavior::Lookup);
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("toolu_04", "lookup_order", json!({"order_id": "7"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Denied")], "end_turn"));
    let mock = Arc::new(mock);
    let mut spec = spec_fixtures(std::slice::from_ref(&lookup));
    spec.gate = Arc::new(engine(&p, &[(DENY, "lookup_order")], DEFAULT, None));
    let messages = collect(start_query(spec, mock.clone(), prompt("Find order 7"))).await;
    assert_eq!(
        lookup.runs.lock().unwrap().len(),
        0,
        "the handler ran 0 times"
    );
    let result = &results_of_request(&mock, 1)[0];
    assert_eq!(result["tool_use_id"], "toolu_04");
    assert_eq!(result["is_error"], true);
    assert_eq!(
        result_of(&messages).permission_denials[0].tool_name,
        "lookup_order"
    );
}

// ---- C001-T-119: C001-TS-0723 and C001-TS-0730 as written ----------------------------------------

use common::settings::{Opts, Project as SettingsProject, Seen, observe, recording_deny};

#[tokio::test]
async fn decision_order_as_written_ts_0723() {
    type Row = (
        PermissionMode,
        Vec<(RuleBehavior, &'static str)>,
        &'static str,
        &'static str,
        Seen,
    );
    let rows: Vec<Row> = vec![
        (
            DEFAULT,
            vec![(DENY, "Bash(git *)"), (ALLOW, "Bash(git status)")],
            "Bash",
            "git status",
            Seen::Denied,
        ),
        (
            DEFAULT,
            vec![(ASK, "Bash(git push *)"), (ALLOW, "Bash(git push *)")],
            "Bash",
            "git push origin main",
            Seen::Asked,
        ),
        (
            PermissionMode::AcceptEdits,
            vec![(ASK, "Edit(/src/**)")],
            "Edit",
            "src/a.rs",
            Seen::Asked,
        ),
        (
            DEFAULT,
            vec![(ALLOW, "Bash(make release)")],
            "Bash",
            "make release",
            Seen::Silent,
        ),
        (
            DEFAULT,
            vec![(DENY, "Read(/notes.txt)")],
            "Read",
            "notes.txt",
            Seen::Denied,
        ),
        (DEFAULT, vec![], "Read", "notes.txt", Seen::Silent),
        (DEFAULT, vec![], "Bash", "make release", Seen::Asked),
    ];
    for (mode, rules, tool, arg, expected) in rows {
        let p = SettingsProject::new("ts0723");
        std::fs::create_dir_all(p.cwd.join("src")).unwrap();
        std::fs::write(p.cwd.join("notes.txt"), "n").unwrap();
        // Every rule of the row comes through the query options.
        let o = Opts {
            rules: rules.iter().map(|(b, t)| (*b, (*t).to_owned())).collect(),
            mode: Some(mode.clone()),
            ..Opts::default()
        };
        let (callback, asked) = recording_deny();
        let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
        let input = if tool == "Bash" {
            json!({"command": arg})
        } else {
            path_input(&p.cwd.join(arg))
        };
        assert_eq!(
            observe(s.engine, &asked, tool, input).await,
            expected,
            "{mode:?} {rules:?} {tool} {arg}"
        );
    }
}

#[tokio::test]
async fn decision_order_edit_rules_as_written_ts_0730() {
    for (behavior, tool, expected) in [
        (ALLOW, "Write", Seen::Silent),
        (DENY, "Write", Seen::Denied),
        (DENY, "Edit", Seen::Denied),
    ] {
        let p = SettingsProject::new("ts0730");
        let o = Opts {
            rules: vec![(behavior, "Edit(/src/**)".to_owned())],
            ..Opts::default()
        };
        let (callback, asked) = recording_deny();
        let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
        assert_eq!(
            observe(
                s.engine,
                &asked,
                tool,
                path_input(&p.cwd.join("src").join("new.rs"))
            )
            .await,
            expected,
            "{behavior:?} {tool}"
        );
    }
}
