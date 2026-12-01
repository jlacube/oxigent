//! C001-TC-040, module level (C001-T-042): the outcome per mode and call kind, the bypass
//! conditions and the switch rules (C001-REQ-0701 to C001-REQ-0713). C001-TS-0701 and
//! C001-TS-0719 run in `crates/oxigent/tests/permission_modes.rs`, which drives the options and
//! `Client`; C001-T-121 adds the other scenarios as written to this file, C001-TS-0714 with the
//! `linux_root_` prefix that the `test-linux-root` job selects.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_core::permission::mode::{
    AskResolution, ModeCall, ModeRefusal, ModeState, ask_resolution, check_mode, mode_approves,
};
use oxigent_core::permission::root::running_as_root;
use oxigent_protocol::PermissionMode as M;

const EDIT_INSIDE: ModeCall = ModeCall::FileEdit {
    inside: true,
    protected: false,
};
const EDIT_OUTSIDE: ModeCall = ModeCall::FileEdit {
    inside: false,
    protected: false,
};
const EDIT_PROTECTED: ModeCall = ModeCall::FileEdit {
    inside: true,
    protected: true,
};

#[test]
fn modes_outcome_per_mode_and_call_kind() {
    // (mode, call) -> approved before the ask outcome, once no deny or ask rule matched.
    let rows = [
        (M::Default, EDIT_INSIDE, false),
        (M::Default, ModeCall::Other, false),
        (M::AcceptEdits, EDIT_INSIDE, true),
        (M::AcceptEdits, EDIT_OUTSIDE, false),
        (M::AcceptEdits, EDIT_PROTECTED, false),
        (M::AcceptEdits, ModeCall::Other, false),
        (M::DontAsk, EDIT_INSIDE, false),
        (M::DontAsk, ModeCall::Other, false),
        (M::BypassPermissions, EDIT_INSIDE, true),
        (M::BypassPermissions, EDIT_OUTSIDE, true),
        (M::BypassPermissions, EDIT_PROTECTED, true),
        (M::BypassPermissions, ModeCall::Other, true),
    ];
    for (mode, call, approved) in rows {
        assert_eq!(mode_approves(&mode, call), approved, "{mode:?} {call:?}");
    }
}

#[test]
fn modes_the_ask_outcome_per_mode() {
    // C001-REQ-0703, C001-REQ-0705.
    for mode in [M::Default, M::AcceptEdits, M::BypassPermissions] {
        assert_eq!(
            ask_resolution(&mode, true),
            AskResolution::Callback,
            "{mode:?}"
        );
        assert_eq!(
            ask_resolution(&mode, false),
            AskResolution::Deny,
            "{mode:?}: nobody to ask"
        );
    }
    assert_eq!(ask_resolution(&M::DontAsk, true), AskResolution::Deny);
    assert_eq!(ask_resolution(&M::DontAsk, false), AskResolution::Deny);
}

#[test]
fn modes_bypass_conditions() {
    // C001-REQ-0701, C001-REQ-0707, C001-REQ-0708.
    for mode in [M::Default, M::AcceptEdits, M::DontAsk] {
        for (opt_in, root) in [(false, false), (true, true)] {
            assert_eq!(check_mode(&mode, opt_in, root), Ok(()), "{mode:?}");
        }
    }
    assert_eq!(
        check_mode(&M::BypassPermissions, false, false),
        Err(ModeRefusal::NoOptIn)
    );
    assert_eq!(
        check_mode(&M::BypassPermissions, false, true),
        Err(ModeRefusal::NoOptIn)
    );
    assert_eq!(
        check_mode(&M::BypassPermissions, true, true),
        Err(ModeRefusal::RunningAsRoot)
    );
    assert_eq!(check_mode(&M::BypassPermissions, true, false), Ok(()));
    assert_eq!(
        check_mode(&M::Other("plan".to_owned()), true, false),
        Err(ModeRefusal::Unsupported("plan".to_owned()))
    );
}

