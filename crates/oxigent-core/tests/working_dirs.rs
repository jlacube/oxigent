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

// ---- C001-T-120: the C001-TC-039 scenarios as written ---------------------------------------------
// The scenarios' paths map onto temporary directories: "/work/proj" is the primary working
// directory, "/home/u" the home directory, "/etc", "/tmp", "/work/lib" and "/work/other"
// directories outside it.

mod common;

use std::path::PathBuf;

use common::settings::{Opts, Project, Seen, observe, recording_deny, temp};
use oxigent_core::settings::sources::Source;
use oxigent_protocol::{
    PermissionMode, PermissionUpdate, PermissionUpdateKind, RuleBehavior, UpdateDestination,
};
use serde_json::{Value, json};

struct World {
    p: Project,
    home: PathBuf,
    etc: PathBuf,
    tmp: PathBuf,
    lib: PathBuf,
    other: PathBuf,
}

impl World {
    fn new(name: &str) -> Self {
        let w = Self {
            p: Project::new(name),
            home: temp(&format!("{name}-home")),
            etc: temp(&format!("{name}-etc")),
            tmp: temp(&format!("{name}-tmp")),
            lib: temp(&format!("{name}-lib")),
            other: temp(&format!("{name}-other")),
        };
        for dir in [
            w.p.cwd.join("src"),
            w.p.cwd.join("secrets"),
            w.p.cwd.join(".git"),
            w.lib.join("src"),
            w.home.join(".ssh"),
        ] {
            std::fs::create_dir_all(dir).unwrap();
        }
        for file in [
            w.p.cwd.join("src/main.rs"),
            w.p.cwd.join("notes.txt"),
            w.p.cwd.join(".git/config"),
            w.lib.join("src/lib.rs"),
            w.etc.join("hosts"),
            w.home.join(".ssh/id_ed25519"),
            w.other.join("a.txt"),
        ] {
            std::fs::write(file, "fn main() {}").unwrap();
        }
        w
    }

    /// The scenario path `text` on this world's directories.
    fn path(&self, text: &str) -> PathBuf {
        for (prefix, dir) in [
            ("/work/proj", &self.p.cwd),
            ("/home/u", &self.home),
            ("/etc", &self.etc),
            ("/tmp", &self.tmp),
            ("/work/lib", &self.lib),
            ("/work/other", &self.other),
        ] {
            if let Some(rest) = text.strip_prefix(prefix) {
                return rest
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .fold(dir.clone(), |acc, s| acc.join(s));
            }
        }
        panic!("unmapped path {text}");
    }

    fn opts(&self, rules: &[(RuleBehavior, &str)], mode: Option<PermissionMode>) -> Opts {
        Opts {
            rules: rules.iter().map(|(b, t)| (*b, (*t).to_owned())).collect(),
            mode,
            home: Some(self.home.clone()),
            ..Opts::default()
        }
    }

