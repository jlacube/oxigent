//! C001-T-035, module level: the trust decision in the order option, record, handler
//! (C001-REQ-0825, C001-REQ-0829 to C001-REQ-0831); the canonical-path lookup of C001-TS-0833;
//! trust never read from the project (C001-TS-0836); the record written once per folder, owner
//! only, valid against C001-IF-008 (C001-TS-0835); the sensitive keys asked about
//! (C001-TS-0853, C001-TS-0855). The scenarios with the recording trust handler run in
//! `crates/oxigent/tests/trust.rs`; the permission outcomes count through C001-T-036.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

mod common;

use common::settings::temp;
use oxigent_core::settings::validate::validate;
use oxigent_core::store::key::canonical_path;
use oxigent_core::trust::{
    Decided, HandlerAnswer, RecordRead, decide, read_record, record_path, remember, sensitive_keys,
};
use serde_json::{Value, json};

const KEYS: [&str; 1] = ["env"];

#[test]
fn trust_decision_order() {
    let mut calls = 0;
    let mut answer = |_: &[&'static str]| {
        calls += 1;
        HandlerAnswer::TrustOnce
    };
    // The option wins over the record and the handler (C001-TS-0838 row 2, C001-TS-0852).
    assert!(!decide(Some(false), true, &KEYS, Some(&mut answer)).trusted);
    assert!(decide(Some(true), false, &KEYS, Some(&mut answer)).trusted);
    // The record wins over the handler.
    assert_eq!(
        decide(None, true, &KEYS, Some(&mut answer)).by,
        Decided::Record
    );
    // The handler only with sensitive keys.
    assert_eq!(
        decide(None, false, &[], Some(&mut answer)).by,
        Decided::Undecided
    );
    assert!(decide(None, false, &KEYS, Some(&mut answer)).trusted);
    assert_eq!(calls, 1, "the handler is called once, and only when asked");
    // Nothing decides: not trusted (C001-REQ-0831).
    assert!(!decide(None, false, &KEYS, None).trusted);
    // Each answer (C001-TS-0834, C001-TS-0838, C001-TS-0842).
    for (reply, trusted) in [
        (HandlerAnswer::TrustOnce, true),
        (HandlerAnswer::TrustAndRemember, true),
        (HandlerAnswer::DoNotTrust, false),
        (HandlerAnswer::Failed("ui closed".into()), false),
        (HandlerAnswer::Failed("boom".into()), false),
    ] {
        let mut ask = |_: &[&'static str]| reply.clone();
        let decision = decide(None, false, &KEYS, Some(&mut ask));
        assert_eq!(decision.trusted, trusted, "{reply:?}");
        assert_eq!(decision.by, Decided::Handler(reply.clone()));
    }
}

#[test]
fn trust_record_lookup_by_canonical_path_ts_0833() {
    let storage = temp("lookup-store");
    let root = temp("lookup");
    let proj = root.join("proj");
    std::fs::create_dir_all(proj.join("sub")).unwrap();
    std::fs::create_dir_all(root.join("proj-evil")).unwrap();
    remember(&storage, &canonical_path(&proj).unwrap()).unwrap();
    let RecordRead::Paths(paths) = read_record(&storage) else {
        panic!("valid record")
    };
    let trusted = |cwd: &std::path::Path| paths.contains(&canonical_path(cwd).unwrap());
    assert!(trusted(&proj));
    assert!(trusted(&proj.join(".").join("sub").join("..")));
    assert!(!trusted(&proj.join("sub")));
    assert!(!trusted(&root.join("proj-evil")));
    assert!(!trusted(&root));
    let link = root.join("link-to-proj");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&proj, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&proj, &link).is_ok();
    if linked {
        assert!(trusted(&link), "a link to the folder is the folder");
    }
}

