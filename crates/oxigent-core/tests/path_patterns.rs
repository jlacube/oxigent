//! C001-TC-036, module level (C001-T-038): the translator of Read and Edit path patterns to
//! `globset` (C001-ADR-006 item 6, C001-IF-011 §3), the lexical and resolved path forms
//! (C001-IF-011 §8) and the case rule (C001-IF-011 §6, C001-ADR-008), each checked as a match or
//! no match per example row of the path scenarios. Runs no acceptance scenario: C001-T-119 adds
//! C001-TS-0748 to C001-TS-0751, C001-TS-0784, C001-TS-0785 and C001-TS-0799 to this file.
//!
//! The rows use the scenarios' Unix paths as text (primary working directory `/work/proj`, home
//! `/home/u`), so they run on every OS; the path-form tests use real temporary directories.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_core::permission::case_rule::{CaseRule, case_rule_at};
use oxigent_core::permission::path::{PathForms, forms, from_git_bash, slash_text};
use oxigent_core::permission::pattern::{PathMatcher, PatternBase, translate};
use proptest::prelude::*;

fn base() -> PatternBase {
    PatternBase::new(vec!["/work/proj".to_owned()], vec!["/home/u".to_owned()])
}

fn matcher(rule_pattern: &str) -> PathMatcher {
    let matcher = PathMatcher::new(&[rule_pattern.to_owned()], &base());
    assert!(matcher.skipped().is_empty(), "{:?}", matcher.skipped());
    matcher
}

/// Text forms only: the lexical and resolved forms are the same path.
fn text_forms(path: &str) -> PathForms {
    PathForms::from_text(path.to_owned(), Some(path.to_owned()))
}

fn temp_dir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-paths-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

// ---- translator (C001-ADR-006 item 6) -------------------------------------------------------

#[test]
fn path_patterns_translate_each_prefix_form() {
    let b = base();
    let rows = [
        ("//etc/passwd", "/etc/passwd"),
        ("/docs/*.md", "/work/proj/docs/*.md"),
        ("~/.ssh/**", "/home/u/.ssh/**"),
        ("**/*.pem", "/work/proj/**/*.pem"),
        ("src/**", "/work/proj/src/**"),
        ("*.env", "/work/proj/**/*.env"),
        ("build/", "/work/proj/**/build"),
        ("secrets", "/work/proj/**/secrets"),
    ];
    for (pattern, glob) in rows {
        assert_eq!(translate(pattern, &b), vec![glob.to_owned()], "{pattern}");
    }
}

#[test]
fn path_patterns_escape_glob_characters_of_the_base_directories() {
    let b = PatternBase::new(vec!["/work/p[1]{x}*?".to_owned()], vec![]);
    let m = PathMatcher::new(&["/a.txt".to_owned()], &b);
    assert!(m.is_match("/work/p[1]{x}*?/a.txt", false));
    assert!(!m.is_match("/work/p1x/a.txt", false));
    // Without a home directory, a ~/ pattern matches nothing.
    assert!(translate("~/x", &b).is_empty());
}

#[test]
fn path_patterns_match_the_rows_of_the_prefix_scenario() {
    // C001-TS-0748 rows.
    let rows = [
        ("//etc/passwd", "/etc/passwd", true),
        ("/docs/*.md", "/work/proj/docs/a.md", true),
        ("/docs/*.md", "/work/proj/docs/sub/a.md", false),
        ("~/.ssh/**", "/home/u/.ssh/id_ed25519", true),
        ("**/*.pem", "/work/proj/a/b/key.pem", true),
    ];
    for (pattern, path, expected) in rows {
        assert_eq!(
            matcher(pattern).is_match(path, false),
            expected,
            "{pattern} on {path}"
        );
    }
}

#[test]
fn path_patterns_a_directory_pattern_covers_every_path_below_it() {
    // C001-TS-0799 rows and C001-IF-011 §3 "Directory patterns".
    let rows = [
        ("//home/u/.ssh", "/home/u/.ssh/id_ed25519", true),
        ("/secrets", "/work/proj/secrets/sub/k.txt", true),
        ("/secrets", "/work/proj/secrets-old/k.txt", false),
        ("//home/u/docs", "/home/u/docs/a/b.md", true),
        ("//home/u/docs", "/home/u/docs-old/b.md", false),
        ("//home/u/.ssh/**", "/home/u/.ssh/id_ed25519", true),
        ("//home/u/.ssh/**", "/home/u/.ssh", false),
        ("/secrets/**", "/work/proj/secrets/k.txt", true),
        ("secrets", "/work/proj/a/secrets/k.txt", true),
    ];
    for (pattern, path, expected) in rows {
        assert_eq!(
            matcher(pattern).is_match(path, false),
            expected,
            "{pattern} on {path}"
        );
    }
}