#[test]
fn modes_switch_rules() {
    // C001-REQ-0710, C001-REQ-0711, C001-REQ-0713.
    let state = ModeState::new(M::Default, false);
    assert_eq!(state.current(), M::Default);
    assert_eq!(state.set(M::AcceptEdits), Ok((M::AcceptEdits, true)));
    assert_eq!(
        state.current(),
        M::AcceptEdits,
        "later checks see the new mode"
    );
    assert_eq!(
        state.set(M::AcceptEdits),
        Ok((M::AcceptEdits, false)),
        "no change"
    );
    assert_eq!(state.set(M::BypassPermissions), Err(ModeRefusal::NoOptIn));
    assert_eq!(
        state.current(),
        M::AcceptEdits,
        "a refused switch keeps the mode"
    );
    assert!(state.set(M::Other("plan".to_owned())).is_err());
    assert_eq!(state.current(), M::AcceptEdits);

    let opted_in = ModeState::new(M::Default, true);
    let switched = opted_in.set(M::BypassPermissions);
    if running_as_root() {
        assert_eq!(switched, Err(ModeRefusal::RunningAsRoot));
        assert_eq!(opted_in.current(), M::Default);
    } else {
        assert_eq!(switched, Ok((M::BypassPermissions, true)));
    }
}

#[test]
fn modes_running_as_root_is_false_off_unix() {
    if cfg!(windows) {
        assert!(!running_as_root());
    }
}

/// Root-gated module test (C001-T-042 step 4): selected by the `test-linux-root` job, which runs
/// as user ID 0; elsewhere it returns with a printed reason.
#[test]
fn linux_root_bypass_is_refused_as_root() {
    if !cfg!(target_os = "linux") || !running_as_root() {
        eprintln!("skipped: needs Linux and user ID 0 (the test-linux-root job)");
        return;
    }
    assert_eq!(
        check_mode(&M::BypassPermissions, true, running_as_root()),
        Err(ModeRefusal::RunningAsRoot)
    );
    let state = ModeState::new(M::Default, true);
    assert_eq!(
        state.set(M::BypassPermissions),
        Err(ModeRefusal::RunningAsRoot)
    );
    assert_eq!(state.current(), M::Default);
}

// ---- C001-T-121: the C001-TC-040 scenarios as written ---------------------------------------------
// Stub tools under the built-in names (`60-test-plan.md` §8 rule 3). "An open Client" is the
// core session the facade's `Client` wraps: `start_client`, with the mode changed the way
// `Client::set_permission_mode` does (the shared `ModeState`, then a status message). The
// scenarios that fail at query start (C001-TS-0702, C001-TS-0713, C001-TS-0714) need the options
// and run in `crates/oxigent/tests/permission_modes.rs`.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::settings::{Opts, Project, Seen, observe, observe_text, recording_deny, temp};
use common::{Behavior, Fixture, call, response, spec_fixtures, text};
use futures_util::StreamExt;
use oxigent_core::permission::gate::{CallbackDecision, GateCallback};
use oxigent_core::session::{SessionHandle, start_client};
use oxigent_core::settings::sources::Source;
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{
    Diagnostic, Message, PermissionUpdate, PermissionUpdateKind, RuleBehavior, SystemMessage,
    UpdateDestination,
};
use serde_json::{Value, json};

fn rules(list: &[(RuleBehavior, &str)]) -> Vec<(RuleBehavior, String)> {
    list.iter().map(|(b, t)| (*b, (*t).to_owned())).collect()
}

fn project() -> Project {
    let p = Project::new("modes");
    for dir in ["src", "secrets", ".git/hooks", ".claude", "build"] {
        std::fs::create_dir_all(p.cwd.join(dir)).unwrap();
    }
    std::fs::write(p.cwd.join(".git/config"), "[core]").unwrap();
    std::fs::write(p.cwd.join(".claude/settings.json"), "{}").unwrap();
    p
}

fn write(path: &std::path::Path) -> Value {
    json!({"file_path": path.to_string_lossy(), "content": "new"})
}

fn bash(command: &str) -> Value {
    json!({"command": command})
}

