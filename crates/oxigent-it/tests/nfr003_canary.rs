//! C001-TC-093 (C001-T-091): the C001-NFR-003 canary method. Random canary values for every
//! secret kind go through the SDK and through the `oxigent` binary, against the mock Messages API
//! server, in five runs: success, retried request, authentication failure, key-helper failure and
//! a slow key helper (11 s, so the warning of C001-REQ-0209 is emitted, SW-B-06). Every captured
//! output is searched for each canary and each of its 8-character substrings; the threshold is 0
//! occurrences.
//!
//! - **Secret kinds:** the API-key option and `ANTHROPIC_API_KEY`, the bearer-token option and
//!   `ANTHROPIC_AUTH_TOKEN`, the key-helper output (option and `apiKeyHelper` settings key), and
//!   the values of the `env` option and of the `env` settings key. In the SDK runs the two
//!   variables come through the `env` settings key (the merged environment, C001-REQ-0815); in
//!   the CLI runs through the process environment and the user settings file.
//! - **Credential variants:** each run kind is repeated with each credential source as the one
//!   the resolver takes; every canary of a lower source stays set too.
//! - **Captured outputs (SDK):** the diagnostics sink at level `Trace`; `{:?}` of every message
//!   and its JSON form; `{:?}` and `{}` of the errors, of the options, of the settings value and
//!   of a `Secret`; every file under the storage directory's `projects/` (transcripts and spilled
//!   tool output: the success run's Bash call prints more than the 30 000-character limit).
//! - **Captured outputs (CLI):** standard output and standard error in the `text`, `json` and
//!   `jsonl` formats, and every file under `<home>/.oxigent/projects/`.
//!
//! - **URL user info (Q-dod017obs-01):** the canary of a URL is its user info in an otherwise
//!   fixed URL. The SDK runs:
//!   - invalid base URLs (ERR-CFG-016) through the base-URL option, `ANTHROPIC_BASE_URL` in the
//!     process environment (a child test process) and `ANTHROPIC_BASE_URL` in the `env` settings
//!     key;
//!   - refused connections (ERR-API-008) through a base URL and through `HTTPS_PROXY`.
//!
//!   The CLI runs the same, except the base-URL option run. Each run checks its error before
//!   the scan.
//!
//! Each test writes its report to `target/nfr-reports/canary-report/` (C001-DOD-016).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{
    DiagnosticLevel, Message, Options, OptionsBuilder, PermissionMode, RetryPolicy, Secret,
    Settings, query,
};
use oxigent_it::cli::{CliOutput, CliRun, oxigent_binary};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::sink::RecordingSink;
use serde_json::json;
use support::{SCRUBBED, temp_dir, text_response, tool_call};

const WAIT: Duration = Duration::from_secs(120);

/// The wait of a CLI run whose connection is refused: the default retries take about 190 s.
const REFUSED_WAIT: Duration = Duration::from_secs(300);

/// The warning code of a slow key helper (C001-REQ-0209).
const SLOW_CODE: &str = "auth.key_helper_slow";

/// The CLI's warning text of a slow key helper.
const SLOW_TEXT: &str = "took longer than 10 s";

/// A Bash command printing more than the 30 000-character limit, so its output spills.
const SPILLING: &str = "seq 1 20000";

// --- Canaries ----------------------------------------------------------------------------------

/// A random canary of 32 characters from an alphabet without hexadecimal digits or vowels, so no
/// session ID, digest or word of an output matches 8 of its characters by chance.
fn canary(kind: &str) -> String {
    const ALPHABET: &[u8] = b"ghjkmnpqrstvwxyzGHJKMNPQRSTVWXYZ";
    let mut out = String::with_capacity(32);
    while out.len() < 32 {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write(kind.as_bytes());
        let mut bits = hasher.finish();
        for _ in 0..12 {
            out.push(char::from(ALPHABET[usize::try_from(bits % 32).unwrap()]));
            bits /= 32;
        }
    }
    out.truncate(32);
    out
}

/// One canary per secret kind.
#[derive(Debug, Clone)]
struct Canaries {
    api_key_option: String,
    api_key_env: String,
    bearer_option: String,
    auth_token_env: String,
    helper_option: String,
    helper_setting: String,
    env_option: String,
    env_setting: String,
}

impl Canaries {
    fn new() -> Self {
        Self {
            api_key_option: canary("api_key_option"),
            api_key_env: canary("api_key_env"),
            bearer_option: canary("bearer_option"),
            auth_token_env: canary("auth_token_env"),
            helper_option: canary("helper_option"),
            helper_setting: canary("helper_setting"),
            env_option: canary("env_option"),
            env_setting: canary("env_setting"),
        }
    }