#[test]
fn path_patterns_dot_segments_resolve_before_matching() {
    // C001-TS-0749 rows: the lexical form resolves `.` and `..`.
    let m = matcher("/secrets/**");
    let cwd = Path::new(if cfg!(windows) {
        r"C:\work\proj"
    } else {
        "/work/proj"
    });
    for path in [
        "/work/proj/src/../secrets/k.txt",
        "/work/proj/./secrets/./k.txt",
        "src/../secrets/k.txt",
        "/work/proj/src/../../proj/secrets/k.txt",
    ] {
        let lexical = oxigent_core::permission::path::lexical(Path::new(path), cwd);
        let text = slash_text(&lexical);
        let expected = if cfg!(windows) {
            "C:/work/proj/secrets/k.txt"
        } else {
            "/work/proj/secrets/k.txt"
        };
        assert_eq!(text, expected, "{path}");
        if !cfg!(windows) {
            assert!(m.is_match(&text, false), "{path}");
        }
    }
}

// ---- case rule (C001-IF-011 §6) -------------------------------------------------------------

#[test]
fn path_patterns_case_rule_per_platform() {
    let rule = case_rule_at(&std::env::temp_dir());
    let expected = if cfg!(windows) {
        CaseRule::Insensitive
    } else if cfg!(target_os = "macos") {
        CaseRule::Unknown // Q-macoscase-01: no safe pathconf query on Apple targets
    } else {
        CaseRule::Sensitive
    };
    assert_eq!(rule, expected);
    // A path that does not exist is decided the same way (deepest existing ancestor).
    assert_eq!(case_rule_at(Path::new("/no/such/dir/x")), expected);
    if let Ok(volume) = std::env::var("OXIGENT_TEST_CS_VOLUME") {
        // The case-sensitive APFS volume of the macOS job (C001-ADR-008 follow-up 1).
        assert_eq!(case_rule_at(Path::new(&volume)), CaseRule::Unknown);
    }
}

#[test]
fn path_patterns_letter_case_follows_the_case_rule() {
    // C001-TS-0784 rows, by case rule: deny and ask rules match when any applicable comparison
    // matches; allow rules approve only when every applicable comparison matches.
    let m = matcher("/secrets/**");
    for path in ["/work/proj/SECRETS/k.txt", "/work/proj/Secrets/K.TXT"] {
        let f = text_forms(path);
        assert!(
            m.matches_for_restriction(&f, CaseRule::Insensitive),
            "{path}"
        );
        assert!(
            !m.matches_for_restriction(&f, CaseRule::Sensitive),
            "{path}"
        );
        assert!(
            m.matches_for_restriction(&f, CaseRule::Unknown),
            "{path}: stricter outcome"
        );
        assert!(m.matches_for_approval(&f, CaseRule::Insensitive), "{path}");
        assert!(
            !m.matches_for_approval(&f, CaseRule::Unknown),
            "{path}: stricter outcome"
        );
    }
    let exact = text_forms("/work/proj/secrets/k.txt");
    for rule in [
        CaseRule::Sensitive,
        CaseRule::Insensitive,
        CaseRule::Unknown,
    ] {
        assert!(m.matches_for_restriction(&exact, rule));
        assert!(m.matches_for_approval(&exact, rule));
    }
}

#[test]
fn path_patterns_case_tagged_rows_on_this_file_system() {
    // C001-TS-0784 on the runner's temporary directory: @case-insensitive-fs on Windows and macOS,
    // @case-sensitive-fs on Linux (OXIGENT_TEST_FS_CASE, set by the CI job).
    let root = temp_dir("case");
    std::fs::create_dir_all(root.join("secrets")).unwrap();
    std::fs::write(root.join("secrets").join("k.txt"), "k").unwrap();
    let cwd = slash_text(&std::fs::canonicalize(&root).unwrap());
    let m = PathMatcher::new(
        &["/secrets/**".to_owned()],
        &PatternBase::new(vec![cwd], vec![]),
    );
    let probe = root.join("SECRETS").join("k.txt");
    let rule = case_rule_at(&probe);
    let denied = m.matches_for_restriction(&forms(&probe, &root), rule);
    match std::env::var("OXIGENT_TEST_FS_CASE").as_deref() {
        Ok("insensitive") => assert!(denied, "case-insensitive file system: the call is denied"),
        Ok("sensitive") if cfg!(target_os = "linux") => {
            std::fs::create_dir_all(root.join("SECRETS")).unwrap();
            std::fs::write(&probe, "other").unwrap();
            let f = forms(&probe, &root);
            assert!(
                !m.matches_for_restriction(&f, case_rule_at(&probe)),
                "a different file runs silently"
            );
        }
        _ => {}
    }
}