async fn one(
    p: &Project,
    opts: &Opts,
    sources: &[Source],
    callback: bool,
    tool: &'static str,
    input: Value,
) -> Seen {
    let (handler, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        sources,
        true,
        None,
        callback.then_some(handler),
        opts,
    );
    observe(s.engine, &asked, tool, input).await
}

fn opts(mode: Option<M>, list: &[(RuleBehavior, &str)]) -> Opts {
    Opts {
        rules: rules(list),
        mode,
        ..Opts::default()
    }
}

fn bypass_warnings(log: &[Diagnostic]) -> usize {
    log.iter()
        .filter(|d| d.code.as_deref() == Some("settings.bypass_ignored"))
        .count()
}

#[tokio::test]
async fn modes_scenario_mode_in_effect_when_the_options_set_none_ts_0703() {
    for (file, sources, expected) in [
        (json!({}), vec![Source::User], Seen::Asked),
        (
            json!({"permissions": {"defaultMode": "acceptEdits"}}),
            vec![],
            Seen::Asked,
        ),
        (
            json!({"permissions": {"defaultMode": "acceptEdits"}}),
            vec![Source::User],
            Seen::Silent,
        ),
    ] {
        let p = project();
        p.user(file.clone());
        let target = p.cwd.join("src").join("new.rs");
        assert_eq!(
            one(
                &p,
                &Opts::default(),
                &sources,
                true,
                "Write",
                write(&target)
            )
            .await,
            expected,
            "{file} {sources:?}"
        );
    }
}

#[tokio::test]
async fn modes_scenario_ask_without_a_callback_denies_in_every_mode_ts_0704() {
    for (mode, list, tool, input) in [
        (M::Default, vec![], "Bash", bash("rm -rf build")),
        (
            M::AcceptEdits,
            vec![],
            "WebFetch",
            json!({"url": "https://example.com/", "prompt": "x"}),
        ),
        (
            M::BypassPermissions,
            vec![(RuleBehavior::Ask, "Bash(git push *)")],
            "Bash",
            bash("git push origin main"),
        ),
    ] {
        let p = project();
        let (_, asked) = recording_deny();
        let s = p.start_with(
            &p.cwd,
            &[],
            true,
            None,
            None,
            &opts(Some(mode.clone()), &list),
        );
        let (seen, text) = observe_text(s.engine, &asked, tool, input).await;
        assert_eq!(seen, Seen::Denied, "{mode:?}");
        assert!(
            text.contains("no permission callback is registered"),
            "{mode:?}: {text}"
        );
    }
}

#[tokio::test]
async fn modes_scenario_accept_edits_outside_or_protected_ts_0706() {
    let p = project();
    let etc = temp("ts0706-etc");
    let other = temp("ts0706-other");
    std::fs::write(etc.join("hosts"), "hosts").unwrap();
    std::fs::write(other.join("a.txt"), "a").unwrap();
    for path in [
        etc.join("hosts"),
        other.join("a.txt"),
        p.cwd.join(".git/config"),
        p.cwd.join(".claude/settings.json"),
    ] {
        let before = std::fs::read(&path).unwrap();
        assert_eq!(
            one(
                &p,
                &opts(Some(M::AcceptEdits), &[]),
                &[],
                true,
                "Write",
                write(&path)
            )
            .await,
            Seen::Asked,
            "{}",
            path.display()
        );
        assert_eq!(std::fs::read(&path).unwrap(), before, "unchanged");
    }
}

#[tokio::test]
async fn modes_scenario_accept_edits_does_not_approve_web_calls_ts_0707() {
    let p = project();
    for (tool, input) in [
        (
            "WebFetch",
            json!({"url": "https://example.com/", "prompt": "x"}),
        ),
        ("WebSearch", json!({"query": "rust async"})),
    ] {
        assert_eq!(
            one(&p, &opts(Some(M::AcceptEdits), &[]), &[], true, tool, input).await,
            Seen::Asked,
            "{tool}"
        );
    }
}

