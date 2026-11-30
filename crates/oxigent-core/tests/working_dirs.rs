//! C001-TC-039, module level (C001-T-041): working directories per layer in both path forms
//! (C001-IF-011 §8), protected paths under the case rule (§6), the outside-access blocks and Read
//! rules on Glob and Grep search paths (C001-REQ-0739 to C001-REQ-0746), per example row of
//! C001-TS-0752 to C001-TS-0761 and C001-TS-0787. Runs no acceptance scenario: C001-T-120 adds
//! them as written, with stub tools, to this file; C001-TS-0758 runs in C001-TC-074.
//!
//! The rows use the scenarios' Unix paths as text: primary working directory `/work/proj`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::Path;

use oxigent_core::permission::case_rule::{CaseRule, case_rule_at};
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs, search_path};
use oxigent_core::permission::path::{PathForms, forms, slash_text};
use oxigent_core::permission::pattern::{PathMatcher, PatternBase};
use oxigent_core::permission::protected::{is_protected, is_protected_text};
use oxigent_core::permission::rules::Layer;

fn dir(text: &str) -> DirForms {
    DirForms::from_text(text.to_owned(), Some(text.to_owned()))
}

fn path(text: &str) -> PathForms {
    PathForms::from_text(text.to_owned(), Some(text.to_owned()))
}

fn dirs() -> WorkingDirs {
    WorkingDirs::new(dir("/work/proj"))
}

const S: CaseRule = CaseRule::Sensitive;

#[test]
fn working_dirs_added_and_removed_directories_ts_0752() {
    let lib = path("/work/lib/src/lib.rs");
    for layer in [Layer::Options, Layer::UserSettings, Layer::Session] {
        let mut d = dirs();
        d.add(layer, dir("/work/lib"), S);
        assert!(d.contains(&lib, S), "{layer:?}");
    }
    let mut d = dirs();
    d.add(Layer::Session, dir("/work/lib"), S);
    d.remove(Layer::Session, &dir("/work/lib/"), S);
    assert!(!d.contains(&lib, S), "added then removed");
    assert!(!dirs().contains(&lib, S), "not named anywhere");
    // Removing from one layer leaves the other layers and the primary directory.
    let mut d = dirs();
    d.add(Layer::Options, dir("/work/lib"), S);
    d.add(Layer::Session, dir("/work/lib"), S);
    d.remove(Layer::Session, &dir("/work/lib"), S);
    d.remove(Layer::Session, &dir("/work/proj"), S);
    assert!(d.contains(&lib, S));
    assert!(d.contains(&path("/work/proj/a"), S));
    // A layer holds a directory once.
    let mut d = dirs();
    d.add(Layer::Session, dir("/work/lib"), S);
    d.add(Layer::Session, dir("/work/lib"), S);
    assert_eq!(d.all().count(), 2);
}

#[test]
fn working_dirs_untrusted_root_is_not_added_ts_0753_module_level() {
    // The trust filter of C001-T-035 withholds the shared file's "/"; without it, home is outside.
    assert!(!dirs().contains(&path("/home/u/.ssh/id_ed25519"), S));
    let mut d = dirs();
    d.add(Layer::ProjectSettings, dir("/"), S);
    assert!(
        d.contains(&path("/home/u/.ssh/id_ed25519"), S),
        "what trust must prevent"
    );
}

#[test]
fn working_dirs_read_only_file_tools_inside_and_outside_ts_0754() {
    let d = dirs();
    let cwd = Path::new("/work/proj");
    let rows = [
        ("/work/proj/src/main.rs", true),
        (slash_text(&search_path(None, cwd)).as_str(), true),
        ("/work/proj/src", true),
        ("/etc/hosts", false),
        ("/etc", false),
        ("/work/proj2/a.txt", false), // C001-TS-0751: a sibling with a common prefix
        ("/work", false),
    ]
    .map(|(p, inside)| (p.to_owned(), inside));
    for (p, inside) in rows {
        assert_eq!(d.contains(&path(&p), S), inside, "{p}");
    }
    assert_eq!(search_path(Some(Path::new("/etc")), cwd), Path::new("/etc"));
}

#[test]
fn working_dirs_protected_writes_ts_0755_and_ts_0756() {
    for p in [
        "/work/proj/.git/config",
        "/work/proj/vendor/lib/.git/HEAD",
        "/work/proj/.vscode/settings.json",
        "/work/proj/.idea/workspace.xml",
        "/work/proj/.husky/pre-commit",
        "/work/proj/.cargo/config.toml",
        "/work/proj/.devcontainer/devcontainer.json",
        "/work/proj/.claude/settings.local.json",
        "/work/proj/.oxigent/anything.json",
        "/home/u/.oxigent/trust.json",
        "/work/proj/.mcp.json",
        "/work/proj/.claude.json",
        "/home/u/.bashrc",
        "/home/u/.zshrc",
        "/home/u/.gitconfig",
        "/work/proj/.npmrc",
        "/home/u/.bash_profile",
        "/home/u/.git-credentials",
        "/work/proj/.gitmodules",
        "/home/u/.pypirc",
        "/home/u/.config/git/config",
        "/home/u/.m2/settings.xml",
        "/work/proj/.git",
        "/home/u/.config/fish/config.fish",
        "/home/u/.gradle/gradle.properties",
        "/work/proj/NuGet.Config",
    ] {
        assert!(is_protected(&path(p), S), "{p}");
    }
}

