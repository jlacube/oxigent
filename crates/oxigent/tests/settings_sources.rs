//! C001-TS-0810 (C001-T-032): with the sources [user, project, local] selected and some or all of
//! their files missing, the query starts, sends its first model request and the diagnostics
//! channel holds no warning (C001-REQ-0809). The module-level part of C001-TC-030 is
//! `crates/oxigent-core/tests/settings_sources.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use futures_util::StreamExt;
use oxigent::{Diagnostic, DiagnosticLevel, Options, SettingSource, query};
use oxigent_it::mock_api::{MockApi, Response, fixtures};

fn temp(name: &str, n: usize) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("oxigent-ts0810-{name}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test]
async fn settings_sources_missing_files_of_selected_sources_ts_0810() {
    // Row 1: the user file is missing; rows 2 and 3 drop the local and the project files too.
    for row in 0..3 {
        let cwd = temp("proj", row);
        let storage = temp("store", row);
        if row < 2 {
            std::fs::create_dir_all(cwd.join(".claude")).unwrap();
            std::fs::write(cwd.join(".claude").join("settings.json"), "{}").unwrap();
        }
        if row == 0 {
            std::fs::write(cwd.join(".claude").join("settings.local.json"), "{}").unwrap();
        }
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        let seen: Arc<Mutex<Vec<Diagnostic>>> = Arc::default();
        let sink = Arc::clone(&seen);
        let options = Options::builder()
            .cwd(&cwd)
            .storage_dir(&storage)
            .api_key("sk-ant-test")
            .base_url(api.base_url())
            .setting_sources([
                SettingSource::User,
                SettingSource::Project,
                SettingSource::Local,
            ])
            .diagnostics(move |d: &Diagnostic| sink.lock().unwrap().push(d.clone()))
            .build()
            .unwrap();
        let messages: Vec<_> = query("Hi", options).collect().await;
        assert!(
            messages.iter().all(Result::is_ok),
            "row {row}: {messages:?}"
        );
        assert_eq!(
            api.requests().len(),
            1,
            "row {row}: the first model request is sent"
        );
        let warnings: Vec<_> = seen
            .lock()
            .unwrap()
            .iter()
            .filter(|d| d.level <= DiagnosticLevel::Warning)
            .cloned()
            .collect();
        assert!(warnings.is_empty(), "row {row}: no warning: {warnings:?}");
        assert!(
            !storage.join("settings.json").exists(),
            "row {row}: nothing written"
        );
    }
}
