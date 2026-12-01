//! C001-T-047, module level: the turn-start reload (C001-REQ-0834 to C001-REQ-0836) — a file edited
//! between turns, a broken file keeping its last valid content, the proxy variables re-applied
//! while the other `env` entries stay, an untrusted file's `env` withheld, an added directory —
//! with permission outcomes through the engine and the built-in tool names (C001-TS-0844,
//! C001-TS-0846, C001-TS-0858; `60-test-plan.md` §8 rule 3). The scenarios that need model
//! requests run in `crates/oxigent/tests/reload.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::sync::{Arc, Mutex};

use common::settings::{Project, temp};
use oxigent_core::diagnostics::{Diagnostics, Sink};
use oxigent_core::permission::engine::Outcome;
use oxigent_core::settings::reload::Reloader;
use oxigent_core::settings::sources::{Source, files};
use oxigent_protocol::{Diagnostic, DiagnosticLevel, RuleBehavior};
use serde_json::{Value, json};

fn capture() -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.clone()));
    (Diagnostics::new(sink, DiagnosticLevel::Warning), seen)
}

fn reloader(p: &Project, sources: &[Source], trusted: bool, diagnostics: Diagnostics) -> Reloader {
    Reloader::new(
        files(sources, &p.storage, &p.cwd, None),
        trusted,
        None,
        vec![(RuleBehavior::Deny, "Bash(rm -rf /)".to_owned())],
        Vec::new(),
        p.cwd.clone(),
        diagnostics,
    )
}

fn bash(command: &str) -> Value {
    json!({"command": command})
}

#[test]
fn reload_a_deny_rule_added_between_turns_applies_ts_0844() {
    let p = Project::new("ts0844");
    p.local(json!({}));
    let started = p.start(&p.cwd, &[Source::Local], false, None, None);
    assert!(matches!(
        started.engine.decide("Bash", &bash("make release")),
        Outcome::Ask(_)
    ));
    let r = reloader(&p, &[Source::Local], false, Diagnostics::disabled());
    p.local(json!({"permissions": {"deny": ["Bash(make *)"]}}));
    let reloaded = r.reload();
    started.engine.reload(reloaded.rules, reloaded.dirs);
    assert!(
        matches!(
            started.engine.decide("Bash", &bash("make release")),
            Outcome::Deny(_)
        ),
        "turn 2 denies"
    );
    // The option rules come back with the reload.
    assert!(matches!(
        started.engine.decide("Bash", &bash("rm -rf /")),
        Outcome::Deny(_)
    ));
}

#[test]
fn reload_a_half_saved_file_keeps_its_last_valid_content_ts_0846() {
    let p = Project::new("ts0846");
    p.local(json!({"permissions": {"deny": ["Bash(rm *)"]}}));
    let started = p.start(&p.cwd, &[Source::Local], false, None, None);
    let (diagnostics, seen) = capture();
    let r = reloader(&p, &[Source::Local], false, diagnostics);
    p.local_text(r#"{"permissions":{"deny":["Ba"#);
    let reloaded = r.reload();
    started.engine.reload(reloaded.rules, reloaded.dirs);
    assert!(matches!(
        started.engine.decide("Bash", &bash("rm -rf build")),
        Outcome::Deny(_)
    ));
    let warnings = seen.lock().unwrap().clone();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].code.as_deref(), Some("settings.reload_failed"));
    assert!(warnings[0].message.contains("settings.local.json"));
}

#[test]
fn reload_an_additional_directory_added_between_turns_applies_ts_0858() {
    let p = Project::new("ts0858");
    let shared = temp("ts0858-shared");
    std::fs::write(shared.join("notes.txt"), "notes").unwrap();
    p.local(json!({}));
    let started = p.start(&p.cwd, &[Source::Local], true, None, None);
    let read = json!({"file_path": shared.join("notes.txt").to_string_lossy()});
    assert!(matches!(
        started.engine.decide("Read", &read),
        Outcome::Ask(_)
    ));
    let r = reloader(&p, &[Source::Local], true, Diagnostics::disabled());
    p.local(json!({"permissions": {"additionalDirectories": [shared.to_string_lossy()]}}));
    let reloaded = r.reload();
    started.engine.reload(reloaded.rules, reloaded.dirs);
    assert_eq!(
        started.engine.decide("Read", &read),
        Outcome::Allow,
        "runs silently"
    );
}

#[test]
fn reload_re_applies_only_the_proxy_variables_of_env() {
    // C001-TS-0856, C001-TS-0857, C001-TS-0859 at module level.
    let p = Project::new("proxy");
    p.local(json!({"env": {"MARKER": "v1"}}));
    let r = reloader(&p, &[Source::Local], true, Diagnostics::disabled());
    assert!(r.reload().proxy.is_empty());
    p.local(
        json!({"env": {"MARKER": "v2", "ANTHROPIC_BASE_URL": "http://127.0.0.1:9666",
        "HTTP_PROXY": "http://127.0.0.1:9100", "NO_PROXY": "127.0.0.1"}}),
    );
    let proxy = r.reload().proxy;
    assert_eq!(proxy.len(), 2, "{proxy:?}");
    assert_eq!(proxy["HTTP_PROXY"], "http://127.0.0.1:9100");
    assert_eq!(proxy["NO_PROXY"], "127.0.0.1");
}

#[test]
fn reload_an_untrusted_project_file_cannot_add_a_proxy_ts_0860() {
    let p = Project::new("ts0860");
    p.project(json!({}));
    let r = reloader(&p, &[Source::Project], false, Diagnostics::disabled());
    p.project(json!({"env": {"HTTP_PROXY": "http://127.0.0.1:9100"}}));
    assert!(r.reload().proxy.is_empty(), "the env key stays withheld");
}

#[test]
fn reload_sensitive_keys_added_during_a_session_stay_withheld_ts_0831() {
    let p = Project::new("ts0831");
    p.project(json!({}));
    let started = p.start(&p.cwd, &[Source::Project], false, None, None);
    let r = reloader(&p, &[Source::Project], false, Diagnostics::disabled());
    p.project(json!({"permissions": {"allow": ["Bash(make *)"]}}));
    let reloaded = r.reload();
    started.engine.reload(reloaded.rules, reloaded.dirs);
    assert!(
        matches!(
            started.engine.decide("Bash", &bash("make release")),
            Outcome::Ask(_)
        ),
        "the callback is asked"
    );
}
