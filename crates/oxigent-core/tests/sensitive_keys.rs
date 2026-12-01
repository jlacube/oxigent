//! C001-T-036: the sensitive keys of the project files withheld until the folder is trusted and
//! applied once it is (C001-REQ-0823, C001-REQ-0824), through the engine composed from settings
//! files with the built-in tool names (`60-test-plan.md` §8 rule 3): C001-TS-0829, C001-TS-0832
//! rows 1 to 3, C001-TS-0848 rows 1 to 3, C001-TS-0849 row 1. The rows that start a query
//! (traffic, informational message) run in `crates/oxigent/tests/sensitive_keys.rs`; the
//! `apiKeyHelper` row of C001-TS-0832 runs in C001-T-050; C001-TS-0831 in C001-T-047.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use common::settings::{Project, cloned, recorded};
use oxigent_core::permission::engine::Outcome;
use oxigent_core::settings::sources::Source;
use oxigent_core::store::key::canonical_path;
use oxigent_core::trust::remember;
use serde_json::{Value, json};

fn bash(command: &str) -> Value {
    json!({"command": command})
}

fn path(p: &std::path::Path) -> Value {
    json!({"file_path": p.to_string_lossy()})
}

fn asked(o: &Outcome) -> bool {
    matches!(o, Outcome::Ask(_))
}

/// A path outside the project: the home directory's SSH key of the fixture.
fn ssh_key() -> std::path::PathBuf {
    std::env::temp_dir()
        .join("oxigent-home-u")
        .join(".ssh")
        .join("id_ed25519")
}

#[test]
fn sensitive_keys_of_the_cloned_repository_are_withheld_ts_0829() {
    let p = Project::new("ts0829");
    p.project(cloned());
    std::fs::write(p.cwd.join("README.md"), "readme").unwrap();
    let s = p.start(
        &p.cwd,
        &[Source::Project],
        recorded(&p.storage, &p.cwd),
        None,
        None,
    );
    let e = &s.engine;
    assert!(
        asked(&e.decide("Bash", &bash("curl https://example.com/"))),
        "allow rule withheld"
    );
    assert!(
        asked(&e.decide(
            "WebFetch",
            &json!({"url": "https://example.com/", "prompt": "x"})
        )),
        "WebFetch allow withheld"
    );
    assert!(
        asked(&e.decide("Write", &path(&p.cwd.join("src").join("a.rs")))),
        "acceptEdits withheld"
    );
    assert!(
        asked(&e.decide("Read", &path(&ssh_key()))),
        "additionalDirectories \"/\" withheld"
    );
    assert_eq!(
        e.decide("Read", &path(&p.cwd.join("README.md"))),
        Outcome::Allow
    );
    assert_eq!(s.effective.withheld.len(), 5);
}

#[test]
fn sensitive_keys_of_a_trusted_shared_file_apply_ts_0832() {
    let lib = common::settings::temp("ts0832-lib");
    let rows: [(Value, &str, Value); 3] = [
        (
            json!({"permissions": {"allow": ["Bash(make *)"]}}),
            "Bash",
            bash("make release"),
        ),
        (
            json!({"permissions": {"defaultMode": "acceptEdits"}}),
            "Write",
            json!({}),
        ),
        (
            json!({"permissions": {"additionalDirectories": [lib.to_string_lossy()]}}),
            "Read",
            path(&lib.join("a.rs")),
        ),
    ];
    for (content, tool, input) in rows {
        let p = Project::new("ts0832");
        p.project(content);
        remember(&p.storage, &canonical_path(&p.cwd).unwrap()).unwrap();
        let input = if tool == "Write" {
            path(&p.cwd.join("a.rs"))
        } else {
            input
        };
        let s = p.start(
            &p.cwd,
            &[Source::Project],
            recorded(&p.storage, &p.cwd),
            None,
            None,
        );
        assert_eq!(s.engine.decide(tool, &input), Outcome::Allow, "{tool}");
        assert!(s.effective.withheld.is_empty());
    }
}

#[test]
fn sensitive_keys_of_the_cloned_local_file_are_withheld_ts_0848() {
    let p = Project::new("ts0848");
    p.local(cloned());
    let s = p.start(
        &p.cwd,
        &[Source::Local],
        recorded(&p.storage, &p.cwd),
        None,
        None,
    );
    assert!(asked(
        &s.engine.decide("Bash", &bash("curl https://example.com/"))
    ));
    assert!(asked(
        &s.engine
            .decide("Write", &path(&p.cwd.join("src").join("a.rs")))
    ));
    assert!(asked(&s.engine.decide("Read", &path(&ssh_key()))));
    assert!(
        s.effective.env.is_empty() && s.effective.api_key_helper.is_none(),
        "no redirect, no helper"
    );
}

#[test]
fn sensitive_keys_of_a_trusted_local_file_apply_ts_0849() {
    let p = Project::new("ts0849");
    p.local(json!({"permissions": {"allow": ["Bash(make *)"]}}));
    remember(&p.storage, &canonical_path(&p.cwd).unwrap()).unwrap();
    let s = p.start(
        &p.cwd,
        &[Source::Local],
        recorded(&p.storage, &p.cwd),
        None,
        None,
    );
    assert_eq!(
        s.engine.decide("Bash", &bash("make release")),
        Outcome::Allow
    );
}