#[test]
fn trust_claims_in_the_repository_are_ignored_ts_0836() {
    let storage = temp("claims-store");
    let proj = temp("claims");
    let canonical = canonical_path(&proj).unwrap();
    common::settings::write(
        &proj.join(".oxigent").join("trust.json"),
        &json!([canonical]),
    );
    common::settings::write(
        &proj.join(".claude").join("settings.json"),
        &json!({"hasTrustDialogAccepted": true}),
    );
    common::settings::write(
        &proj.join(".claude.json"),
        &json!({"projects": {canonical.clone(): {"hasTrustDialogAccepted": true}}}),
    );
    assert_eq!(
        read_record(&storage),
        RecordRead::Paths(Vec::new()),
        "only the storage directory is read"
    );
    // A project directory used as the storage directory still needs the record format.
    assert_eq!(read_record(&proj.join(".oxigent")), RecordRead::Invalid);
}

#[test]
fn trust_remembering_twice_keeps_one_entry_ts_0835() {
    let storage = temp("twice-store");
    let proj = temp("twice");
    remember(&storage, &canonical_path(&proj).unwrap()).unwrap();
    remember(&storage, &canonical_path(&proj.join(".")).unwrap()).unwrap();
    let RecordRead::Paths(paths) = read_record(&storage) else {
        panic!("valid")
    };
    assert_eq!(paths, [canonical_path(&proj).unwrap()]);
    let value: Value =
        serde_json::from_slice(&std::fs::read(record_path(&storage)).unwrap()).unwrap();
    let schemas = schema::Schemas::published().unwrap();
    assert!(
        schemas.validate("trust-record.schema.json", &value).is_ok(),
        "{value}"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(record_path(&storage))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
    // An invalid record is replaced on the next write.
    std::fs::write(record_path(&storage), "not json").unwrap();
    assert_eq!(read_record(&storage), RecordRead::Invalid);
    remember(&storage, &canonical_path(&proj).unwrap()).unwrap();
    assert_eq!(
        read_record(&storage),
        RecordRead::Paths(vec![canonical_path(&proj).unwrap()])
    );
}

#[test]
fn trust_sensitive_keys_of_the_loaded_files_ts_0853_ts_0855() {
    let layer = |v: Value| validate(&v).0;
    let cloned = layer(
        json!({"permissions": {"allow": ["Bash(curl *)"], "defaultMode": "acceptEdits",
        "additionalDirectories": ["/"]}, "env": {"A": "1"}, "apiKeyHelper": "echo k"}),
    );
    assert_eq!(
        sensitive_keys(&[&cloned]),
        [
            "permissions.allow",
            "permissions.defaultMode",
            "permissions.additionalDirectories",
            "env",
            "apiKeyHelper"
        ]
    );
    let deny_only = layer(json!({"permissions": {"deny": ["Bash(rm *)"]}}));
    assert!(sensitive_keys(&[&deny_only]).is_empty());
    let env = layer(json!({"env": {"FOO": "bar"}, "permissions": {"deny": ["Bash(rm *)"]}}));
    assert_eq!(sensitive_keys(&[&env]), ["env"]);
    let helper = layer(json!({"apiKeyHelper": "echo k"}));
    assert_eq!(sensitive_keys(&[&helper]), ["apiKeyHelper"]);
    assert_eq!(sensitive_keys(&[&env, &cloned]).len(), 5, "each key once");
}

// ---- C001-T-036 extension of C001-TC-033: permission outcomes with the filter ------------------

use common::settings::{Project, cloned, recorded};
use oxigent_core::permission::engine::Outcome;
use oxigent_core::settings::sources::Source;

fn curl() -> Value {
    json!({"command": "curl https://example.com/"})
}

fn make_release() -> Value {
    json!({"command": "make release"})
}

#[test]
fn trust_outcomes_of_the_record_lookup_ts_0833() {
    let p = Project::new("ts0833");
    let root = p.cwd.clone();
    let proj = root.join("proj");
    let allow = json!({"permissions": {"allow": ["Bash(make release)"]}});
    for dir in [
        root.clone(),
        proj.clone(),
        proj.join("sub"),
        root.join("proj-evil"),
    ] {
        common::settings::write(&dir.join(".claude").join("settings.json"), &allow);
    }
    remember(&p.storage, &canonical_path(&proj).unwrap()).unwrap();
    let mut rows = vec![
        (proj.clone(), true),
        (proj.join(".").join("sub").join(".."), true),
        (proj.join("sub"), false),
        (root.join("proj-evil"), false),
        (root.clone(), false),
    ];
    let link = root.join("link-to-proj");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&proj, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&proj, &link).is_ok();
    if linked {
        rows.push((link, true));
    }
    for (cwd, silent) in rows {
        let trusted = recorded(&p.storage, &cwd);
        let s = p.start(&cwd, &[Source::Project], trusted, None, None);
        let outcome = s.engine.decide("Bash", &make_release());
        assert_eq!(
            outcome == Outcome::Allow,
            silent,
            "{}: {outcome:?}",
            cwd.display()
        );
    }
}