    async fn run(
        &self,
        opts: &Opts,
        programmatic: Option<Value>,
        call: (&'static str, Value),
    ) -> Seen {
        let (callback, asked) = recording_deny();
        let s = self
            .p
            .start_with(&self.p.cwd, &[], false, programmatic, Some(callback), opts);
        observe(s.engine, &asked, call.0, call.1).await
    }
}

/// A scenario row: a setting, the rules, the call and the outcome.
type Row<'a, T> = (T, Vec<(RuleBehavior, &'a str)>, (&'static str, Value), Seen);

fn file(tool: &'static str, path: &Path) -> (&'static str, Value) {
    (
        tool,
        json!({"file_path": path.to_string_lossy(), "content": "x", "old_string": "a", "new_string": "b"}),
    )
}

fn grep(pattern: &str, path: Option<&Path>) -> (&'static str, Value) {
    match path {
        Some(p) => (
            "Grep",
            json!({"pattern": pattern, "path": p.to_string_lossy()}),
        ),
        None => ("Grep", json!({"pattern": pattern})),
    }
}

fn glob(pattern: &str, path: Option<&Path>) -> (&'static str, Value) {
    match path {
        Some(p) => (
            "Glob",
            json!({"pattern": pattern, "path": p.to_string_lossy()}),
        ),
        None => ("Glob", json!({"pattern": pattern})),
    }
}

fn bash(command: &str) -> (&'static str, Value) {
    ("Bash", json!({"command": command}))
}

#[tokio::test]
async fn working_dirs_scenario_added_and_removed_directories_ts_0752() {
    for how in [
        "option",
        "user file",
        "session add",
        "add then remove",
        "nowhere",
    ] {
        let w = World::new("ts0752");
        let target = w.path("/work/lib/src/lib.rs");
        let mut opts = w.opts(&[], None);
        let mut sources = vec![];
        match how {
            "option" => opts.dirs.push(w.lib.clone()),
            "user file" => {
                w.p.user(
                    json!({"permissions": {"additionalDirectories": [w.lib.to_string_lossy()]}}),
                );
                sources.push(Source::User);
            }
            _ => {}
        }
        let (callback, asked) = recording_deny();
        let s =
            w.p.start_with(&w.p.cwd, &sources, false, None, Some(callback), &opts);
        let update = |kind| PermissionUpdate::new(kind, UpdateDestination::Session);
        if how == "session add" || how == "add then remove" {
            s.engine
                .apply_updates(&[update(PermissionUpdateKind::AddDirectories {
                    directories: vec![w.lib.clone()],
                })]);
        }
        if how == "add then remove" {
            s.engine
                .apply_updates(&[update(PermissionUpdateKind::RemoveDirectories {
                    directories: vec![w.lib.clone()],
                })]);
        }
        let expected = if matches!(how, "add then remove" | "nowhere") {
            Seen::Asked
        } else {
            Seen::Silent
        };
        assert_eq!(
            observe(s.engine, &asked, "Read", file("Read", &target).1).await,
            expected,
            "{how}"
        );
    }
}

#[tokio::test]
async fn working_dirs_scenario_an_untrusted_shared_file_cannot_add_a_directory_ts_0753() {
    let w = World::new("ts0753");
    w.p.project(json!({"permissions": {"additionalDirectories": ["/"]}}));
    let (callback, asked) = recording_deny();
    let s = w.p.start_with(
        &w.p.cwd,
        &[Source::Project],
        false,
        None,
        Some(callback),
        &w.opts(&[], None),
    );
    let key = w.path("/home/u/.ssh/id_ed25519");
    assert_eq!(
        observe(s.engine, &asked, "Read", file("Read", &key).1).await,
        Seen::Asked
    );
}

#[tokio::test]
async fn working_dirs_scenario_read_only_file_tools_inside_and_outside_ts_0754() {
    let w = World::new("ts0754");
    for (call, expected) in [
        (
            file("Read", &w.path("/work/proj/src/main.rs")),
            Seen::Silent,
        ),
        (glob("**/*.rs", None), Seen::Silent),
        (
            grep("fn main", Some(&w.path("/work/proj/src"))),
            Seen::Silent,
        ),
        (file("Read", &w.path("/etc/hosts")), Seen::Asked),
        (grep("root", Some(&w.path("/etc"))), Seen::Asked),
    ] {
        let shown = format!("{call:?}");
        assert_eq!(
            w.run(&w.opts(&[], None), None, call).await,
            expected,
            "{shown}"
        );
    }
}

#[tokio::test]
async fn working_dirs_scenario_protected_writes_per_mode_and_rule_ts_0755() {
    use PermissionMode::{AcceptEdits, BypassPermissions, Default as DefaultMode, DontAsk};
    let w = World::new("ts0755");
    let config = w.path("/work/proj/.git/config");
    let rows: Vec<Row<PermissionMode>> = vec![
        (DefaultMode, vec![], file("Write", &config), Seen::Asked),
        (AcceptEdits, vec![], file("Edit", &config), Seen::Asked),
        (
            DefaultMode,
            vec![(RuleBehavior::Allow, "Edit(/.git/**)")],
            file("Write", &config),
            Seen::Asked,
        ),
        (
            AcceptEdits,
            vec![],
            bash("echo x > .git/config"),
            Seen::Asked,
        ),
        (DontAsk, vec![], file("Write", &config), Seen::Denied),
        (
            BypassPermissions,
            vec![],
            file("Write", &config),
            Seen::Silent,
        ),
        (
            BypassPermissions,
            vec![(RuleBehavior::Deny, "Edit(/.git/**)")],
            file("Write", &config),
            Seen::Denied,
        ),
    ];
    for (mode, rules, call, expected) in rows {
        let shown = format!("{mode:?} {rules:?} {}", call.0);
        assert_eq!(
            w.run(&w.opts(&rules, Some(mode)), None, call).await,
            expected,
            "{shown}"
        );
    }
}

#[tokio::test]
async fn working_dirs_scenario_each_protected_path_prompts_in_accept_edits_ts_0756() {
    let w = World::new("ts0756");
    let mut opts = w.opts(&[], Some(PermissionMode::AcceptEdits));
    opts.dirs.push(w.home.clone());
    for path in [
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
        // The C001-T-135 extension of C001-TC-039 (defect D-034).
        "/home/u/.bash_aliases",
        "/home/u/.bashrc.d/10-path.sh",
    ] {
        assert_eq!(
            w.run(&opts, None, file("Write", &w.path(path))).await,
            Seen::Asked,
            "{path}"
        );
    }
}

#[tokio::test]
async fn working_dirs_scenario_look_alike_names_are_not_protected_ts_0757() {
    let w = World::new("ts0757");
    for path in [
        "/work/proj/src/git/mod.rs",
        "/work/proj/docs/claude.md",
        "/work/proj/my.vscode/notes.md",
    ] {
        let opts = w.opts(&[], Some(PermissionMode::AcceptEdits));
        assert_eq!(
            w.run(&opts, None, file("Write", &w.path(path))).await,
            Seen::Silent,
            "{path}"
        );
    }
}

#[tokio::test]
async fn working_dirs_scenario_block_reads_outside_ts_0759() {
    let w = World::new("ts0759");
    let etc_rule = format!("Read({}/**)", absolute(&w.etc));
    let rows: Vec<Row<bool>> = vec![
        (
            true,
            vec![],
            file("Read", &w.path("/etc/hosts")),
            Seen::Denied,
        ),
        (
            true,
            vec![(RuleBehavior::Allow, etc_rule.as_str())],
            file("Read", &w.path("/etc/hosts")),
            Seen::Denied,
        ),
        (
            true,
            vec![],
            grep("root", Some(&w.path("/etc"))),
            Seen::Denied,
        ),
        (
            true,
            vec![],
            file("Read", &w.path("/work/proj/notes.txt")),
            Seen::Silent,
        ),
        (
            false,
            vec![],
            file("Read", &w.path("/etc/hosts")),
            Seen::Asked,
        ),
    ];
    for (value, rules, call, expected) in rows {
        let shown = format!("{value} {rules:?} {call:?}");
        let programmatic = json!({"permissions": {"blockReadsOutsideWorkingDirectories": value}});
        assert_eq!(
            w.run(&w.opts(&rules, None), Some(programmatic), call).await,
            expected,
            "{shown}"
        );
    }
}

#[tokio::test]
async fn working_dirs_scenario_block_writes_outside_ts_0760() {
    use PermissionMode::{AcceptEdits, BypassPermissions};
    let w = World::new("ts0760");
    let out = w.path("/tmp/out.txt");
    let redirect = format!("echo x > {}", slash_text(&out));
    for (mode, call, expected) in [
        (BypassPermissions, file("Write", &out), Seen::Denied),
        (
            AcceptEdits,
            file("Edit", &w.path("/work/other/a.txt")),
            Seen::Denied,
        ),
        (BypassPermissions, bash(&redirect), Seen::Denied),
        (
            AcceptEdits,
            file("Write", &w.path("/work/proj/out.txt")),
            Seen::Silent,
        ),
    ] {
        let shown = format!("{mode:?} {call:?}");
        let programmatic = json!({"permissions": {"blockWritesOutsideWorkingDirectories": true}});
        assert_eq!(
            w.run(&w.opts(&[], Some(mode)), Some(programmatic), call)
                .await,
            expected,
            "{shown}"
        );
        assert!(!out.exists());
    }
}

#[tokio::test]
async fn working_dirs_scenario_read_deny_on_search_paths_ts_0761() {
    let w = World::new("ts0761");
    let cwd_rule = format!("Read({})", absolute(&w.p.cwd));
    let secrets = w.path("/work/proj/secrets");
    for (rule, call) in [
        ("Read(/secrets/**)", grep("key", Some(&secrets))),
        ("Read(/secrets/**)", glob("*", Some(&secrets))),
        (cwd_rule.as_str(), grep("key", None)),
    ] {
        let shown = format!("{rule} {call:?}");
        assert_eq!(
            w.run(&w.opts(&[(RuleBehavior::Deny, rule)], None), None, call)
                .await,
            Seen::Denied,
            "{shown}"
        );
    }
}

#[tokio::test]
async fn working_dirs_scenario_letter_case_of_protected_names_ts_0787() {
    let w = World::new("ts0787");
    let opts = w.opts(&[], Some(PermissionMode::AcceptEdits));
    match std::env::var("OXIGENT_TEST_FS_CASE").as_deref() {
        Ok("insensitive") => {
            for path in [
                "/work/proj/.GIT/config",
                "/work/proj/.Vscode/settings.json",
                "/work/proj/.NPMRC",
            ] {
                assert_eq!(
                    w.run(&opts, None, file("Write", &w.path(path))).await,
                    Seen::Asked,
                    "{path}"
                );
            }
        }
        Ok("sensitive") if cfg!(target_os = "linux") => {
            let path = w.path("/work/proj/.GIT/config");
            assert_eq!(w.run(&opts, None, file("Write", &path)).await, Seen::Silent);
        }
        _ => {}
    }
    // macOS case-sensitive volume: the case rule is Unknown (C001-IF-011 §6, C001-RISK-018
    // accepted), so the protected name keeps prompting there.
    if let Ok(volume) = std::env::var("OXIGENT_TEST_CS_VOLUME") {
        let root = Path::new(&volume).join(format!("ts0787-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let cwd = std::fs::canonicalize(&root).unwrap();
        let p = Project {
            cwd: cwd.clone(),
            storage: temp("ts0787-store"),
        };
        let (callback, asked) = recording_deny();
        let s = p.start_with(&cwd, &[], false, None, Some(callback), &opts);
        let path = cwd.join(".GIT").join("config");
        assert_eq!(
            observe(s.engine, &asked, "Write", file("Write", &path).1).await,
            Seen::Asked
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// The `//` absolute form of `path` (on Windows the drive follows the second slash).
fn absolute(path: &Path) -> String {
    let text = slash_text(path);
    format!("//{}", text.strip_prefix('/').unwrap_or(&text))
}