    fn all(&self) -> Vec<(&'static str, &str)> {
        vec![
            ("api_key_option", &self.api_key_option),
            ("api_key_env", &self.api_key_env),
            ("bearer_option", &self.bearer_option),
            ("auth_token_env", &self.auth_token_env),
            ("helper_option", &self.helper_option),
            ("helper_setting", &self.helper_setting),
            ("env_option", &self.env_option),
            ("env_setting", &self.env_setting),
        ]
    }
}

/// A helper command printing `value`; `then` follows it.
fn helper(value: &str, before: &str, then: &str) -> String {
    format!("{before}printf '%s\\n' {value}{then}")
}

// --- The scanner -------------------------------------------------------------------------------

/// One occurrence: which canary, which output, the 8-character part found.
#[derive(Debug)]
struct Finding {
    canary: &'static str,
    output: String,
    part: String,
}

/// The captured outputs of every run, scanned at the end.
#[derive(Default)]
struct Scan {
    outputs: Vec<(String, String)>,
}

impl Scan {
    fn add(&mut self, label: impl Into<String>, text: impl Into<String>) {
        self.outputs.push((label.into(), text.into()));
    }

    /// Every file under `dir`, read as text.
    fn add_files(&mut self, label: &str, dir: &Path) -> usize {
        let mut count = 0;
        for file in files_under(dir) {
            let bytes = std::fs::read(&file).unwrap_or_default();
            self.add(
                format!("{label}: {}", file.display()),
                String::from_utf8_lossy(&bytes).into_owned(),
            );
            count += 1;
        }
        count
    }

    fn findings(&self, canaries: &Canaries) -> Vec<Finding> {
        let mut found = Vec::new();
        for (name, value) in canaries.all() {
            for (label, text) in &self.outputs {
                if let Some(part) = (0..=value.len() - 8)
                    .map(|i| &value[i..i + 8])
                    .find(|part| text.contains(part))
                {
                    found.push(Finding {
                        canary: name,
                        output: label.clone(),
                        part: part.to_owned(),
                    });
                }
            }
        }
        found
    }
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

fn report(name: &str, scan: &Scan, findings: &[Finding], runs: &[String], slow: bool) {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        PathBuf::from,
    );
    let dir = target.join("nfr-reports").join("canary-report");
    std::fs::create_dir_all(&dir).unwrap();
    let report = json!({
        "nfr": "C001-NFR-003",
        "threshold": 0,
        "platform": std::env::consts::OS,
        "runs": runs,
        "outputs_scanned": scan.outputs.len(),
        "bytes_scanned": scan.outputs.iter().map(|(_, t)| t.len()).sum::<usize>(),
        "slow_helper_warning_captured": slow,
        "occurrences": findings.iter().map(|f| json!({
            "canary": f.canary, "output": f.output, "part": f.part,
        })).collect::<Vec<_>>(),
    });
    let file = dir.join(format!(
        "nfr003_canary-{name}-{}.json",
        std::env::consts::OS
    ));
    std::fs::write(&file, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    println!(
        "C001-NFR-003 {name}: {} runs, {} outputs scanned, {} occurrences, report {}",
        runs.len(),
        scan.outputs.len(),
        findings.len(),
        file.display()
    );
}

// --- Runs --------------------------------------------------------------------------------------

/// The run kinds of the method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Success,
    Retried,
    AuthFailure,
    HelperFailure,
    SlowHelper,
}

/// The mock's answers for `kind`.
fn script(mock: &MockApi, kind: Kind) {
    match kind {
        Kind::Success => {
            mock.push(Response::sse(&tool_call(
                "msg_1",
                "toolu_1",
                "Bash",
                &json!({"command": SPILLING}),
            )));
            mock.push(Response::sse(&text_response("msg_2", "Done.")));
        }
        Kind::Retried => {
            mock.push(Response::error(529, "overloaded_error", "busy"));
            mock.push(Response::sse(&text_response("msg_1", "Done.")));
        }
        Kind::AuthFailure => {
            for _ in 0..3 {
                mock.push(Response::error(
                    401,
                    "authentication_error",
                    "invalid x-api-key",
                ));
            }
        }
        Kind::HelperFailure => {}
        Kind::SlowHelper => mock.push(Response::sse(&text_response("msg_1", "Done."))),
    }
}

