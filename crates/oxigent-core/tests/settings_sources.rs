//! C001-TC-030, module level (C001-T-032): the files of each selection of settings sources for
//! the default and a configured storage directory, the raw JSON per layer, a missing file as an
//! empty layer, and Claude Code's files never opened nor written (C001-REQ-0801 to C001-REQ-0807,
//! C001-REQ-0809, C001-REQ-0819). C001-TS-0810 runs in `crates/oxigent/tests/settings_sources.rs`
//! because it starts a query; C001-T-035 and C001-T-036 add the other scenarios of C001-TC-030
//! to this file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use oxigent_core::permission::rules::Layer;
use oxigent_core::settings::load::{Content, load, load_blocking};
use oxigent_core::settings::sources::{Source, SourceFile, files};
use oxigent_core::store::dir::resolve;
use oxigent_core::store::key::{canonical_path, find_project_dir, project_dir_blocking};
use serde_json::json;

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-sources-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

fn layers(f: &[SourceFile]) -> Vec<(Layer, PathBuf)> {
    f.iter().map(|s| (s.layer, s.path.clone())).collect()
}

#[test]
fn settings_sources_files_of_each_selection() {
    let storage = PathBuf::from("/store");
    let cwd = PathBuf::from("/work/proj");
    let saved_path = PathBuf::from("/store/projects/k/permissions.json");
    let saved = Some(saved_path.clone());
    let local = cwd.join(".claude").join("settings.local.json");
    let project = cwd.join(".claude").join("settings.json");
    let user = storage.join("settings.json");
    assert!(
        files(&[], &storage, &cwd, saved.clone()).is_empty(),
        "no source, no file"
    );
    assert_eq!(
        layers(&files(&[Source::User], &storage, &cwd, saved.clone())),
        [(Layer::UserSettings, user.clone())]
    );
    assert_eq!(
        layers(&files(&[Source::Project], &storage, &cwd, saved.clone())),
        [(Layer::ProjectSettings, project.clone())]
    );
    assert_eq!(
        layers(&files(&[Source::Local], &storage, &cwd, saved.clone())),
        [
            (Layer::SavedPermissions, saved_path.clone()),
            (Layer::LocalSettings, local.clone())
        ],
        "the saved-permission file comes with the local source only, directly above it"
    );
    assert_eq!(
        layers(&files(&[Source::Local], &storage, &cwd, None)),
        [(Layer::LocalSettings, local.clone())]
    );
    assert_eq!(
        layers(&files(
            &[Source::User, Source::Project, Source::Local],
            &storage,
            &cwd,
            saved.clone()
        )),
        [
            (Layer::SavedPermissions, saved_path),
            (Layer::LocalSettings, local),
            (Layer::ProjectSettings, project),
            (Layer::UserSettings, user),
        ]
    );
}

#[test]
fn settings_sources_the_storage_directory_moves_the_user_file() {
    let configured = PathBuf::from("/tenants/a");
    let storage = resolve(Some(&configured)).unwrap();
    let f = files(&[Source::User], &storage, Path::new("/w"), None);
    assert_eq!(f[0].path, configured.join("settings.json"));
    if let Some(home) = std::env::home_dir() {
        let default = resolve(None).unwrap();
        let f = files(&[Source::User], &default, Path::new("/w"), None);
        assert_eq!(f[0].path, home.join(".oxigent").join("settings.json"));
    }
}

#[test]
fn settings_sources_claude_code_files_are_never_named() {
    let home = std::env::home_dir().unwrap_or_else(|| PathBuf::from("/home/u"));
    let storage = home.join(".oxigent");
    let cwd = PathBuf::from("/work/proj");
    let all = files(
        &[Source::User, Source::Project, Source::Local],
        &storage,
        &cwd,
        Some(storage.join("projects/k/permissions.json")),
    );
    for file in &all {
        assert!(
            !file.path.starts_with(home.join(".claude")),
            "{}",
            file.path.display()
        );
        assert_ne!(file.path.file_name().unwrap(), ".claude.json");
        // Project files only in the primary working directory, never in its parents.
        if file.path.starts_with("/work") {
            assert_eq!(file.path.parent().unwrap().parent().unwrap(), cwd);
        }
    }
}

#[tokio::test]
async fn settings_sources_layers_hold_the_raw_json_and_missing_files_are_empty() {
    let cwd = temp("load");
    let storage = temp("load-store");
    std::fs::create_dir_all(cwd.join(".claude")).unwrap();
    let project = json!({"permissions": {"allow": ["Bash(make *)"]}, "unknownKey": 1});
    std::fs::write(
        cwd.join(".claude").join("settings.json"),
        project.to_string(),
    )
    .unwrap();
    std::fs::write(cwd.join(".claude").join("settings.local.json"), "{not json").unwrap();
    let f = files(
        &[Source::User, Source::Project, Source::Local],
        &storage,
        &cwd,
        None,
    );
    let loaded = load(f).await;
    let by_layer: BTreeMap<String, Content> = loaded
        .into_iter()
        .map(|l| (format!("{:?}", l.layer), l.content))
        .collect();
    assert_eq!(
        by_layer["ProjectSettings"],
        Content::Json(project),
        "the raw JSON, unknown keys kept"
    );
    assert!(
        matches!(by_layer["LocalSettings"], Content::Invalid(_)),
        "kept for validation (C001-T-033)"
    );
    assert_eq!(
        by_layer["UserSettings"],
        Content::Missing,
        "a missing file is an empty layer"
    );
    // A missing .claude directory gives empty layers too.
    let bare = temp("bare");
    let loaded = load_blocking(&files(
        &[Source::Project, Source::Local],
        &storage,
        &bare,
        None,
    ));
    assert!(loaded.iter().all(|l| l.content == Content::Missing));
}

/// Every entry below `root`: files with their modification time, directories by name only
/// (NTFS updates a directory's time lazily after an earlier write in it).
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<SystemTime>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path.clone());
                out.insert(path, None);
            } else {
                out.insert(path, Some(entry.metadata().unwrap().modified().unwrap()));
            }
        }
    }
    out
}

#[test]
fn settings_sources_loading_writes_nothing() {
    let cwd = temp("nowrite");
    let storage = temp("nowrite-store");
    std::fs::create_dir_all(cwd.join(".claude")).unwrap();
    std::fs::write(cwd.join(".claude").join("settings.json"), "{}").unwrap();
    // Read-only fixture files still load (opened read-only, C001-REQ-0819).
    let file = cwd.join(".claude").join("settings.json");
    let mut permissions = std::fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&file, permissions).unwrap();
    let before = (snapshot(&cwd), snapshot(&storage));
    let loaded = load_blocking(&files(
        &[Source::User, Source::Project, Source::Local],
        &storage,
        &cwd,
        None,
    ));
    assert_eq!(loaded.len(), 3);
    assert_eq!(
        (snapshot(&cwd), snapshot(&storage)),
        before,
        "nothing created, modified or deleted"
    );
}

#[test]
fn settings_sources_the_saved_permission_file_is_found_without_creating_anything() {
    let storage = temp("saved");
    let cwd = temp("saved-cwd");
    let canonical = canonical_path(&cwd).unwrap();
    assert_eq!(find_project_dir(&storage, &canonical).unwrap(), None);
    assert!(
        !storage.join("projects").exists(),
        "never created on a read"
    );
    let dir = project_dir_blocking(&storage, &canonical).unwrap();
    assert_eq!(find_project_dir(&storage, &canonical).unwrap(), Some(dir));
}
