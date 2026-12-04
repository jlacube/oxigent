//! C001-TC-052 (C001-T-052): start-up files, the first start directory, the directory report
//! file and the carry-over of the working directory (C001-IF-012 §9). The calls run through the
//! dispatcher with the permission engine in bypassPermissions mode, so only the tool's own
//! directory rules decide; the engine gives the working directories (an added directory for
//! C001-TS-0518). Commands run with HOME on an empty directory unless a scenario gives one.
//!
//! On Windows the scenarios' `pwd` is read with `pwd -W` (the Windows form with `/` separators),
//! since Git Bash's `pwd` prints mount forms (`/tmp/...`) for directories under %TEMP%. The
//! missing-working-directory row of C001-TS-0561 runs in C001-T-122.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::case_rule::case_rule_at;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::process::shell::{HostEnv, SessionShell};
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall};
use oxigent_core::tools::schema::compile;
use oxigent_protocol::{
    PermissionMode, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use oxigent_tools::bash::{BashTool, input_schema};
use serde_json::json;
use tokio_util::sync::CancellationToken;

const RESET: &str = "Shell cwd was reset to ";

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-state-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    plain(&std::fs::canonicalize(dir).unwrap())
}

/// A path without the `\\?\` prefix of canonical Windows paths.
fn plain(path: &Path) -> PathBuf {
    let text = path.display().to_string();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

/// The host environment with HOME (and USERPROFILE) on `home`.
fn env_with_home(home: &Path) -> Vec<(OsString, OsString)> {
    let mut env: Vec<_> = std::env::vars_os()
        .filter(|(k, _)| {
            let k = k.to_string_lossy();
            !k.eq_ignore_ascii_case("HOME") && !k.eq_ignore_ascii_case("USERPROFILE")
        })
        .collect();
    env.push(("HOME".into(), home.as_os_str().to_owned()));
    env.push(("USERPROFILE".into(), home.as_os_str().to_owned()));
    env
}

struct Session {
    dispatcher: Dispatcher,
}

#[derive(Default)]
struct Setup {
    extra_dirs: Vec<PathBuf>,
    env: Option<Vec<(OsString, OsString)>>,
    shell: Option<HostEnv>,
    git_bash: Option<PathBuf>,
}

impl Session {
    fn new(w: &Path) -> Self {
        Self::with(w, Setup::default())
    }

    fn with(w: &Path, setup: Setup) -> Self {
        let mut dirs = WorkingDirs::new(DirForms::of(w, w));
        for d in &setup.extra_dirs {
            dirs.add(Layer::Options, DirForms::of(d, w), case_rule_at(d));
        }
        let engine = PermissionEngine::new(EngineConfig {
            rules: RuleSet::new(),
            dirs,
            blocks: OutsideBlocks::default(),
            mode: Arc::new(ModeState::new(PermissionMode::BypassPermissions, true)),
            cwd: w.to_path_buf(),
            home: None,
            shell_home: None,
            callback: None,
            diagnostics: Diagnostics::disabled(),
        });
        let shell = Arc::new(SessionShell::new(
            setup.git_bash,
            setup.shell.unwrap_or_else(HostEnv::from_process),
        ));
        let inside = engine.clone();
        let tool = BashTool::new(shell)
            .with_env(setup.env.unwrap_or_else(|| env_with_home(&temp("home"))))
            .with_working_dirs(Arc::new(move |d: &Path| inside.inside_working_dirs(d)));
        let dispatcher = Dispatcher::new(
            vec![DispatchTool {
                handler: Arc::new(tool),
                schema: Arc::new(compile(&input_schema()).unwrap()),
            }],
            Arc::new(engine),
            SessionId::new_random(),
            w.to_path_buf(),
        );
        Self { dispatcher }
    }

    async fn call_with(
        &self,
        command: &str,
        timeout: Option<u64>,
        cancel: &CancellationToken,
    ) -> ToolResultBlock {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = format!(
            "toolu_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let mut input = json!({"command": command});
        if let Some(t) = timeout {
            input["timeout"] = json!(t);
        }
        self.dispatcher
            .dispatch(
                vec![ToolCall {
                    id,
                    name: "Bash".into(),
                    input,
                }],
                cancel,
            )
            .await
            .results
            .remove(0)
    }

    async fn call(&self, command: &str) -> ToolResultBlock {
        self.call_with(command, None, &CancellationToken::new())
            .await
    }

    /// The directory `pwd` reports, as a path of this platform.
    async fn pwd(&self) -> PathBuf {
        let out = text(&self.call(PWD).await);
        to_path(out.lines().next().unwrap_or_default())
    }
}

const PWD: &str = if cfg!(windows) { "pwd -W" } else { "pwd" };

fn to_path(line: &str) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(line.trim().replace('/', "\\"))
    } else {
        PathBuf::from(line.trim())
    }
}