#[tokio::test]
async fn modes_scenario_a_deny_rule_wins_over_accept_edits_ts_0708() {
    let p = project();
    let key = p.cwd.join("secrets").join("key.txt");
    let o = opts(
        Some(M::AcceptEdits),
        &[(RuleBehavior::Deny, "Edit(/secrets/**)")],
    );
    assert_eq!(
        one(&p, &o, &[], true, "Write", write(&key)).await,
        Seen::Denied
    );
    assert!(!key.exists());
}

#[tokio::test]
async fn modes_scenario_dont_ask_ts_0709_ts_0710() {
    let p = project();
    // C001-TS-0709: denied, 0 callback calls (Seen::Denied means the callback was not called).
    assert_eq!(
        one(
            &p,
            &opts(Some(M::DontAsk), &[]),
            &[],
            true,
            "Bash",
            bash("make release")
        )
        .await,
        Seen::Denied
    );
    // C001-TS-0710.
    let o = opts(
        Some(M::DontAsk),
        &[(RuleBehavior::Allow, "Bash(make release)")],
    );
    assert_eq!(
        one(&p, &o, &[], true, "Bash", bash("make release")).await,
        Seen::Silent
    );
}

#[tokio::test]
async fn modes_scenario_bypass_approves_unruled_calls_ts_0711() {
    let p = project();
    let other = temp("ts0711-other");
    for (tool, input) in [
        ("Bash", bash("make release")),
        ("Write", write(&other.join("out.txt"))),
        ("Write", write(&p.cwd.join(".git/hooks/pre-commit"))),
    ] {
        let shown = input.to_string();
        assert_eq!(
            one(
                &p,
                &opts(Some(M::BypassPermissions), &[]),
                &[],
                true,
                tool,
                input
            )
            .await,
            Seen::Silent,
            "{shown}"
        );
    }
}

#[tokio::test]
async fn modes_scenario_deny_and_ask_rules_apply_in_bypass_ts_0712() {
    let p = project();
    for (behavior, rule, command, expected) in [
        (
            RuleBehavior::Deny,
            "Bash(rm *)",
            "rm -rf build",
            Seen::Denied,
        ),
        (
            RuleBehavior::Ask,
            "Bash(git push *)",
            "git push origin main",
            Seen::Asked,
        ),
    ] {
        let o = opts(Some(M::BypassPermissions), &[(behavior, rule)]);
        assert_eq!(
            one(&p, &o, &[], true, "Bash", bash(command)).await,
            expected,
            "{rule}"
        );
    }
}

#[tokio::test]
async fn modes_scenario_bypass_from_a_project_level_file_never_applies_ts_0715() {
    for file in ["settings.json", "settings.local.json", "saved"] {
        let p = project();
        let bypass = json!({"permissions": {"defaultMode": "bypassPermissions"}});
        match file {
            "saved" => p.saved(bypass),
            "settings.json" => p.project(bypass),
            _ => p.local(bypass),
        };
        let (handler, asked) = recording_deny();
        let s = p.start_with(
            &p.cwd,
            &[Source::Project, Source::Local],
            true,
            None,
            Some(handler),
            &Opts::default(),
        );
        let log = Arc::clone(&s.log);
        assert_eq!(
            observe(s.engine, &asked, "Bash", bash("make release")).await,
            Seen::Asked,
            "{file}"
        );
        assert_eq!(bypass_warnings(&log.lock().unwrap()), 1, "{file}");
    }
}

#[tokio::test]
async fn modes_scenario_bypass_from_the_user_file_needs_the_opt_in_ts_0716() {
    for (no_opt_in, expected, warnings) in [(true, Seen::Asked, 1), (false, Seen::Silent, 0)] {
        let p = project();
        p.user(json!({"permissions": {"defaultMode": "bypassPermissions"}}));
        let (handler, asked) = recording_deny();
        let o = Opts {
            no_opt_in,
            ..Opts::default()
        };
        let s = p.start_with(&p.cwd, &[Source::User], true, None, Some(handler), &o);
        let log = Arc::clone(&s.log);
        assert_eq!(
            observe(s.engine, &asked, "Bash", bash("make release")).await,
            expected,
            "opt-in {}",
            !no_opt_in
        );
        assert_eq!(bypass_warnings(&log.lock().unwrap()), warnings);
    }
}