#[test]
fn trust_outcomes_of_handler_answers_and_options_ts_0834_ts_0838_ts_0852() {
    // The trust decision (C001-T-035) as computed for each row, then the outcome of a curl call.
    let rows: [(Option<bool>, bool, Option<HandlerAnswer>, bool); 8] = [
        // TS-0834, second query: only a remembered answer leaves the folder trusted.
        (None, true, None, true),
        (None, false, None, false),
        // TS-0838.
        (Some(true), false, None, true),
        (Some(false), true, None, false),
        (None, false, Some(HandlerAnswer::DoNotTrust), false),
        (None, false, Some(HandlerAnswer::TrustOnce), true),
        (None, false, Some(HandlerAnswer::TrustAndRemember), true),
        // TS-0852: the option wins over a handler.
        (Some(false), false, Some(HandlerAnswer::TrustOnce), false),
    ];
    for (option, in_record, answer, silent) in rows {
        let p = Project::new("ts0838");
        p.project(cloned());
        let keys = sensitive_keys(&[&validate(&cloned()).0]);
        let mut ask = |_: &[&'static str]| answer.clone().unwrap();
        let handler: Option<oxigent_core::trust::AskHandler<'_>> = if answer.is_some() {
            Some(&mut ask)
        } else {
            None
        };
        let trusted = decide(option, in_record, &keys, handler).trusted;
        let s = p.start(&p.cwd, &[Source::Project], trusted, None, None);
        let outcome = s.engine.decide("Bash", &curl());
        assert_eq!(
            outcome == Outcome::Allow,
            silent,
            "{option:?} {in_record} {answer:?}: {outcome:?}"
        );
        if !silent {
            assert!(matches!(outcome, Outcome::Ask(_)), "the callback is asked");
        }
    }
}

#[test]
fn trust_outcomes_when_nothing_or_a_failure_decides_ts_0836_ts_0841_ts_0842() {
    for answer in [
        None,
        Some(HandlerAnswer::Failed("ui closed".into())),
        Some(HandlerAnswer::Failed("boom".into())),
    ] {
        let p = Project::new("ts0841");
        p.project(cloned());
        common::settings::write(
            &p.cwd.join(".oxigent").join("trust.json"),
            &json!([canonical_path(&p.cwd).unwrap()]),
        );
        let mut ask = |_: &[&'static str]| answer.clone().unwrap();
        let handler: Option<oxigent_core::trust::AskHandler<'_>> = if answer.is_some() {
            Some(&mut ask)
        } else {
            None
        };
        let keys = sensitive_keys(&[&validate(&cloned()).0]);
        let trusted = decide(None, recorded(&p.storage, &p.cwd), &keys, handler).trusted;
        assert!(!trusted);
        let s = p.start(&p.cwd, &[Source::Project], trusted, None, None);
        assert!(matches!(s.engine.decide("Bash", &curl()), Outcome::Ask(_)));
        assert_eq!(
            s.effective.withheld.len(),
            5,
            "the informational message names them"
        );
    }
}

#[test]
fn trust_record_for_the_local_source_alone_ts_0850() {
    for (in_record, silent) in [(true, true), (false, false)] {
        let p = Project::new("ts0850");
        p.local(json!({"permissions": {"allow": ["Bash(make release)"]}}));
        if in_record {
            remember(&p.storage, &canonical_path(&p.cwd).unwrap()).unwrap();
        }
        let s = p.start(
            &p.cwd,
            &[Source::Local],
            recorded(&p.storage, &p.cwd),
            None,
            None,
        );
        assert_eq!(
            s.engine.decide("Bash", &make_release()) == Outcome::Allow,
            silent
        );
    }
}