#[test]
fn working_dirs_look_alike_names_are_not_protected_ts_0757() {
    for p in [
        "/work/proj/src/git/mod.rs",
        "/work/proj/docs/claude.md",
        "/work/proj/my.vscode/notes.md",
        "/work/proj/.gitignore",
        "/work/proj/config/git/config",
        "/work/proj/.github/workflows/ci.yml",
    ] {
        assert!(!is_protected(&path(p), S), "{p}");
    }
}

#[test]
fn working_dirs_outside_blocks_ts_0759_and_ts_0760() {
    let d = dirs();
    let reads = OutsideBlocks {
        reads: true,
        writes: false,
    };
    let writes = OutsideBlocks {
        reads: false,
        writes: true,
    };
    assert!(reads.denies_read(&d, &path("/etc/hosts"), S));
    assert!(
        reads.denies_read(&d, &path("/etc"), S),
        "a Grep search path"
    );
    assert!(!reads.denies_read(&d, &path("/work/proj/notes.txt"), S));
    assert!(!OutsideBlocks::default().denies_read(&d, &path("/etc/hosts"), S));
    assert!(!reads.denies_write(&d, &path("/tmp/out.txt"), S));
    assert!(writes.denies_write(&d, &path("/tmp/out.txt"), S));
    assert!(writes.denies_write(&d, &path("/work/other/a.txt"), S));
    assert!(!writes.denies_write(&d, &path("/work/proj/out.txt"), S));
    // A path without a resolved form is outside: never approved, always blocked.
    let unresolved = PathForms::from_text("/work/proj/x".to_owned(), None);
    assert!(!d.contains(&unresolved, S));
    assert!(writes.denies_write(&d, &unresolved, S));
}

#[test]
fn working_dirs_read_deny_applies_to_search_paths_ts_0761() {
    let base = PatternBase::new(vec!["/work/proj".to_owned()], vec![]);
    let secrets = PathMatcher::new(&["/secrets/**".to_owned()], &base);
    assert!(secrets.matches_search_for_restriction(&path("/work/proj/secrets"), S));
    let glob_star = PathMatcher::new(&["/secrets/*".to_owned()], &base);
    assert!(glob_star.matches_search_for_restriction(&path("/work/proj/secrets"), S));
    assert!(secrets.matches_search_for_restriction(&path("/work/proj/secrets/sub"), S));
    assert!(!secrets.matches_search_for_restriction(&path("/work/proj/src"), S));
    assert!(!secrets.matches_search_for_restriction(&path("/work/proj/secrets-old"), S));
    let whole = PathMatcher::new(&["//work/proj".to_owned()], &base);
    let cwd = slash_text(&search_path(None, Path::new("/work/proj")));
    assert!(
        whole.matches_search_for_restriction(&path(&cwd), S),
        "a Grep call with no path"
    );
    // A rule for some files only does not deny searching the directories that hold them.
    let pem = PathMatcher::new(&["*.pem".to_owned()], &base);
    assert!(!pem.matches_search_for_restriction(&path("/work/proj/src"), S));
    assert!(!secrets.matches_search_for_restriction(&path("/work/proj"), S));
}

#[test]
fn working_dirs_letter_case_of_protected_names_ts_0787() {
    for p in [
        "/work/proj/.GIT/config",
        "/work/proj/.Vscode/settings.json",
        "/work/proj/.NPMRC",
    ] {
        assert!(is_protected(&path(p), CaseRule::Insensitive), "{p}");
        assert!(
            is_protected(&path(p), CaseRule::Unknown),
            "{p}: stricter outcome"
        );
    }
    assert!(!is_protected(
        &path("/work/proj/.GIT/config"),
        CaseRule::Sensitive
    ));
    assert!(!is_protected_text("/work/proj/.GIT/config", false));
    // Containment follows the case rule too.
    assert!(dirs().contains(&path("/WORK/proj/a"), CaseRule::Insensitive));
    assert!(!dirs().contains(&path("/WORK/proj/a"), CaseRule::Sensitive));
    assert!(
        !dirs().contains(&path("/WORK/proj/a"), CaseRule::Unknown),
        "stricter: outside"
    );
}

#[test]
fn working_dirs_case_tagged_rows_on_this_file_system() {
    // C001-TS-0787 on the runner's temporary directory, tagged by OXIGENT_TEST_FS_CASE.
    let root = std::env::temp_dir().join(format!("oxigent-wd-case-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let probe = root.join(".GIT").join("config");
    let rule = case_rule_at(&probe);
    let protected = is_protected(&forms(&probe, &root), rule);
    match std::env::var("OXIGENT_TEST_FS_CASE").as_deref() {
        Ok("insensitive") => assert!(protected, "case-insensitive file system: asked"),
        Ok("sensitive") if cfg!(target_os = "linux") => assert!(!protected, "runs silently"),
        _ => {}
    }
    // Real directories: both forms inside the canonical primary directory.
    let d = WorkingDirs::new(DirForms::of(&root, &root));
    assert!(d.contains(&forms(Path::new("new/file.txt"), &root), rule));
    assert!(!d.contains(&forms(Path::new("../elsewhere.txt"), &root), rule));
    let _ = std::fs::remove_dir_all(&root);
}