// ---- "An open Client": the core session with the shared mode ------------------------------------

struct Open {
    handle: SessionHandle,
    stream: oxigent_core::session::MessageStream,
    mode: Arc<oxigent_core::permission::mode::ModeState>,
}

impl Open {
    fn start(
        p: &Project,
        mode: M,
        callback: Option<GateCallback>,
        tools: &[Fixture],
        mock: MockModelClient,
    ) -> Self {
        let s = p.start_with(&p.cwd, &[], true, None, callback, &opts(Some(mode), &[]));
        let mut spec = spec_fixtures(tools);
        spec.gate = Arc::new(s.engine);
        let (handle, stream) = start_client(spec, Arc::new(mock));
        Self {
            handle,
            stream,
            mode: s.mode,
        }
    }

    /// `Client::set_permission_mode`: the shared mode, then the status message of a change.
    async fn set_mode(&self, mode: M) -> Result<M, oxigent_core::permission::mode::ModeRefusal> {
        let (mode, changed) = self.mode.set(mode)?;
        if changed {
            self.handle.announce_mode(mode.clone()).await.unwrap();
        }
        Ok(mode)
    }

    /// Reads the stream up to the next result; returns the messages read.
    async fn turn(&mut self) -> Vec<Message> {
        let mut seen = Vec::new();
        while let Some(m) = self.stream.next().await {
            let done = matches!(m, Message::Result(_));
            seen.push(m);
            if done {
                return seen;
            }
        }
        panic!("the session ended without a result");
    }
}

fn stub(name: &'static str) -> Fixture {
    Fixture::with(
        name,
        false,
        json!({"type": "object"}),
        Behavior::Content(
            vec![oxigent_protocol::ToolResultContent::Text { text: "ok".into() }],
            false,
        ),
    )
}

fn statuses(messages: &[Message]) -> Vec<Option<M>> {
    messages
        .iter()
        .filter_map(|m| match m {
            Message::System(SystemMessage::Status(s)) => Some(s.permission_mode.clone()),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn modes_scenario_a_new_mode_governs_the_next_turn_ts_0717() {
    let p = project();
    let tool = stub("Write");
    let mock = MockModelClient::new();
    mock.push(response("msg_1", &[text("turn 1")], "end_turn"));
    mock.push(response(
        "msg_2",
        &[call("t1", "Write", write(&p.cwd.join("src/a.rs")))],
        "tool_use",
    ));
    mock.push(response("msg_3", &[text("done")], "end_turn"));
    let (handler, asked) = recording_deny();
    let mut open = Open::start(
        &p,
        M::Default,
        Some(handler),
        std::slice::from_ref(&tool),
        mock,
    );
    open.handle.send("one").await.unwrap();
    open.turn().await;
    assert_eq!(open.set_mode(M::AcceptEdits).await.unwrap(), M::AcceptEdits);
    open.handle.send("two").await.unwrap();
    open.turn().await;
    assert_eq!(
        (tool.run_count(), asked.load(Ordering::SeqCst)),
        (1, 0),
        "runs silently"
    );
}

#[tokio::test]
async fn modes_scenario_a_waiting_check_keeps_its_course_ts_0718() {
    let p = project();
    let tool = stub("Bash");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("t1", "Bash", bash("make a"))],
        "tool_use",
    ));
    mock.push(response(
        "msg_2",
        &[call("t2", "Bash", bash("make b"))],
        "tool_use",
    ));
    mock.push(response("msg_3", &[text("done")], "end_turn"));
    let calls = Arc::new(AtomicUsize::new(0));
    let release = Arc::new(tokio::sync::Notify::new());
    let (count, gate) = (Arc::clone(&calls), Arc::clone(&release));
    let handler: GateCallback = Arc::new(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        let gate = Arc::clone(&gate);
        Box::pin(async move {
            gate.notified().await;
            Ok(CallbackDecision::Allow {
                updated_input: None,
                updates: Vec::new(),
            })
        })
    });
    let mut open = Open::start(
        &p,
        M::Default,
        Some(handler),
        std::slice::from_ref(&tool),
        mock,
    );
    open.handle.send("go").await.unwrap();
    while calls.load(Ordering::SeqCst) == 0 {
        tokio::task::yield_now().await;
    }
    assert_eq!(open.set_mode(M::DontAsk).await.unwrap(), M::DontAsk);
    release.notify_one();
    open.turn().await;
    let runs: Vec<String> = tool
        .runs
        .lock()
        .unwrap()
        .iter()
        .map(|r| r.0.clone())
        .collect();
    assert_eq!(runs, ["t1"], "make a (t1) runs, make b (t2) does not");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "no second callback call");
}