/// The credential source the resolver takes in an SDK run (C001-T-017 order).
#[derive(Debug, Clone, Copy)]
enum SdkSource {
    BearerOption,
    ApiKeyOption,
    HelperOption,
    AuthTokenEnv,
    ApiKeyEnv,
    HelperSetting,
}

const SDK_SOURCES: [SdkSource; 6] = [
    SdkSource::BearerOption,
    SdkSource::ApiKeyOption,
    SdkSource::HelperOption,
    SdkSource::AuthTokenEnv,
    SdkSource::ApiKeyEnv,
    SdkSource::HelperSetting,
];

/// The options of an SDK run: every canary at or below `source` set, diagnostics at `Trace`.
fn sdk_options(
    c: &Canaries,
    source: SdkSource,
    helper_option: Option<String>,
    mock: &MockApi,
    root: &Path,
    sink: &RecordingSink,
) -> (OptionsBuilder, Settings) {
    let rank = source as u8;
    let mut env = serde_json::Map::new();
    for var in SCRUBBED {
        env.insert(var.to_owned(), json!(""));
    }
    env.insert("OXIGENT_CANARY_SETTING".into(), json!(c.env_setting));
    if rank <= SdkSource::AuthTokenEnv as u8 {
        env.insert("ANTHROPIC_AUTH_TOKEN".into(), json!(c.auth_token_env));
    }
    if rank <= SdkSource::ApiKeyEnv as u8 {
        env.insert("ANTHROPIC_API_KEY".into(), json!(c.api_key_env));
    }
    let settings = json!({
        "env": env,
        "apiKeyHelper": helper(&c.helper_setting, "", ""),
    });
    std::fs::create_dir_all(root.join("proj")).unwrap();
    let mut b = Options::builder()
        .storage_dir(root.join("store"))
        .persist_session(true)
        .cwd(root.join("proj"))
        .settings_json(settings.to_string())
        .base_url(mock.base_url())
        .tools(["Bash"])
        .permission_mode(PermissionMode::BypassPermissions)
        .allow_bypass_permissions(true)
        .retry_policy(
            RetryPolicy::default().with_backoff(Duration::from_millis(1), Duration::from_millis(5)),
        )
        .env("OXIGENT_CANARY_OPTION", c.env_option.as_str())
        .diagnostics(sink.clone())
        .diagnostics_level(DiagnosticLevel::Trace);
    if rank <= SdkSource::BearerOption as u8 {
        b = b.bearer_token(c.bearer_option.clone());
    }
    if rank <= SdkSource::ApiKeyOption as u8 {
        b = b.api_key(c.api_key_option.clone());
    }
    let helper_option = helper_option.or_else(|| {
        (rank <= SdkSource::HelperOption as u8).then(|| helper(&c.helper_option, "", ""))
    });
    if let Some(command) = helper_option {
        b = b.key_helper(command);
    }
    let mut value = Settings::default();
    value
        .env
        .insert("OXIGENT_CANARY_SETTING".into(), c.env_setting.clone());
    value.api_key_helper = Some(helper(&c.helper_setting, "", ""));
    (b, value)
}