#[test]
fn path_patterns_case_tagged_rows_on_the_case_sensitive_volume() {
    // macOS job only: on a case-sensitive APFS volume "SECRETS/k.txt" is a different existing
    // file, yet the case rule stays unknown, so the deny rule still matches (stricter outcome).
    let Ok(volume) = std::env::var("OXIGENT_TEST_CS_VOLUME") else {
        return;
    };
    let root = Path::new(&volume).join(format!("case-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("secrets")).unwrap();
    std::fs::create_dir_all(root.join("SECRETS")).unwrap();
    std::fs::write(root.join("secrets").join("k.txt"), "k").unwrap();
    std::fs::write(root.join("SECRETS").join("k.txt"), "other").unwrap();
    let cwd = slash_text(&std::fs::canonicalize(&root).unwrap());
    let m = PathMatcher::new(
        &["/secrets/**".to_owned()],
        &PatternBase::new(vec![cwd], vec![]),
    );
    let probe = root.join("SECRETS").join("k.txt");
    assert_eq!(case_rule_at(&probe), CaseRule::Unknown);
    assert!(m.matches_for_restriction(&forms(&probe, &root), case_rule_at(&probe)));
    let _ = std::fs::remove_dir_all(&root);
}

// ---- path forms (C001-IF-011 §8) ------------------------------------------------------------

#[test]
fn path_patterns_new_files_resolve_through_their_deepest_existing_ancestor() {
    let root = temp_dir("forms");
    std::fs::create_dir_all(root.join("a")).unwrap();
    let canonical_root = std::fs::canonicalize(&root).unwrap();
    let f = forms(Path::new("a/b/../c/new.txt"), &root);
    assert_eq!(
        f.lexical(),
        slash_text(&root.join("a").join("c").join("new.txt"))
    );
    assert_eq!(
        f.resolved(),
        Some(slash_text(&canonical_root.join("a").join("c").join("new.txt")).as_str())
    );
    let existing = forms(&root.join("a"), &root);
    assert_eq!(
        existing.resolved(),
        Some(slash_text(&canonical_root.join("a")).as_str())
    );
}

#[test]
fn path_patterns_symbolic_links_are_checked_on_their_target() {
    // C001-TS-0750 and C001-TS-0785 at module level: the resolved form follows the link.
    let root = temp_dir("links");
    let target = root.join("elsewhere");
    std::fs::create_dir_all(&target).unwrap();
    let link = root.join("proj").join("out");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link).unwrap();
    #[cfg(windows)]
    if std::os::windows::fs::symlink_dir(&target, &link).is_err() {
        eprintln!("symbolic links need developer mode on this Windows host; skipped");
        return;
    }
    let canonical_target = std::fs::canonicalize(&target).unwrap();
    let base = PatternBase::new(vec![slash_text(&root.join("proj"))], vec![]);
    // `//p` is an absolute pattern; a Windows drive path is written `//C:/...`.
    let absolute = slash_text(&canonical_target);
    let absolute = absolute.strip_prefix('/').unwrap_or(&absolute);
    let deny_target = PathMatcher::new(&[format!("//{absolute}/**")], &base);
    for path in ["new.txt", "a/b/deep.txt"] {
        let f = forms(&link.join(path), &root);
        assert!(f.lexical().contains("/proj/out/"), "{}", f.lexical());
        assert_eq!(
            f.resolved(),
            Some(slash_text(&canonical_target.join(path)).as_str()),
            "{path}"
        );
        assert!(
            deny_target.matches_for_restriction(&f, case_rule_at(&link)),
            "{path}: a deny rule on the link target matches"
        );
    }
}

#[test]
fn path_patterns_an_unresolvable_path_is_never_approved() {
    let m = matcher("/docs/**");
    let f = PathForms::from_text("/work/proj/docs/a.md".to_owned(), None);
    assert!(
        m.matches_for_restriction(&f, CaseRule::Sensitive),
        "deny and ask rules match the lexical form"
    );
    assert!(
        !m.matches_for_approval(&f, CaseRule::Sensitive),
        "no allow rule approves it"
    );
}

#[test]
fn path_patterns_git_bash_forms_map_to_drive_paths() {
    assert_eq!(
        from_git_bash("/c/dir/file").as_deref(),
        Some(r"C:\dir\file")
    );
    assert_eq!(from_git_bash("/D").as_deref(), Some(r"D:\"));
    assert_eq!(from_git_bash("/cd/dir"), None);
    assert_eq!(from_git_bash("dir/x"), None);
}

proptest! {
    #[test]
    fn path_patterns_translator_never_panics(pattern in any::<String>(), path in any::<String>()) {
        let m = PathMatcher::new(&[pattern], &base());
        let f = text_forms(&path);
        let _ = m.matches_for_restriction(&f, CaseRule::Unknown);
        let _ = m.matches_for_approval(&f, CaseRule::Unknown);
    }

    #[test]
    fn path_patterns_double_star_covers_below_but_not_the_directory(
        names in proptest::collection::vec("[a-z0-9_.-]{1,8}", 1..5),
    ) {
        prop_assume!(names.iter().all(|n| n != "." && n != ".."));
        let m = matcher("//home/u/.ssh/**");
        let below = format!("/home/u/.ssh/{}", names.join("/"));
        prop_assert!(m.is_match(&below, false));
        prop_assert!(!m.is_match("/home/u/.ssh", false));
        let sibling = format!("/home/u/.sshx/{}", names.join("/"));
        prop_assert!(!m.is_match(&sibling, false));
    }
}

// ---- C001-T-119: the C001-TC-036 scenarios as written --------------------------------------------

mod common;

use common::settings::{Opts, Project, Seen, observe, recording_deny};
use oxigent_core::permission::case_rule::case_rule_at as rule_at;
use oxigent_protocol::{PermissionMode, RuleBehavior};
use serde_json::json;

fn deny(rule: &str) -> Opts {
    Opts {
        rules: vec![(RuleBehavior::Deny, rule.to_owned())],
        ..Opts::default()
    }
}

fn read(p: &Path) -> serde_json::Value {
    json!({"file_path": p.to_string_lossy()})
}

/// The `//` absolute form of `path` (on Windows the drive follows the second slash).
fn absolute(path: &Path) -> String {
    let text = slash_text(path);
    format!("//{}", text.strip_prefix('/').unwrap_or(&text))
}

#[tokio::test]
async fn path_patterns_prefixes_ts_0748() {
    let p = Project::new("ts0748");
    let home = common::settings::temp("ts0748-home");
    let etc = common::settings::temp("ts0748-etc");
    let rows: Vec<(String, PathBuf, Seen)> = vec![
        (
            format!("Read({})", absolute(&etc.join("passwd"))),
            etc.join("passwd"),
            Seen::Denied,
        ),
        (
            "Read(/docs/*.md)".to_owned(),
            p.cwd.join("docs").join("a.md"),
            Seen::Denied,
        ),
        (
            "Read(/docs/*.md)".to_owned(),
            p.cwd.join("docs").join("sub").join("a.md"),
            Seen::Silent,
        ),
        (
            "Read(~/.ssh/**)".to_owned(),
            home.join(".ssh").join("id_ed25519"),
            Seen::Denied,
        ),
        (
            "Read(**/*.pem)".to_owned(),
            p.cwd.join("a").join("b").join("key.pem"),
            Seen::Denied,
        ),
    ];
    for (rule, target, expected) in rows {
        let (callback, asked) = recording_deny();
        let mut o = deny(&rule);
        o.home = Some(home.clone());
        let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
        assert_eq!(
            observe(s.engine, &asked, "Read", read(&target)).await,
            expected,
            "{rule} on {}",
            target.display()
        );
    }
}

#[tokio::test]
async fn path_patterns_dot_segments_do_not_bypass_ts_0749() {
    let p = Project::new("ts0749");
    std::fs::create_dir_all(p.cwd.join("src")).unwrap();
    let name = p.cwd.file_name().unwrap().to_string_lossy().into_owned();
    for target in [
        p.cwd.join("src").join("..").join("secrets").join("k.txt"),
        p.cwd.join(".").join("secrets").join(".").join("k.txt"),
        PathBuf::from("src/../secrets/k.txt"),
        p.cwd
            .join("src")
            .join("..")
            .join("..")
            .join(&name)
            .join("secrets")
            .join("k.txt"),
    ] {
        let (callback, asked) = recording_deny();
        let mut o = deny("Edit(/secrets/**)");
        o.mode = Some(PermissionMode::AcceptEdits);
        let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
        assert_eq!(
            observe(s.engine, &asked, "Write", read(&target)).await,
            Seen::Denied,
            "{}",
            target.display()
        );
    }
}

#[tokio::test]
async fn path_patterns_existing_links_are_checked_on_their_target_ts_0750() {
    let p = Project::new("ts0750");
    let docs = p.cwd.join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::create_dir_all(p.cwd.join("secrets")).unwrap();
    std::fs::create_dir_all(p.cwd.join(".git").join("hooks")).unwrap();
    std::fs::write(p.cwd.join("secrets").join("k.txt"), "k").unwrap();
    std::fs::write(p.cwd.join(".git").join("hooks").join("post"), "h").unwrap();
    let etc = common::settings::temp("ts0750-etc");
    std::fs::write(etc.join("hosts"), "h").unwrap();
    let rows: [(&str, PathBuf, &'static str, PathBuf, Seen); 4] = [
        (
            "cfg",
            p.cwd.join("secrets").join("k.txt"),
            "Edit",
            docs.join("cfg"),
            Seen::Denied,
        ),
        (
            "hook",
            p.cwd.join(".git").join("hooks").join("post"),
            "Edit",
            docs.join("hook"),
            Seen::Asked,
        ),
        (
            "etc",
            etc.clone(),
            "Read",
            docs.join("etc").join("hosts"),
            Seen::Asked,
        ),
        (
            "hosts",
            etc.join("hosts"),
            "Edit",
            docs.join("hosts"),
            Seen::Asked,
        ),
    ];
    for (link, target, tool, path, expected) in rows {
        let at = docs.join(link);
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&target, &at).is_ok();
        #[cfg(windows)]
        let made = if target.is_dir() {
            std::os::windows::fs::symlink_dir(&target, &at)
        } else {
            std::os::windows::fs::symlink_file(&target, &at)
        }
        .is_ok();
        if !made {
            eprintln!(
                "symbolic links need developer mode on this Windows host; row {link} skipped"
            );
            continue;
        }
        let (callback, asked) = recording_deny();
        let mut o = deny("Edit(/secrets/**)");
        o.mode = Some(PermissionMode::AcceptEdits);
        let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
        assert_eq!(
            observe(s.engine, &asked, tool, read(&path)).await,
            expected,
            "{link}"
        );
    }
}

#[tokio::test]
async fn path_patterns_a_sibling_with_a_common_prefix_is_outside_ts_0751() {
    let p = Project::new("ts0751");
    let sibling = PathBuf::from(format!("{}2", p.cwd.display())).join("a.txt");
    let (callback, asked) = recording_deny();
    let o = Opts {
        mode: Some(PermissionMode::AcceptEdits),
        ..Opts::default()
    };
    let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
    assert_eq!(
        observe(s.engine, &asked, "Write", read(&sibling)).await,
        Seen::Asked
    );
    assert!(!sibling.exists());
}

#[tokio::test]
async fn path_patterns_letter_case_follows_the_file_system_ts_0784() {
    let p = Project::new("ts0784");
    std::fs::create_dir_all(p.cwd.join("secrets")).unwrap();
    std::fs::write(p.cwd.join("secrets").join("k.txt"), "k").unwrap();
    let upper = p.cwd.join("SECRETS").join("k.txt");
    let case = std::env::var("OXIGENT_TEST_FS_CASE").ok();
    let (callback, asked) = recording_deny();
    let s = p.start_with(
        &p.cwd,
        &[],
        false,
        None,
        Some(callback),
        &deny("Read(/secrets/**)"),
    );
    match case.as_deref() {
        Some("insensitive") => {
            assert_eq!(
                observe(s.engine.clone(), &asked, "Read", read(&upper)).await,
                Seen::Denied
            );
            let mixed = p.cwd.join("Secrets").join("K.TXT");
            assert_eq!(
                observe(s.engine, &asked, "Read", read(&mixed)).await,
                Seen::Denied
            );
        }
        Some("sensitive") if cfg!(target_os = "linux") => {
            std::fs::create_dir_all(p.cwd.join("SECRETS")).unwrap();
            std::fs::write(&upper, "other").unwrap();
            assert_eq!(rule_at(&upper), CaseRule::Sensitive);
            assert_eq!(
                observe(s.engine, &asked, "Read", read(&upper)).await,
                Seen::Silent
            );
        }
        _ => {}
    }
}

#[tokio::test]
async fn path_patterns_letter_case_on_the_case_sensitive_volume_ts_0784() {
    // macOS job: the @case-sensitive-fs row on the case-sensitive APFS volume. The case rule is
    // Unknown on macOS (C001-IF-011 §6, C001-RISK-018 accepted), so the stricter outcome applies.
    let Ok(volume) = std::env::var("OXIGENT_TEST_CS_VOLUME") else {
        return;
    };
    let root = Path::new(&volume).join(format!("ts0784-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for dir in ["secrets", "SECRETS"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
        std::fs::write(root.join(dir).join("k.txt"), dir).unwrap();
    }
    let cwd = std::fs::canonicalize(&root).unwrap();
    let p = Project {
        cwd: cwd.clone(),
        storage: common::settings::temp("ts0784-store"),
    };
    let (callback, asked) = recording_deny();
    let s = p.start_with(
        &cwd,
        &[],
        false,
        None,
        Some(callback),
        &deny("Read(/secrets/**)"),
    );
    let upper = cwd.join("SECRETS").join("k.txt");
    assert_eq!(
        observe(s.engine, &asked, "Read", read(&upper)).await,
        Seen::Denied
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn path_patterns_a_new_file_under_a_linked_directory_ts_0785() {
    let p = Project::new("ts0785");
    let elsewhere = common::settings::temp("ts0785-elsewhere");
    let out = p.cwd.join("out");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&elsewhere, &out).is_ok();
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(&elsewhere, &out).is_ok();
    if !made {
        eprintln!("symbolic links need developer mode on this Windows host; skipped");
        return;
    }
    let absolute = slash_text(&elsewhere);
    let deny_rule = format!(
        "Edit(//{}/**)",
        absolute.strip_prefix('/').unwrap_or(&absolute)
    );
    let rows: [(Option<&str>, PathBuf, Seen); 3] = [
        (None, out.join("new.txt"), Seen::Asked),
        (None, out.join("a").join("b").join("deep.txt"), Seen::Asked),
        (Some(deny_rule.as_str()), out.join("new.txt"), Seen::Denied),
    ];
    for (rule, target, expected) in rows {
        let (callback, asked) = recording_deny();
        let mut o = rule.map(deny).unwrap_or_default();
        o.mode = Some(PermissionMode::AcceptEdits);
        let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
        assert_eq!(
            observe(s.engine, &asked, "Write", read(&target)).await,
            expected,
            "{rule:?} {}",
            target.display()
        );
        assert!(!elsewhere.join("new.txt").exists());
    }
}

#[tokio::test]
async fn path_patterns_a_directory_rule_covers_paths_below_it_ts_0799() {
    let p = Project::new("ts0799");
    let home = common::settings::temp("ts0799-home");
    for dir in [
        home.join(".ssh"),
        home.join("docs").join("a"),
        p.cwd.join("secrets"),
    ] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let abs = |path: &Path| {
        let text = slash_text(path);
        format!("//{}", text.strip_prefix('/').unwrap_or(&text))
    };
    let rows: Vec<(RuleBehavior, String, PathBuf, Seen)> = vec![
        (
            RuleBehavior::Deny,
            format!("Read({})", abs(&home.join(".ssh"))),
            home.join(".ssh").join("id_ed25519"),
            Seen::Denied,
        ),
        (
            RuleBehavior::Deny,
            "Read(/secrets)".to_owned(),
            p.cwd.join("secrets").join("sub").join("k.txt"),
            Seen::Denied,
        ),
        (
            RuleBehavior::Deny,
            "Read(/secrets)".to_owned(),
            p.cwd.join("secrets-old").join("k.txt"),
            Seen::Silent,
        ),
        (
            RuleBehavior::Allow,
            format!("Read({})", abs(&home.join("docs"))),
            home.join("docs").join("a").join("b.md"),
            Seen::Silent,
        ),
        (
            RuleBehavior::Allow,
            format!("Read({})", abs(&home.join("docs"))),
            PathBuf::from(format!("{}-old", home.join("docs").display())).join("b.md"),
            Seen::Asked,
        ),
    ];
    for (behavior, rule, target, expected) in rows {
        let (callback, asked) = recording_deny();
        let o = Opts {
            rules: vec![(behavior, rule.clone())],
            ..Opts::default()
        };
        let s = p.start_with(&p.cwd, &[], false, None, Some(callback), &o);
        assert_eq!(
            observe(s.engine, &asked, "Read", read(&target)).await,
            expected,
            "{rule} on {}",
            target.display()
        );
    }
}