#[tokio::test]
async fn modes_scenario_a_status_message_carries_the_new_mode_ts_0720() {
    // Row 1: the application requests the mode.
    let p = project();
    let mut open = Open::start(&p, M::Default, None, &[], {
        let mock = MockModelClient::new();
        mock.push(response("msg_1", &[text("hi")], "end_turn"));
        mock
    });
    open.set_mode(M::AcceptEdits).await.unwrap();
    open.handle.send("hi").await.unwrap();
    assert_eq!(statuses(&open.turn().await), [Some(M::AcceptEdits)]);
    // Row 2: the callback answers allow with a set-mode update (session).
    let p = project();
    let tool = stub("Bash");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("t1", "Bash", bash("make release"))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let handler: GateCallback = Arc::new(|_| {
        Box::pin(async {
            Ok(CallbackDecision::Allow {
                updated_input: None,
                updates: vec![PermissionUpdate::new(
                    PermissionUpdateKind::SetMode {
                        mode: M::AcceptEdits,
                    },
                    UpdateDestination::Session,
                )],
            })
        })
    });
    let mut open = Open::start(
        &p,
        M::Default,
        Some(handler),
        std::slice::from_ref(&tool),
        mock,
    );
    open.handle.send("go").await.unwrap();
    assert_eq!(statuses(&open.turn().await), [Some(M::AcceptEdits)]);
    assert_eq!(open.mode.current(), M::AcceptEdits);
}

#[tokio::test]
async fn modes_scenario_refused_switch_to_bypass_ts_0721() {
    // Row 1: without the opt-in (the root row runs as linux_root_ below).
    let p = project();
    refused_switch(
        &p,
        true,
        oxigent_core::permission::mode::ModeRefusal::NoOptIn,
    )
    .await;
}

#[tokio::test]
async fn linux_root_modes_scenario_refused_switch_as_root_ts_0721() {
    if !running_as_root() {
        eprintln!(
            "not running as user ID 0: the root row of C001-TS-0721 runs in the test-linux-root job"
        );
        return;
    }
    let p = project();
    refused_switch(
        &p,
        false,
        oxigent_core::permission::mode::ModeRefusal::RunningAsRoot,
    )
    .await;
}

async fn refused_switch(
    p: &Project,
    no_opt_in: bool,
    refusal: oxigent_core::permission::mode::ModeRefusal,
) {
    let tool = stub("Bash");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[call("t1", "Bash", bash("make release"))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let (handler, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        &[],
        true,
        None,
        Some(handler),
        &Opts {
            mode: Some(M::AcceptEdits),
            no_opt_in,
            ..Opts::default()
        },
    );
    let mut spec = spec_fixtures(std::slice::from_ref(&tool));
    spec.gate = Arc::new(s.engine);
    let (handle, stream) = start_client(spec, Arc::new(mock));
    let mut open = Open {
        handle,
        stream,
        mode: s.mode,
    };
    assert_eq!(
        open.set_mode(M::BypassPermissions).await.unwrap_err(),
        refusal
    );
    open.handle.send("go").await.unwrap();
    open.turn().await;
    assert_eq!(
        (tool.run_count(), asked.load(Ordering::SeqCst)),
        (0, 1),
        "the callback is asked"
    );
}