/// One SDK run; adds its outputs to `scan`; returns whether the slow-helper warning was seen.
async fn sdk_run(
    scan: &mut Scan,
    c: &Canaries,
    label: &str,
    kind: Kind,
    source: SdkSource,
    helper_option: Option<String>,
) -> bool {
    let mock = MockApi::start().await.unwrap();
    script(&mock, kind);
    let root = temp_dir(&format!("nfr003-{label}"));
    let sink = RecordingSink::new();
    let (builder, settings) = sdk_options(c, source, helper_option, &mock, &root, &sink);
    scan.add(
        format!("{label}: {{:?}} of the settings"),
        format!("{settings:?}"),
    );
    let options = builder.build().unwrap();
    scan.add(
        format!("{label}: {{:?}} of the options"),
        format!("{options:?}"),
    );
    let mut q = query("Go", options);
    let mut items = Vec::new();
    while let Some(item) = tokio::time::timeout(WAIT, q.next())
        .await
        .expect("the run ends")
    {
        items.push(item);
    }
    let mut ended = false;
    for item in &items {
        match item {
            Ok(message) => {
                scan.add(
                    format!("{label}: {{:?}} of a message"),
                    format!("{message:?}"),
                );
                scan.add(
                    format!("{label}: JSON of a message"),
                    serde_json::to_string(message).unwrap(),
                );
                ended |= matches!(message, Message::Result(_));
            }
            Err(error) => {
                scan.add(format!("{label}: {{:?}} of an error"), format!("{error:?}"));
                scan.add(format!("{label}: {{}} of an error"), format!("{error}"));
                ended = true;
            }
        }
    }
    assert!(ended, "{label}: no result or error: {items:?}");
    let failed = items.iter().any(|i| match i {
        Ok(Message::Result(r)) => r.is_error,
        Err(_) => true,
        Ok(_) => false,
    });
    let expect_failure = matches!(kind, Kind::AuthFailure | Kind::HelperFailure);
    assert_eq!(failed, expect_failure, "{label}: {items:?}");
    if kind == Kind::Success {
        assert_eq!(mock.requests().len(), 2, "{label}: the Bash call ran");
    }
    let records = sink.records();
    let slow = records.iter().any(|r| r.code.as_deref() == Some(SLOW_CODE));
    for record in &records {
        scan.add(
            format!("{label}: a diagnostic record"),
            format!("{record:?}"),
        );
    }
    let projects = root.join("store").join("projects");
    let files = scan.add_files(&format!("{label}: storage"), &projects);
    if kind == Kind::Success {
        let spilled = files_under(&projects)
            .iter()
            .any(|f| f.components().any(|c| c.as_os_str() == "spill"));
        assert!(spilled, "{label}: the Bash output spilled ({files} files)");
    }
    let _ = std::fs::remove_dir_all(&root);
    slow
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr003_canary_sdk_runs() {
    let c = Canaries::new();
    let mut scan = Scan::default();
    let mut runs = Vec::new();
    for kind in [Kind::Success, Kind::Retried, Kind::AuthFailure] {
        for source in SDK_SOURCES {
            let label = format!("sdk {kind:?} {source:?}");
            sdk_run(&mut scan, &c, &label, kind, source, None).await;
            runs.push(label);
        }
    }
    let failing = helper(&c.helper_option, "", "; exit 1");
    let label = "sdk HelperFailure HelperOption".to_owned();
    sdk_run(
        &mut scan,
        &c,
        &label,
        Kind::HelperFailure,
        SdkSource::HelperOption,
        Some(failing),
    )
    .await;
    runs.push(label);
    let slow_helper = helper(&c.helper_option, "sleep 11; ", "");
    let label = "sdk SlowHelper HelperOption".to_owned();
    let slow = sdk_run(
        &mut scan,
        &c,
        &label,
        Kind::SlowHelper,
        SdkSource::HelperOption,
        Some(slow_helper),
    )
    .await;
    runs.push(label);
    let secret = Secret::from(c.api_key_option.clone());
    scan.add("{:?} of a Secret", format!("{secret:?}"));
    scan.add("{} of a Secret", format!("{secret}"));
    let findings = scan.findings(&c);
    report("sdk", &scan, &findings, &runs, slow);
    assert!(slow, "the slow-helper run captured warning {SLOW_CODE}");
    assert!(findings.is_empty(), "{findings:#?}");
}

// --- CLI runs ----------------------------------------------------------------------------------

/// The credential source the resolver takes in a CLI run.
#[derive(Debug, Clone, Copy)]
enum CliSource {
    AuthTokenEnv,
    ApiKeyEnv,
    ApiKeySettingsEnv,
    HelperSetting,
}

const CLI_SOURCES: [CliSource; 4] = [
    CliSource::AuthTokenEnv,
    CliSource::ApiKeyEnv,
    CliSource::ApiKeySettingsEnv,
    CliSource::HelperSetting,
];

/// One CLI run in `format`; adds its outputs to `scan`; returns whether the slow-helper warning
/// was on standard error.
async fn cli_run(
    scan: &mut Scan,
    c: &Canaries,
    format: &'static str,
    kind: Kind,
    source: CliSource,
    helper_command: Option<String>,
) -> (String, bool) {
    let label = format!("cli {format} {kind:?} {source:?}");
    let mock = MockApi::start().await.unwrap();
    script(&mock, kind);
    let url = mock.base_url();
    let c = c.clone();
    let out: CliOutput = tokio::task::spawn_blocking(move || {
        let mut env = serde_json::Map::new();
        env.insert("OXIGENT_CANARY_SETTING".into(), json!(c.env_setting));
        if matches!(source, CliSource::ApiKeySettingsEnv) {
            env.insert("ANTHROPIC_API_KEY".into(), json!(c.api_key_env));
        }
        let helper_command = helper_command.unwrap_or_else(|| helper(&c.helper_setting, "", ""));
        let mut cli = CliRun::new(oxigent_binary()).base_url(&url).args([
            "Go",
            "--output-format",
            format,
            "--permission-mode",
            "bypassPermissions",
            "--allow-bypass-permissions",
        ]);
        let settings = cli.home().join(".oxigent").join("settings.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(
            &settings,
            json!({"env": env, "apiKeyHelper": helper_command}).to_string(),
        )
        .unwrap();
        cli = match source {
            CliSource::AuthTokenEnv => cli
                .env("ANTHROPIC_AUTH_TOKEN", &c.auth_token_env)
                .env("ANTHROPIC_API_KEY", &c.api_key_env),
            CliSource::ApiKeyEnv => cli
                .env_remove("ANTHROPIC_AUTH_TOKEN")
                .env("ANTHROPIC_API_KEY", &c.api_key_env),
            CliSource::ApiKeySettingsEnv | CliSource::HelperSetting => cli
                .env_remove("ANTHROPIC_AUTH_TOKEN")
                .env_remove("ANTHROPIC_API_KEY"),
        };
        cli.run(WAIT).unwrap()
    })
    .await
    .unwrap();
    let expect_failure = matches!(kind, Kind::AuthFailure | Kind::HelperFailure);
    assert_eq!(out.exit.code != Some(0), expect_failure, "{label}: {out:?}");
    if kind == Kind::Success {
        assert_eq!(mock.requests().len(), 2, "{label}: the Bash call ran");
    }
    scan.add(format!("{label}: standard output"), out.stdout.clone());
    scan.add(format!("{label}: standard error"), out.stderr.clone());
    let projects = out.home().join(".oxigent").join("projects");
    scan.add_files(&format!("{label}: storage"), &projects);
    if kind == Kind::Success {
        let spilled = files_under(&projects)
            .iter()
            .any(|f| f.components().any(|c| c.as_os_str() == "spill"));
        assert!(spilled, "{label}: the Bash output spilled");
    }
    let slow = out.stderr.contains(SLOW_TEXT);
    (label, slow)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr003_canary_cli_runs() {
    let c = Canaries::new();
    let mut scan = Scan::default();
    let mut runs = Vec::new();
    let mut slow_everywhere = true;
    for format in ["text", "json", "jsonl"] {
        for kind in [Kind::Success, Kind::Retried, Kind::AuthFailure] {
            for source in CLI_SOURCES {
                runs.push(cli_run(&mut scan, &c, format, kind, source, None).await.0);
            }
        }
        let failing = helper(&c.helper_setting, "", "; exit 1");
        let (label, _) = cli_run(
            &mut scan,
            &c,
            format,
            Kind::HelperFailure,
            CliSource::HelperSetting,
            Some(failing),
        )
        .await;
        runs.push(label);
        let slow_helper = helper(&c.helper_setting, "sleep 11; ", "");
        let (label, slow) = cli_run(
            &mut scan,
            &c,
            format,
            Kind::SlowHelper,
            CliSource::HelperSetting,
            Some(slow_helper),
        )
        .await;
        assert!(slow, "{label}: the slow-helper warning on standard error");
        slow_everywhere &= slow;
        runs.push(label);
    }
    let findings = scan.findings(&c);
    report("cli", &scan, &findings, &runs, slow_everywhere);
    assert!(findings.is_empty(), "{findings:#?}");
}

// --- URL user info (Q-dod017obs-01; errors.md "URLs in texts") ---------------------------------

/// The canary of a URL: its user info `<user>:<password>` in an otherwise fixed URL. Only the
/// user info of the base URL and of the proxy variables is secret (C001-NFR-003).
#[derive(Debug, Clone)]
struct UrlCanary {
    user: String,
    password: String,
}

impl UrlCanary {
    fn new() -> Self {
        Self {
            user: canary("url_user"),
            password: canary("url_password"),
        }
    }

    /// From the child-process variables of [`URL_CHILD`].
    fn from_env() -> Self {
        Self {
            user: std::env::var("OXIGENT_URL_CANARY_USER").unwrap(),
            password: std::env::var("OXIGENT_URL_CANARY_PASSWORD").unwrap(),
        }
    }

    fn user_info(&self) -> String {
        format!("{}:{}", self.user, self.password)
    }

    /// An invalid base URL (ERR-CFG-016): `ftp` is not an allowed scheme.
    fn invalid_base_url(&self) -> String {
        format!("ftp://{}@gateway.local/v1", self.user_info())
    }

    /// An `http` URL on loopback port `port`, where nothing listens.
    fn refused(&self, port: u16) -> String {
        format!("http://{}@127.0.0.1:{port}", self.user_info())
    }

    fn findings(&self, scan: &Scan) -> Vec<Finding> {
        let mut found = Vec::new();
        for (name, value) in [("url_user", &self.user), ("url_password", &self.password)] {
            for (label, text) in &scan.outputs {
                if let Some(part) = (0..=value.len() - 8)
                    .map(|i| &value[i..i + 8])
                    .find(|part| text.contains(part))
                {
                    found.push(Finding {
                        canary: name,
                        output: label.clone(),
                        part: part.to_owned(),
                    });
                }
            }
        }
        found
    }
}

/// A loopback port nothing listens on: bound, then released.
fn closed_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Set in the child test process of the SDK run with `ANTHROPIC_BASE_URL` in the process
/// environment; the canary comes in `OXIGENT_URL_CANARY_USER` and `OXIGENT_URL_CANARY_PASSWORD`.
const URL_CHILD: &str = "OXIGENT_URL_CANARY_CHILD";

/// Where an SDK URL run puts its URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UrlRun {
    /// ERR-CFG-016 through the base-URL option.
    InvalidOption,
    /// ERR-CFG-016 through `ANTHROPIC_BASE_URL` in the process environment (child process).
    InvalidProcessEnv,
    /// ERR-CFG-016 through `ANTHROPIC_BASE_URL` in the `env` settings key.
    InvalidSettingsEnv,
    /// ERR-API-008: a base URL whose host refuses the connection.
    RefusedBaseUrl,
    /// ERR-API-008: a proxy variable whose proxy refuses the connection.
    RefusedProxy,
}

/// The `env` settings key of a URL run: the host variables emptied, then `extra`. Names that
/// differ only in case are one variable on Windows, so an `extra` name replaces them.
fn url_env(extra: &[(&str, String)]) -> serde_json::Map<String, serde_json::Value> {
    let mut env = serde_json::Map::new();
    for var in SCRUBBED {
        if !extra.iter().any(|(k, _)| k.eq_ignore_ascii_case(var)) {
            env.insert(var.to_owned(), json!(""));
        }
    }
    for (k, v) in extra {
        env.insert((*k).to_owned(), json!(v));
    }
    env
}

/// One SDK URL run, diagnostics at `Trace`; adds its outputs to `scan`; checks that the run
/// produced its error (ERR-CFG-016 or a connection failure) before the scan.
async fn sdk_url_run(scan: &mut Scan, url: &UrlCanary, run: UrlRun, key: &str) -> String {
    let label = format!("sdk url {run:?}");
    let root = temp_dir(&format!("nfr003-url-{run:?}"));
    std::fs::create_dir_all(root.join("proj")).unwrap();
    let sink = RecordingSink::new();
    let mut extra = Vec::new();
    match run {
        UrlRun::InvalidSettingsEnv => extra.push(("ANTHROPIC_BASE_URL", url.invalid_base_url())),
        UrlRun::RefusedProxy => extra.push(("HTTPS_PROXY", url.refused(closed_port()))),
        // The child keeps the process's ANTHROPIC_BASE_URL: the settings key must not hide it.
        UrlRun::InvalidProcessEnv => {}
        UrlRun::InvalidOption | UrlRun::RefusedBaseUrl => {}
    }
    let mut env = url_env(&extra);
    if run == UrlRun::InvalidProcessEnv {
        env.remove("ANTHROPIC_BASE_URL");
    }
    let mut b = Options::builder()
        .storage_dir(root.join("store"))
        .persist_session(true)
        .cwd(root.join("proj"))
        .settings_json(json!({ "env": env }).to_string())
        .api_key(key)
        .retry_policy(
            RetryPolicy::default()
                .with_max_retries(1)
                .with_backoff(Duration::from_millis(1), Duration::from_millis(5)),
        )
        .diagnostics(sink.clone())
        .diagnostics_level(DiagnosticLevel::Trace);
    match run {
        UrlRun::InvalidOption => b = b.base_url(url.invalid_base_url()),
        UrlRun::RefusedBaseUrl => b = b.base_url(url.refused(closed_port())),
        _ => {}
    }
    scan.add(format!("{label}: {{:?}} of the builder"), format!("{b:?}"));
    let mut produced = Vec::new();
    match b.build() {
        Err(error) => {
            scan.add(format!("{label}: {{:?}} of an error"), format!("{error:?}"));
            scan.add(format!("{label}: {{}} of an error"), format!("{error}"));
            produced.push(error.code().to_owned());
        }
        Ok(options) => {
            scan.add(
                format!("{label}: {{:?}} of the options"),
                format!("{options:?}"),
            );
            let mut q = query("Go", options);
            while let Some(item) = tokio::time::timeout(WAIT, q.next())
                .await
                .expect("the run ends")
            {
                match &item {
                    Ok(message) => {
                        scan.add(
                            format!("{label}: {{:?}} of a message"),
                            format!("{message:?}"),
                        );
                        let text = serde_json::to_string(message).unwrap();
                        if let Message::Result(r) = message
                            && r.is_error
                        {
                            produced.push(text.clone());
                        }
                        scan.add(format!("{label}: JSON of a message"), text);
                    }
                    Err(error) => {
                        scan.add(format!("{label}: {{:?}} of an error"), format!("{error:?}"));
                        scan.add(format!("{label}: {{}} of an error"), format!("{error}"));
                        produced.push(error.code().to_owned());
                    }
                }
            }
        }
    }
    let records = sink.records();
    for record in &records {
        scan.add(
            format!("{label}: a diagnostic record"),
            format!("{record:?}"),
        );
    }
    scan.add_files(
        &format!("{label}: storage"),
        &root.join("store").join("projects"),
    );
    let produced = produced.join(" | ");
    match run {
        UrlRun::InvalidOption | UrlRun::InvalidProcessEnv | UrlRun::InvalidSettingsEnv => {
            assert!(produced.contains("ERR-CFG-016"), "{label}: {produced}");
        }
        UrlRun::RefusedBaseUrl | UrlRun::RefusedProxy => {
            assert!(
                produced.contains("connection failed"),
                "{label}: a connection failure (ERR-API-008): {produced}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    label
}

/// The child of the `ANTHROPIC_BASE_URL` process-environment run: runs it, scans its own
/// outputs, and passes only with 0 occurrences. Outside the child role it does nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr003_url_child_process_env() {
    if std::env::var_os(URL_CHILD).is_none() {
        return;
    }
    let url = UrlCanary::from_env();
    let mut scan = Scan::default();
    sdk_url_run(
        &mut scan,
        &url,
        UrlRun::InvalidProcessEnv,
        &canary("child_key"),
    )
    .await;
    let findings = url.findings(&scan);
    assert!(findings.is_empty(), "{findings:#?}");
    println!(
        "C001-NFR-003 url child: {} outputs scanned, 0 occurrences",
        scan.outputs.len()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr003_canary_sdk_url_runs() {
    if std::env::var_os(URL_CHILD).is_some() {
        return;
    }
    let c = Canaries::new();
    let url = UrlCanary::new();
    let mut scan = Scan::default();
    let mut runs = Vec::new();
    for run in [
        UrlRun::InvalidOption,
        UrlRun::InvalidSettingsEnv,
        UrlRun::RefusedBaseUrl,
        UrlRun::RefusedProxy,
    ] {
        runs.push(sdk_url_run(&mut scan, &url, run, &c.api_key_option).await);
    }
    // ANTHROPIC_BASE_URL in the process environment: a child test process with that variable.
    let child = tokio::task::spawn_blocking({
        let url = url.clone();
        move || {
            std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "nfr003_url_child_process_env",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env(URL_CHILD, "1")
                .env("OXIGENT_URL_CANARY_USER", &url.user)
                .env("OXIGENT_URL_CANARY_PASSWORD", &url.password)
                .env("ANTHROPIC_BASE_URL", url.invalid_base_url())
                .output()
                .unwrap()
        }
    })
    .await
    .unwrap();
    let stdout = String::from_utf8_lossy(&child.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&child.stderr).into_owned();
    assert!(
        child.status.success() && stdout.contains("1 passed"),
        "the process-environment child run failed:\n{stdout}\n{stderr}"
    );
    scan.add("sdk url InvalidProcessEnv: child standard output", stdout);
    scan.add("sdk url InvalidProcessEnv: child standard error", stderr);
    runs.push("sdk url InvalidProcessEnv (child process)".to_owned());
    let mut findings = url.findings(&scan);
    findings.extend(scan.findings(&c));
    report("sdk-url", &scan, &findings, &runs, false);
    assert!(findings.is_empty(), "{findings:#?}");
}

/// Where a CLI URL run puts its URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliUrlRun {
    /// ERR-CFG-016 through `ANTHROPIC_BASE_URL` in the process environment.
    InvalidProcessEnv,
    /// ERR-CFG-016 through `ANTHROPIC_BASE_URL` in the `env` settings key.
    InvalidSettingsEnv,
    /// ERR-API-008: a base URL whose host refuses the connection.
    RefusedBaseUrl,
    /// ERR-API-008: a proxy variable whose proxy refuses the connection.
    RefusedProxy,
}

/// One CLI URL run in the `text` format; adds its outputs to `scan`; checks its error first.
async fn cli_url_run(scan: &mut Scan, url: &UrlCanary, run: CliUrlRun, key: &str) -> String {
    let label = format!("cli url {run:?}");
    let url = url.clone();
    let key = key.to_owned();
    let out: CliOutput = tokio::task::spawn_blocking(move || {
        let mut env = serde_json::Map::new();
        if run == CliUrlRun::InvalidSettingsEnv {
            env.insert("ANTHROPIC_BASE_URL".into(), json!(url.invalid_base_url()));
        }
        let mut cli = CliRun::new(oxigent_binary())
            .args(["Go", "--output-format", "text"])
            .env("ANTHROPIC_API_KEY", &key)
            .env_remove("ANTHROPIC_AUTH_TOKEN");
        let settings = cli.home().join(".oxigent").join("settings.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(&settings, json!({ "env": env }).to_string()).unwrap();
        cli = match run {
            CliUrlRun::InvalidProcessEnv => cli.env("ANTHROPIC_BASE_URL", url.invalid_base_url()),
            CliUrlRun::InvalidSettingsEnv => cli.env_remove("ANTHROPIC_BASE_URL"),
            CliUrlRun::RefusedBaseUrl => cli.env("ANTHROPIC_BASE_URL", url.refused(closed_port())),
            CliUrlRun::RefusedProxy => cli
                .env_remove("ANTHROPIC_BASE_URL")
                .env("HTTPS_PROXY", url.refused(closed_port())),
        };
        // The CLI keeps the default retry policy (10 retries, backoff 1 s doubling to 32 s, about
        // 190 s in all), so a refused connection ends only after the retries.
        let wait = match run {
            CliUrlRun::RefusedBaseUrl | CliUrlRun::RefusedProxy => REFUSED_WAIT,
            _ => WAIT,
        };
        cli.run(wait).unwrap()
    })
    .await
    .unwrap();
    assert_ne!(out.exit.code, Some(0), "{label}: {out:?}");
    let shown = format!("{}\n{}", out.stdout, out.stderr);
    match run {
        CliUrlRun::InvalidProcessEnv | CliUrlRun::InvalidSettingsEnv => assert!(
            shown.contains("is not an absolute http or https URL"),
            "{label}: ERR-CFG-016: {shown}"
        ),
        CliUrlRun::RefusedBaseUrl | CliUrlRun::RefusedProxy => assert!(
            shown.contains("connection failed"),
            "{label}: a connection failure (ERR-API-008): {shown}"
        ),
    }
    scan.add(format!("{label}: standard output"), out.stdout.clone());
    scan.add(format!("{label}: standard error"), out.stderr.clone());
    scan.add_files(
        &format!("{label}: storage"),
        &out.home().join(".oxigent").join("projects"),
    );
    label
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr003_canary_cli_url_runs() {
    let c = Canaries::new();
    let url = UrlCanary::new();
    let mut scan = Scan::default();
    let mut runs = Vec::new();
    for run in [
        CliUrlRun::InvalidProcessEnv,
        CliUrlRun::InvalidSettingsEnv,
        CliUrlRun::RefusedBaseUrl,
        CliUrlRun::RefusedProxy,
    ] {
        runs.push(cli_url_run(&mut scan, &url, run, &c.api_key_env).await);
    }
    let mut findings = url.findings(&scan);
    findings.extend(scan.findings(&c));
    report("cli-url", &scan, &findings, &runs, false);
    assert!(findings.is_empty(), "{findings:#?}");
}

/// The canaries are what the scanner looks for: a planted canary is found.
#[test]
fn nfr003_the_scanner_finds_a_planted_canary() {
    let c = Canaries::new();
    let mut scan = Scan::default();
    scan.add("clean", "nothing secret here");
    scan.add("planted", format!("prefix {} suffix", &c.env_option[5..13]));
    let findings = scan.findings(&c);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].canary, "env_option");
    assert_eq!(findings[0].output, "planted");
}