fn text(block: &ToolResultBlock) -> String {
    block
        .content
        .iter()
        .map(|c| match c {
            ToolResultContent::Text { text } => text.clone(),
            other => panic!("text only: {other:?}"),
        })
        .collect()
}

/// Two paths name the same directory (Windows: without regard to case).
fn same(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| {
        let t = plain(p).display().to_string();
        let t = t.trim_end_matches(['\\', '/']).to_owned();
        if cfg!(windows) { t.to_lowercase() } else { t }
    };
    norm(a) == norm(b)
}

fn assert_dir(seen: &Path, expected: &Path, what: &str) {
    assert!(
        same(seen, expected),
        "{what}: {} != {}",
        seen.display(),
        expected.display()
    );
}

fn notice_of(block: &ToolResultBlock, w: &Path) -> bool {
    let t = text(block);
    match t.rfind(RESET) {
        Some(i) => {
            assert_dir(Path::new(t[i + RESET.len()..].trim_end()), w, "notice");
            assert!(
                t.trim_end().ends_with(t[i..].trim_end()),
                "the notice ends the result"
            );
            true
        }
        None => false,
    }
}

fn project(name: &str) -> PathBuf {
    let w = temp(name);
    for d in ["sub", "other", "a", "b"] {
        std::fs::create_dir_all(w.join(d)).unwrap();
    }
    std::fs::write(w.join("file.txt"), "x").unwrap();
    w
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_definitions_from_bashrc_ts_0514() {
    let w = project("ts0514");
    let home = temp("h0514");
    std::fs::write(
        home.join(".bashrc"),
        "alias hi='echo hi-from-alias'\ngreet() { echo hello-$1; }\nshopt -s extglob\n",
    )
    .unwrap();
    let shell = if cfg!(windows) {
        None
    } else {
        Some(HostEnv {
            shell: Some("/bin/bash".into()),
            path: std::env::var_os("PATH"),
            ..HostEnv::default()
        })
    };
    let s = Session::with(
        &w,
        Setup {
            env: Some(env_with_home(&home)),
            shell,
            ..Setup::default()
        },
    );
    for (command, output) in [
        ("hi", "hi-from-alias"),
        ("greet bob", "hello-bob"),
        ("shopt -q extglob && echo on", "on"),
    ] {
        assert_eq!(text(&s.call(command).await).trim_end(), output, "{command}");
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn bash_state_definitions_from_zshrc_ts_0515() {
    if !Path::new("/bin/zsh").exists() {
        eprintln!("zsh is not installed on this runner; skipped");
        return;
    }
    let w = project("ts0515");
    let home = temp("h0515");
    std::fs::write(
        home.join(".zshrc"),
        "alias hi='echo hi-from-alias'\ngreet() { echo hello-$1; }\nsetopt extendedglob\n",
    )
    .unwrap();
    let shell = Some(HostEnv {
        shell: Some("/bin/zsh".into()),
        path: std::env::var_os("PATH"),
        ..HostEnv::default()
    });
    let s = Session::with(
        &w,
        Setup {
            env: Some(env_with_home(&home)),
            shell,
            ..Setup::default()
        },
    );
    for (command, output) in [
        ("hi", "hi-from-alias"),
        ("greet bob", "hello-bob"),
        ("[[ -o extendedglob ]] && echo on", "on"),
    ] {
        assert_eq!(text(&s.call(command).await).trim_end(), output, "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_first_command_starts_in_w_ts_0516() {
    let w = project("ts0516");
    assert_ne!(plain(&std::env::current_dir().unwrap()), w);
    assert_dir(&Session::new(&w).pwd().await, &w, "first pwd");
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_carry_a_cd_over_ts_0517_ts_0524() {
    let w = project("ts0517");
    let s = Session::new(&w);
    let first = s.call("cd sub").await;
    assert!(!notice_of(&first, &w), "C001-TS-0524: no notice");
    assert_dir(&s.pwd().await, &w.join("sub"), "C001-TS-0517");
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_carry_a_cd_into_an_added_directory_over_ts_0518() {
    let w = project("ts0518");
    let a = temp("ts0518-added");
    let s = Session::with(
        &w,
        Setup {
            extra_dirs: vec![a.clone()],
            ..Setup::default()
        },
    );
    let to_a = format!("cd '{}'", a.display());
    s.call(&to_a).await;
    assert_dir(&s.pwd().await, &a, "C001-TS-0518");
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_failed_or_ending_commands_keep_the_directory_ts_0519() {
    let w = project("ts0519");
    for (setup, command, start) in [
        (None, "cd sub && exit 4", w.clone()),
        (Some("cd sub"), "cd ../other && false", w.join("sub")),
        (None, "cd sub && exit 0", w.clone()),
    ] {
        let s = Session::new(&w);
        if let Some(setup) = setup {
            s.call(setup).await;
        }
        let previous = s.call(command).await;
        assert!(!text(&previous).contains(RESET), "{command}");
        assert_dir(&s.pwd().await, &start, command);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_leave_the_workspace_ts_0521_ts_0523() {
    let w = project("ts0521");
    for command in ["cd /", "cd ..", "cd / && false"] {
        let s = Session::new(&w);
        let previous = s.call(command).await;
        assert_dir(&s.pwd().await, &w, command);
        if command == "cd .." {
            assert!(
                notice_of(&previous, &w),
                "C001-TS-0523: the notice ends the result"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_a_sibling_with_a_common_prefix_is_outside_ts_0522() {
    let t = temp("ts0522");
    let w = t.join("proj");
    std::fs::create_dir_all(&w).unwrap();
    std::fs::create_dir_all(t.join("proj-evil")).unwrap();
    let s = Session::new(&w);
    s.call("cd ../proj-evil").await;
    assert_dir(&s.pwd().await, &w, "C001-TS-0522");
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread")]
async fn gitbash_bash_state_both_path_forms_ts_0547() {
    let w = project("ts0547");
    let text_w = w.display().to_string();
    let drive = text_w[..1].to_lowercase();
    let msys = |p: &Path| {
        format!(
            "/{drive}{}",
            p.display().to_string()[2..].replace('\\', "/")
        )
    };
    let parent = w.parent().unwrap().to_path_buf();
    for (command, next, notice) in [
        (format!("cd {}", msys(&w.join("sub"))), w.join("sub"), false),
        (
            format!("cd '{}'", w.join("sub").display()),
            w.join("sub"),
            false,
        ),
        (format!("cd {}", msys(&parent)), w.clone(), true),
    ] {
        let s = Session::new(&w);
        let first = s.call(&command).await;
        assert_eq!(notice_of(&first, &w), notice, "{command}: {}", text(&first));
        assert_dir(&s.pwd().await, &next, &command);
    }
}

fn symlink_dir(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(target, link).is_ok()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_a_working_directory_through_a_link_ts_0548() {
    let t = temp("ts0548");
    let p = t.join("physical");
    std::fs::create_dir_all(p.join("sub")).unwrap();
    let l = t.join("link");
    if !symlink_dir(&p, &l) {
        eprintln!("symbolic links are not available here; skipped");
        return;
    }
    let s = Session::new(&l);
    let previous = s.call("cd sub").await;
    assert!(!text(&previous).contains(RESET), "{}", text(&previous));
    let pwd_p = if cfg!(windows) { "pwd -W" } else { "pwd -P" };
    let out = text(&s.call(pwd_p).await);
    assert_dir(
        &to_path(out.lines().next().unwrap()),
        &p.join("sub"),
        "C001-TS-0548",
    );
}

#[cfg(any(windows, target_os = "macos"))]
#[tokio::test(flavor = "multi_thread")]
async fn bash_state_a_letter_case_variant_is_inside_ts_0549() {
    let w = project("ts0549");
    let s = Session::new(&w);
    let previous = s.call("cd SUB").await;
    assert!(!text(&previous).contains(RESET), "{}", text(&previous));
    let pwd_p = if cfg!(windows) { "pwd -W" } else { "pwd -P" };
    let out = text(&s.call(pwd_p).await);
    assert_dir(
        &to_path(out.lines().next().unwrap()),
        &w.join("sub"),
        "C001-TS-0549",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_a_link_pointing_outside_leads_outside_ts_0550() {
    let w = project("ts0550");
    let outside = temp("ts0550-outside");
    if !symlink_dir(&outside, &w.join("escape")) {
        eprintln!("symbolic links are not available here; skipped");
        return;
    }
    let s = Session::new(&w);
    let previous = s.call("cd escape").await;
    assert!(notice_of(&previous, &w), "{}", text(&previous));
    assert_dir(&s.pwd().await, &w, "C001-TS-0550");
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_commands_that_leave_no_report_ts_0557() {
    let w = project("ts0557");
    for command in [
        "cd sub && exit 0",
        "cd sub && exit 3",
        "cd sub && exec true",
        r#"cd sub && rm -f "$OXIGENT_CWD_FILE" && kill -KILL $$"#,
        "cd sub && unset OXIGENT_CWD_FILE",
        r#"cd sub && OXIGENT_CWD_FILE="$PWD/decoy""#,
    ] {
        let s = Session::new(&w);
        let previous = s.call(command).await;
        let t = text(&previous);
        assert!(!t.contains(RESET), "{command}: {t}");
        // The unset row: standard error holds no epilogue line (spec CR-36 reading).
        assert!(!t.contains("[stderr]"), "{command}: {t}");
        assert_dir(&s.pwd().await, &w, command);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_a_stopped_command_keeps_the_start_directory_ts_0558() {
    let w = project("ts0558");
    // The timeout.
    let s = Session::new(&w);
    let stopped = s
        .call_with("cd sub && sleep 60", Some(2000), &CancellationToken::new())
        .await;
    assert_eq!(stopped.error_kind, Some(ToolErrorKind::Timeout));
    assert!(!text(&stopped).contains(RESET));
    assert_dir(&s.pwd().await, &w, "timeout");
    // The interrupt.
    let s = Session::new(&w);
    let cancel = CancellationToken::new();
    let trigger = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        trigger.cancel();
    });
    let stopped = s
        .call_with("cd sub && sleep 60", Some(120_000), &cancel)
        .await;
    assert!(stopped.is_error);
    assert!(!text(&stopped).contains(RESET));
    assert_dir(&s.pwd().await, &w, "interrupt");
}

/// The command that writes `printf` arguments into the report file, then ends the shell.
fn write_report(printf: &str) -> String {
    format!(r#"printf {printf} > "$OXIGENT_CWD_FILE"; exit 0"#)
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_bad_reports_reset_with_the_notice_ts_0559() {
    let w = project("ts0559");
    let abs = |p: &Path| p.display().to_string().replace('\\', "/");
    let mut rows = vec![
        write_report("'sub'"),
        write_report(&format!("'%s' '{}'", abs(&w.join("gone")))),
        write_report(&format!("'%s' '{}'", abs(&w.join("file.txt")))),
        write_report(&format!(r"'%s\n\n' '{}'", abs(&w.join("sub")))),
        r#"printf '/%s' "$(head -c 131072 /dev/zero | tr '\0' a)" > "$OXIGENT_CWD_FILE"; exit 0"#
            .to_owned(),
    ];
    if cfg!(windows) {
        rows.push(write_report(r"'/c/\377'"));
    }
    for command in rows {
        let s = Session::new(&w);
        s.call("cd sub").await;
        let previous = s.call(&command).await;
        assert!(notice_of(&previous, &w), "{command}: {}", text(&previous));
        assert_dir(&s.pwd().await, &w, &command);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_reports_the_command_writes_itself_ts_0560() {
    let w = project("ts0560");
    let here = if cfg!(windows) { "$(pwd -W)" } else { "$PWD" };
    // W/sub followed by one line feed: carried over.
    let s = Session::new(&w);
    let previous = s
        .call(&format!(
            r#"printf '%s/sub\n' "{here}" > "$OXIGENT_CWD_FILE"; exit 0"#
        ))
        .await;
    assert!(!text(&previous).contains(RESET), "{}", text(&previous));
    assert_dir(&s.pwd().await, &w.join("sub"), "W/sub");
    // The root directory: outside, reset with the notice.
    let s = Session::new(&w);
    let previous = s.call(&write_report("'/'")).await;
    assert!(notice_of(&previous, &w), "{}", text(&previous));
    assert_dir(&s.pwd().await, &w, "root");
}

fn report_files_named_in(output: &str) -> Option<PathBuf> {
    let first = output.lines().next()?.trim();
    first.contains("oxigent-cwd-").then(|| to_path(first))
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_no_report_file_remains_ts_0561() {
    let w = project("ts0561");
    for (command, timeout, cancel_after) in [
        (r#"echo "$OXIGENT_CWD_FILE"; cd sub"#, 120_000, None),
        (r#"echo "$OXIGENT_CWD_FILE"; false"#, 120_000, None),
        (r#"echo "$OXIGENT_CWD_FILE"; exit 0"#, 120_000, None),
        (r#"echo "$OXIGENT_CWD_FILE"; sleep 60"#, 2000, None),
        (r#"echo "$OXIGENT_CWD_FILE"; sleep 60"#, 120_000, Some(1500)),
    ] {
        let s = Session::new(&w);
        let cancel = CancellationToken::new();
        if let Some(ms) = cancel_after {
            let trigger = cancel.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(ms)).await;
                trigger.cancel();
            });
        }
        let block = s.call_with(command, Some(timeout), &cancel).await;
        let t = text(&block);
        if let Some(file) = report_files_named_in(&t) {
            assert!(!file.exists(), "{command}: {} remains", file.display());
        } else {
            // Stopped calls report no output; their file is checked by the runner's clean-up of
            // every outcome (the stop rows print before the stop).
            assert!(block.is_error, "{command}: {t}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_a_failed_start_leaves_no_report_file_ts_0561() {
    let w = project("ts0561b");
    let fake = temp("ts0561-bin");
    let before: Vec<_> = report_files();
    let s = if cfg!(windows) {
        let exe = fake.join("bash.exe");
        std::fs::write(&exe, "not a Windows executable").unwrap();
        Session::with(
            &w,
            Setup {
                git_bash: Some(exe),
                ..Setup::default()
            },
        )
    } else {
        let bash = fake.join("bash");
        std::fs::write(&bash, "not executable").unwrap();
        // Mode 0644: the locator rejects it, so the run never starts; the file rule holds.
        Session::with(
            &w,
            Setup {
                shell: Some(HostEnv {
                    shell: Some(bash.into_os_string()),
                    path: Some(fake.clone().into_os_string()),
                    ..HostEnv::default()
                }),
                ..Setup::default()
            },
        )
    };
    let block = s.call("true").await;
    assert!(block.is_error, "{}", text(&block));
    // Other tests of this binary create report files at the same time and remove them when
    // their calls end; a file this call left would stay. Every file that appeared must go.
    let appeared: Vec<_> = report_files()
        .into_iter()
        .filter(|f| !before.contains(f))
        .collect();
    let deadline = Instant::now() + Duration::from_secs(30);
    while appeared.iter().any(|f| f.exists()) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let left: Vec<_> = appeared.iter().filter(|f| f.exists()).collect();
    assert!(left.is_empty(), "report files left: {left:?}");
}

fn report_files() -> Vec<PathBuf> {
    std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("oxigent-cwd-"))
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_env_inputs_cannot_redirect_the_report_ts_0562() {
    let w = project("ts0562");
    let t = temp("ts0562-t");
    let decoy = t.join("decoy");
    let other = w.join("other");
    std::fs::write(&decoy, other.display().to_string()).unwrap();
    let home = temp("ts0562-home");
    let with_decoy = {
        let mut env = env_with_home(&home);
        env.push(("OXIGENT_CWD_FILE".into(), decoy.clone().into_os_string()));
        env
    };
    let without = env_with_home(&home)
        .into_iter()
        .filter(|(k, _)| k != "OXIGENT_CWD_FILE")
        .collect::<Vec<_>>();
    // An empty base environment with no entry: the command gets the report variable only.
    for env in [with_decoy, without, Vec::new()] {
        let s = Session::with(
            &w,
            Setup {
                env: Some(env),
                ..Setup::default()
            },
        );
        let first = text(&s.call(r#"echo "$OXIGENT_CWD_FILE"; cd sub"#).await);
        let named = first.lines().next().unwrap().trim().to_owned();
        assert!(!same(&to_path(&named), &decoy), "{named}");
        assert!(
            Path::new(&named)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("oxigent-cwd-"),
            "{named}"
        );
        assert_dir(&s.pwd().await, &w.join("sub"), "second call");
        assert_eq!(
            std::fs::read_to_string(&decoy).unwrap(),
            other.display().to_string()
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_two_sessions_at_the_same_time_ts_0563() {
    for (second, next2, notice2) in [
        ("cd b && sleep 2", "b", false),
        ("cd / && sleep 2", "", true),
    ] {
        let (w1, w2) = (project("ts0563-1"), project("ts0563-2"));
        let (s1, s2) = (Session::new(&w1), Session::new(&w2));
        let start = Instant::now();
        let (r1, r2) = tokio::join!(s1.call("cd a && sleep 2"), s2.call(second));
        assert!(
            start.elapsed() < Duration::from_millis(3900),
            "the runs overlapped"
        );
        assert!(!text(&r1).contains(RESET));
        assert_eq!(notice_of(&r2, &w2), notice2, "{second}");
        assert_dir(&s1.pwd().await, &w1.join("a"), "S1");
        let expected = if next2.is_empty() {
            w2.clone()
        } else {
            w2.join(next2)
        };
        assert_dir(&s2.pwd().await, &expected, second);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_state_a_report_path_holding_no_regular_file_ts_0565() {
    let w = project("ts0565");
    let mut rows = vec![r#"rm -f "$OXIGENT_CWD_FILE" && mkdir "$OXIGENT_CWD_FILE" && exit 0"#];
    if cfg!(unix) {
        rows.extend([
            r#"printf '%s' "$PWD" > ../target.txt && rm -f "$OXIGENT_CWD_FILE" && ln -s "$PWD/../target.txt" "$OXIGENT_CWD_FILE" && exit 0"#,
            r#": > ../empty.txt && rm -f "$OXIGENT_CWD_FILE" && ln -s "$PWD/../empty.txt" "$OXIGENT_CWD_FILE" && exit 0"#,
            r#"rm -f "$OXIGENT_CWD_FILE" && ln -s "$PWD/../nothing-here" "$OXIGENT_CWD_FILE" && exit 0"#,
            r#"rm -f "$OXIGENT_CWD_FILE" && mkfifo "$OXIGENT_CWD_FILE" && exit 0"#,
        ]);
    }
    for command in rows {
        let s = Session::new(&w);
        s.call("cd sub").await;
        let start = Instant::now();
        let first = s
            .call_with(command, Some(10_000), &CancellationToken::new())
            .await;
        assert!(start.elapsed() < Duration::from_secs(10), "{command}");
        assert_ne!(first.error_kind, Some(ToolErrorKind::Timeout), "{command}");
        assert!(notice_of(&first, &w), "{command}: {}", text(&first));
        assert_dir(&s.pwd().await, &w, command);
    }
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread")]
async fn gitbash_bash_state_a_working_directory_under_temp_ts_0569() {
    let w = project("ts0569");
    let plain_pwd = text(&Session::new(&w).call("pwd").await);
    if !plain_pwd.starts_with("/tmp/") {
        // The scenario's precondition: this Git Bash does not mount %TEMP% as /tmp. The rows
        // still hold: the mount-form report is a bad report whatever the mount table says.
        eprintln!("notice: Git Bash shows W as {plain_pwd}, not under /tmp");
    }
    for (command, next, notice) in [
        ("cd sub".to_owned(), w.join("sub"), false),
        ("pwd".to_owned(), w.clone(), false),
        (
            r#"printf '/tmp/%s/sub' "${PWD##*/}" > "$OXIGENT_CWD_FILE"; exit 0"#.to_owned(),
            w.clone(),
            true,
        ),
    ] {
        let s = Session::new(&w);
        let first = s.call(&command).await;
        assert_eq!(notice_of(&first, &w), notice, "{command}: {}", text(&first));
        assert_dir(&s.pwd().await, &next, &command);
    }
}
