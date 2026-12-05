//! C001-TC-113 (C001-T-134): Bash words checked as the file the shell opens, through the Git Bash
//! mount table and the shell's own `HOME` (C001-IF-011 §8 "Git Bash paths without a drive", "`~`
//! in Bash words"; defects D-021, D-022; C001-REQ-0773, C001-REQ-0774).
//!
//! Every file this binary creates under the temporary directory carries the prefix `<U>`
//! (`oxi-`, the check or scenario, the process ID), so its tests can run at the same time.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

#[cfg(windows)]
mod windows {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use oxigent_core::process::shell::{HostEnv, locate};

    /// The fixed script of the session query (C001-IF-011 §8 "Git Bash paths without a drive"
    /// item 3): shell builtins only; the `HOME` record, then `/proc/mounts`.
    const QUERY: &str = r#"if [ "${HOME+set}" = set ]; then printf 'H%s\0' "$HOME"; else printf 'U\0'; fi; while IFS= read -r l || [ -n "$l" ]; do printf '%s\n' "$l"; done < /proc/mounts"#;

    fn git_bash() -> PathBuf {
        locate(None, &HostEnv::from_process())
            .expect("Git Bash")
            .path
    }

    /// `<U>`: unique to the check and the process.
    fn unique(check: &str) -> String {
        format!("oxi-{check}-{}", std::process::id())
    }

    /// The session query as item 3 starts it, with `env` changes applied to this process's
    /// environment: its standard output.
    fn query(env: &[(&str, Option<&Path>)]) -> Vec<u8> {
        let mut command = Command::new(git_bash());
        command
            .args(["--noprofile", "--norc", "-c", QUERY])
            .env_remove("BASH_ENV")
            .env_remove("ENV")
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .stdout(Stdio::piped());
        for (name, value) in env {
            match value {
                Some(v) => command.env(name, v),
                None => command.env_remove(name),
            };
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "the query exits 0: {output:?}");
        output.stdout
    }

    fn visible(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).replace('\0', "<NUL>")
    }

    /// Check (f) of C001-TC-113 (critic CR-36): the output format of item 3.
    #[test]
    fn gitbash_session_query_format() {
        let u = unique("f");
        let root = std::env::temp_dir();
        let home = root.join(format!("{u} h"));
        let tmp = root.join(format!("{u} t"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&tmp).unwrap();
        let out = query(&[
            ("HOME", Some(&home)),
            ("TMP", Some(&tmp)),
            ("TEMP", Some(&tmp)),
        ]);
        println!("session query output: {}", visible(&out));
        // The HOME record: `H`, the value read whole up to the first NUL.
        assert_eq!(out.first(), Some(&b'H'), "an H record first");
        let nul = out.iter().position(|b| *b == 0).expect("a NUL byte");
        let value = String::from_utf8_lossy(&out[1..nul]).into_owned();
        assert!(
            value.ends_with(&format!("{u} h")),
            "HOME read whole: {value:?}"
        );
        // The mount table after it: the last five fields (mount point, type, options, two
        // numbers) and an entry for `/`.
        let table = String::from_utf8_lossy(&out[nul + 1..]).into_owned();
        let mut root_entry = false;
        let mut differences = Vec::new();
        for line in table.lines() {
            let fields: Vec<&str> = line.rsplitn(6, ' ').collect();
            assert_eq!(fields.len(), 6, "at least six fields: {line:?}");
            assert!(fields[0].parse::<u32>().is_ok() && fields[1].parse::<u32>().is_ok());
            root_entry |= fields[4] == "/";
            if fields[5].contains(' ') {
                differences.push(format!("unescaped space in the Windows path: {line}"));
            }
            if fields[4] == "/tmp" && !line.contains(&format!("{u}\\040t")) {
                differences.push(format!("/tmp does not follow TMP/TEMP: {line}"));
            }
        }
        assert!(root_entry, "an entry for /: {table}");
        // Differences from item 3 are defect D-038 (raised by C001-T-134 step 1c); they are
        // printed for the task report until its answer decides the format.
        for difference in &differences {
            println!("D-038: {difference}");
        }
        // With HOME removed: a `U` record, or the `H` record Git for Windows sets.
        let out = query(&[("HOME", None)]);
        match out.first() {
            Some(b'U') => println!("HOME removed: U record"),
            Some(b'H') => println!(
                "HOME removed: H record set by Git for Windows: {}",
                visible(&out[..out.iter().position(|b| *b == 0).unwrap_or(out.len())])
            ),
            other => panic!("HOME removed: record kind {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&home);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Check (g) of C001-TC-113 (critic CR-36): whether Git Bash opens `/cygdrive/<letter>/…`
    /// as `<LETTER>:\…`, and whether the mount table lists `/cygdrive`. The outcome is recorded in
    /// the task report.
    #[test]
    fn gitbash_cygdrive_drive_form() {
        let u = unique("g");
        let file = std::env::temp_dir().join(format!("{u}-cyg.txt"));
        std::fs::write(&file, format!("cyg-{u}")).unwrap();
        let text = file.to_string_lossy().replace('\\', "/");
        let (letter, rest) = text.split_once(':').unwrap();
        let cygdrive = format!("/cygdrive/{}{rest}", letter.to_ascii_lowercase());
        let output = Command::new(git_bash())
            .args(["--noprofile", "--norc", "-c", &format!("cat '{cygdrive}'")])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&output.stdout).contains(&format!("cyg-{u}"));
        let table = query(&[]);
        let listed = String::from_utf8_lossy(&table).contains(" /cygdrive ");
        println!(
            "cygdrive: {cygdrive} opened as the drive file: {printed}; /cygdrive listed: {listed}"
        );
        let _ = std::fs::remove_file(&file);
    }
}

/// The facade rows of C001-AC-0773.1 (`~` in Bash words; defect D-022): a scripted model asks
/// for each call through `query()`, against the mock Messages API server, with the session's real
/// Bash tool. `/srv/h`, `/home/u` and the like stand for directories under the temporary root,
/// outside W; the runtime's home directory is the host's.
#[allow(dead_code)] // each platform's blocks use a part
mod tilde {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use oxigent::{
        BoxFuture, HandlerError, OptionsBuilder, PermissionDecision, PermissionHandler,
        PermissionRequest, PermissionUpdateKind,
    };
    use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
    use serde_json::{Value, json};

    use crate::support::{SCRUBBED, against, run, temp_dir, text_response, tool_call};

    /// `builder` with programmatic settings holding `permissions` (ask rules among them), the
    /// host's credential, base-URL and proxy variables still emptied as [`against`] does.
    pub fn with_permissions(builder: OptionsBuilder, permissions: &Value) -> OptionsBuilder {
        let env: serde_json::Map<String, Value> = SCRUBBED
            .iter()
            .map(|k| ((*k).to_owned(), json!("")))
            .collect();
        builder.settings_json(json!({"env": env, "permissions": permissions}).to_string())
    }

    /// The recording permission callback: with `accept_first`, it answers the first call with
    /// allow and its suggestions; every other call is denied.
    #[derive(Clone, Default)]
    pub struct Callback {
        accept_first: bool,
        calls: Arc<Mutex<Vec<PermissionRequest>>>,
    }

    impl Callback {
        /// The callback of C001-TS-07541: allow with the suggestions first, then deny.
        pub fn accepting() -> Self {
            Self {
                accept_first: true,
                ..Self::default()
            }
        }
    }

    impl PermissionHandler for Callback {
        fn decide(
            &self,
            request: PermissionRequest,
        ) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>> {
            let mut calls = self.calls.lock().unwrap();
            let decision = if self.accept_first && calls.is_empty() {
                PermissionDecision::allow_with_updates(request.suggestions.clone())
            } else {
                PermissionDecision::Deny {
                    message: "denied by the test".to_owned(),
                    interrupt: false,
                }
            };
            calls.push(request);
            Box::pin(async move { Ok(decision) })
        }
    }

    /// The expected outcome of a row.
    #[derive(Debug, Clone, Copy)]
    pub enum Outcome {
        /// A rule denies it; the callback is not asked.
        Denied,
        /// The callback is asked.
        Asked,
        /// The callback is asked with an empty suggestion list.
        AskedNoSuggestion,
        /// It runs without the callback.
        Silent,
    }
    pub use Outcome::{Asked, AskedNoSuggestion, Denied, Silent};

    /// What a run observed: the callback's requests and the tool result of each call.
    pub struct Ran {
        pub calls: Vec<PermissionRequest>,
        pub results: Vec<Value>,
    }

    /// W: a fresh primary working directory holding `a.txt`.
    pub fn workdir(name: &str) -> PathBuf {
        let w = temp_dir(name);
        std::fs::write(w.join("a.txt"), "a\n").unwrap();
        w
    }

    /// A directory under the temporary root, outside W, standing for `/srv/h` or `/home/u`.
    pub fn outside(name: &str) -> String {
        temp_dir(name).to_string_lossy().into_owned()
    }

    fn tool_result(requests: &[RecordedRequest], tool_use_id: &str) -> Value {
        requests
            .iter()
            .rev()
            .find_map(|r| {
                r.body["messages"].as_array()?.iter().rev().find_map(|m| {
                    m["content"]
                        .as_array()?
                        .iter()
                        .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == tool_use_id)
                        .cloned()
                })
            })
            .unwrap_or_else(|| panic!("a tool result for {tool_use_id}"))
    }

    /// Runs the model's `calls` (tool name and input) in W, one per turn, with the options that
    /// `setup` adds.
    pub async fn calls(
        w: &Path,
        calls: &[(&str, Value)],
        callback: Callback,
        setup: impl FnOnce(OptionsBuilder) -> OptionsBuilder,
    ) -> Ran {
        let api = MockApi::start().await.unwrap();
        for (i, (tool, input)) in calls.iter().enumerate() {
            api.push(Response::sse(&tool_call(
                &format!("msg_{i}"),
                &format!("toolu_{i}"),
                tool,
                input,
            )));
        }
        api.push(Response::sse(&text_response("msg_end", "done")));
        let builder = against(&api.base_url(), "tilde")
            .cwd(w)
            .tools(["Bash", "Read"])
            .can_use_tool(callback.clone());
        run("Run it", setup(builder).build().unwrap()).await;
        let requests = api.requests();
        let results = (0..calls.len())
            .map(|i| tool_result(&requests, &format!("toolu_{i}")))
            .collect();
        let calls = callback.calls.lock().unwrap().clone();
        Ran { calls, results }
    }

    /// Runs one Bash call.
    pub async fn bash(
        w: &Path,
        command: &str,
        setup: impl FnOnce(OptionsBuilder) -> OptionsBuilder,
    ) -> Ran {
        calls(
            w,
            &[("Bash", json!({"command": command}))],
            Callback::default(),
            setup,
        )
        .await
    }

    /// Checks the outcome of a one-call run.
    pub fn check(ran: &Ran, outcome: Outcome, row: &str) {
        let failed = ran.results[0]["is_error"] == true;
        let asked = ran.calls.len();
        let detail = format!("{row}: asked {asked}, result {}", ran.results[0]);
        match outcome {
            Denied => assert!(asked == 0 && failed, "{detail}"),
            Asked => assert_eq!(asked, 1, "{detail}"),
            AskedNoSuggestion => {
                assert_eq!(asked, 1, "{detail}");
                assert!(ran.calls[0].suggestions.is_empty(), "{detail}");
            }
            Silent => assert!(asked == 0 && !failed, "{detail}"),
        }
    }

    /// The rule texts of a request's suggestions.
    pub fn suggested(request: &PermissionRequest) -> Vec<String> {
        request
            .suggestions
            .iter()
            .flat_map(|u| match &u.kind {
                PermissionUpdateKind::AddRules { rules, .. } => {
                    rules.iter().map(ToString::to_string).collect()
                }
                _ => Vec::new(),
            })
            .collect()
    }

    /// C001-TS-07539: a quoted or escaped `~` is an ordinary character.
    pub async fn ts_07539() {
        let rows = [
            ("Read(/~/a.txt)", "cat < '~/a.txt'", Denied),
            ("Read(/~/a.txt)", "cat < \"~/a.txt\"", Denied),
            ("Read(/~/a.txt)", r"cat < \~/a.txt", Denied),
            ("Read(~/a.txt)", "cat < '~/a.txt'", Silent),
            ("", "cat '~/a.txt'", Silent),
        ];
        for (rule, command, outcome) in rows {
            let w = workdir("07539");
            std::fs::create_dir(w.join("~")).unwrap();
            std::fs::write(w.join("~").join("a.txt"), "tilde\n").unwrap();
            let ran = bash(&w, command, |b| {
                if rule.is_empty() {
                    b
                } else {
                    b.disallowed_tools([rule])
                }
            })
            .await;
            check(&ran, outcome, &format!("{rule} {command}"));
        }
    }

    /// C001-TS-07540, every-platform rows: a word whose file cannot be determined.
    pub async fn ts_07540_every_platform() {
        let rows = [
            ("cat ~u/.ssh/id_ed25519", Asked),
            ("cat ~+/a.txt", Asked),
            ("cat ~-", Asked),
            ("cat a=~/a.txt", Asked),
            ("echo hi > ~u/x", AskedNoSuggestion),
            ("echo hi > ~\"/x\"", AskedNoSuggestion),
            ("echo hi > /dev/null", Silent),
        ];
        for (command, outcome) in rows {
            let w = workdir("07540");
            let home = w.to_string_lossy().into_owned();
            let ran = bash(&w, command, |b| b.env("HOME", home)).await;
            check(&ran, outcome, command);
        }
    }
}

#[cfg(unix)]
#[tokio::test]
async fn ts_07539_a_quoted_or_escaped_tilde_is_an_ordinary_character() {
    tilde::ts_07539().await;
}

#[cfg(windows)]
#[tokio::test]
async fn gitbash_ts_07539_a_quoted_or_escaped_tilde_is_an_ordinary_character() {
    tilde::ts_07539().await;
}

#[cfg(unix)]
#[tokio::test]
async fn ts_07540_a_word_whose_file_cannot_be_determined_every_platform() {
    tilde::ts_07540_every_platform().await;
}

#[cfg(windows)]
#[tokio::test]
async fn gitbash_ts_07540_a_word_whose_file_cannot_be_determined_every_platform() {
    tilde::ts_07540_every_platform().await;
}

/// The `@linux @macos` blocks of C001-TS-07538, C001-TS-07540 and C001-TS-07541: `HOME` comes
/// from the environment of the Bash tool's commands.
#[cfg(unix)]
mod unix {
    use serde_json::json;

    use crate::tilde::{
        Asked, AskedNoSuggestion, Callback, Denied, Silent, bash, calls, check, outside, suggested,
        workdir,
    };

    #[tokio::test]
    async fn ts_07538_a_leading_tilde_stands_for_the_session_home() {
        let srv = outside("srv-h");
        std::fs::create_dir(format!("{srv}/notes")).unwrap();
        let runtime_home = std::env::home_dir().unwrap();
        let rows = [
            (
                format!("Edit(/{srv}/notes/**)"),
                "echo hi > ~/notes/x",
                Denied,
            ),
            ("Edit(~/notes/**)".to_owned(), "echo hi > ~/notes/x", Asked),
            (
                "Read(~/.ssh/**)".to_owned(),
                "cat < ~/.ssh/id_ed25519",
                Asked,
            ),
        ];
        for (rule, command, outcome) in rows {
            let w = workdir("07538");
            let home = srv.clone();
            let ran = bash(&w, command, |b| {
                b.env("HOME", home).disallowed_tools([rule.as_str()])
            })
            .await;
            check(&ran, outcome, &format!("{rule} {command}"));
        }
        // Row 3: `HOME` is W.
        let w = workdir("07538");
        let home = w.to_string_lossy().into_owned();
        let ran = bash(&w, "cat ~/a.txt", |b| b.env("HOME", home)).await;
        check(&ran, Silent, "HOME=W cat ~/a.txt");
        // Row 4: the Read tool's path is opened by the runtime; `~/` rules anchor at its home.
        let key = runtime_home.join(".ssh").join("id_ed25519");
        let ran = calls(
            &w,
            &[("Read", json!({"file_path": key.to_string_lossy()}))],
            Callback::default(),
            |b| {
                b.env("HOME", srv.clone())
                    .disallowed_tools(["Read(~/.ssh/**)"])
            },
        )
        .await;
        check(&ran, Denied, "Read of the runtime home's key");
    }

    #[tokio::test]
    async fn ts_07540_an_unusable_home_cannot_resolve_a_tilde() {
        type Setup = fn(oxigent::OptionsBuilder) -> oxigent::OptionsBuilder;
        let rows: [(&str, Setup, &str, _); 4] = [
            (
                "unset",
                |b| b.env_unset("HOME"),
                "echo hi > ~/x",
                AskedNoSuggestion,
            ),
            (
                "empty",
                |b| b.env("HOME", ""),
                "echo hi > ~/x",
                AskedNoSuggestion,
            ),
            (
                "relative",
                |b| b.env("HOME", "h"),
                "echo hi > ~/x",
                AskedNoSuggestion,
            ),
            ("unset", |b| b.env_unset("HOME"), "cat ~/a.txt", Asked),
        ];
        for (home, setup, command, outcome) in rows {
            let w = workdir("07540u");
            let ran = bash(&w, command, setup).await;
            check(&ran, outcome, &format!("HOME {home}: {command}"));
        }
    }

    #[tokio::test]
    async fn ts_07541_accepting_the_suggestion_approves_the_same_call() {
        let srv = outside("srv-h41");
        std::fs::create_dir(format!("{srv}/notes")).unwrap();
        let user = outside("home-u41");
        let rows = [
            (
                srv.clone(),
                "echo hi > ~/notes/x",
                vec![format!("Edit(/{srv}/notes/x)")],
            ),
            (
                user.clone(),
                "make > ~/out.txt",
                vec!["Bash(make)".to_owned(), format!("Edit(/{user}/out.txt)")],
            ),
        ];
        for (home, command, expected) in rows {
            let w = workdir("07541");
            let call = ("Bash", json!({"command": command}));
            let ran = calls(&w, &[call.clone(), call], Callback::accepting(), |b| {
                b.env("HOME", home)
            })
            .await;
            assert_eq!(ran.calls.len(), 1, "{command}: the second call is approved");
            let rules = suggested(&ran.calls[0]);
            for rule in &expected {
                assert!(rules.contains(rule), "{command}: {rule} in {rules:?}");
            }
        }
    }
}

/// The `@windows` scenarios of C001-AC-0773.1 and C001-AC-0774.1 that start the runner's real Git
/// Bash (`gitbash_`): C001-TS-07537, C001-TS-07538, C001-TS-07541 to C001-TS-07545 (C001-IF-011
/// §8 "Git Bash paths without a drive", "`~` in Bash words"; defects D-021, D-022, D-038).
/// `<T>` is `cygpath -m /tmp` and `<G>` is `cygpath -m /`, upper-case drive letter.
#[cfg(windows)]
mod windows_paths {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    use oxigent::{DecisionReason, OptionsBuilder};
    use oxigent_core::process::shell::{HostEnv, locate};
    use serde_json::{Value, json};

    use crate::tilde::{
        Asked, AskedNoSuggestion, Callback, Denied, Outcome, Silent, bash, calls, check, suggested,
        with_permissions, workdir,
    };

    const GIT_LINE: &str = "C:/Program Files/Git / ntfs binary,noacl,auto 1 1";
    const AMBIGUOUS: &str = "C:/oxi-a /b /c ntfs binary,noacl 1 1";

    fn git_bash() -> PathBuf {
        locate(None, &HostEnv::from_process())
            .expect("Git Bash")
            .path
    }

    /// `cygpath <args>` through the runner's Git Bash, upper-case drive letter.
    fn cygpath(args: &str) -> String {
        let output = Command::new(git_bash())
            .args([
                "--noprofile",
                "--norc",
                "-c",
                &format!("/usr/bin/cygpath {args}"),
            ])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        // `cygpath -m /` ends with `/`; the placeholders do not.
        let text = String::from_utf8(output.stdout)
            .unwrap()
            .trim()
            .trim_end_matches('/')
            .to_owned();
        let mut chars = text.chars();
        let first = chars.next().unwrap().to_ascii_uppercase();
        format!("{first}{}", chars.as_str())
    }

    /// `<U>`: unique to the scenario, its row and the process.
    fn unique(scenario: &str, row: usize) -> String {
        format!("oxi-{scenario}-{row}-{}", std::process::id())
    }

    /// A directory with a name unique per run directly under `C:\`.
    fn c_dir(name: &str) -> PathBuf {
        let dir = PathBuf::from(format!(r"C:\oxi-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The options naming the recording wrapper as the Git Bash path, with its log file and its
    /// mode for the session query.
    fn recorder(b: OptionsBuilder, log: Option<&Path>, query: Option<&str>) -> OptionsBuilder {
        let mut b = b
            .git_bash_path(env!("CARGO_BIN_EXE_gitbash-recorder"))
            .env("OXI_GBR_BASH", git_bash().to_string_lossy());
        if let Some(log) = log {
            b = b.env("OXI_GBR_LOG", log.to_string_lossy());
        }
        if let Some(query) = query {
            b = b.env("OXI_GBR_QUERY", query);
        }
        b
    }

    fn rules(behavior: &str, rule: &str) -> Value {
        json!({ behavior: [rule] })
    }

    fn assert_absent(out: &str, row: &str) {
        assert!(!Path::new(out).exists(), "{row}: {out} exists");
    }

    #[tokio::test]
    async fn gitbash_ts_07537_a_path_without_a_drive_is_checked_as_the_file_its_mount_table_names()
    {
        let (t, g) = (cygpath("-m /tmp"), cygpath("-m /"));
        for row in 1..=7 {
            let u = unique("07537", row);
            let out = format!("{t}/{u}-out");
            let input = format!("{t}/{u}-in.txt");
            let (perms, added, command, outcome): (Value, bool, String, Outcome) = match row {
                1 => (
                    rules("deny", &format!("Edit(//{t}/**)")),
                    false,
                    format!("echo hi > /tmp/{u}-out"),
                    Denied,
                ),
                2 => (
                    rules("deny", &format!("Edit(//{g}/**)")),
                    false,
                    format!("echo hi > /tmp/../{u}-out"),
                    Denied,
                ),
                3 => (
                    rules("ask", &format!("Edit(//{t}/{u}-out)")),
                    false,
                    format!("echo hi > /tmp/{u}-out"),
                    AskedNoSuggestion,
                ),
                4 => (
                    rules("deny", "Edit(//C:/tmp/**)"),
                    false,
                    format!("echo hi > /tmp/{u}-out"),
                    Asked,
                ),
                5 => (json!({}), true, format!("cat /tmp/{u}-in.txt"), Silent),
                6 => (
                    rules("deny", &format!("Edit(//{g}/cygdrive/**)")),
                    false,
                    format!("echo hi > /cygdrive/c/oxi-deny/{u}-out"),
                    Denied,
                ),
                _ => (
                    rules("deny", "Edit(//C:/oxi-deny/**)"),
                    false,
                    format!("echo hi > /cygdrive/c/oxi-deny/{u}-out"),
                    Asked,
                ),
            };
            if row == 5 {
                std::fs::write(&input, "in\n").unwrap();
            }
            assert_absent(&out, &command);
            let w = workdir("07537");
            let tmp = t.clone();
            let ran = bash(&w, &command, |b| {
                let b = with_permissions(b, &perms);
                if added { b.add_dir(tmp) } else { b }
            })
            .await;
            check(&ran, outcome, &format!("row {row}: {command}"));
            if row == 3 {
                let expected = format!("Edit(//{t}/{u}-out)");
                assert!(
                    matches!(&ran.calls[0].decision_reason,
                        DecisionReason::AskRule { rule } if rule.to_string() == expected),
                    "row 3: {:?}",
                    ran.calls[0].decision_reason
                );
            }
            assert_absent(&out, &command);
            let _ = std::fs::remove_file(&input);
        }
    }

    #[tokio::test]
    async fn gitbash_ts_07538_a_leading_tilde_stands_for_the_git_bash_home() {
        let g = cygpath("-m /");
        // Row 1: HOME written as a Windows path, held by Git Bash as `/c/…`.
        let h = c_dir("h1");
        let text = h.to_string_lossy().into_owned();
        let rule = format!("Edit(//{}/**)", text.replace('\\', "/"));
        let w = workdir("07538");
        let home = text.clone();
        let ran = bash(&w, "echo hi > ~/x", |b| {
            with_permissions(b, &rules("deny", &rule)).env("HOME", home)
        })
        .await;
        check(&ran, Denied, "row 1");
        assert!(!h.join("x").exists());
        let _ = std::fs::remove_dir_all(&h);
        // Row 2: a HOME without a drive maps through the mount table.
        let rule = format!("Edit(//{g}/home/oxi/**)");
        let ran = bash(&w, "echo hi > ~/x", |b| {
            with_permissions(b, &rules("deny", &rule)).env("HOME", "/home/oxi")
        })
        .await;
        check(&ran, Denied, "row 2");
        // Row 3: a UNC HOME, also an additional working directory, gives a UNC operand.
        let h = c_dir("h3");
        std::fs::write(h.join("a.txt"), "a\n").unwrap();
        let name = h.file_name().unwrap().to_string_lossy().into_owned();
        let share = format!(r"\\localhost\C$\{name}");
        assert!(
            std::fs::read_to_string(format!(r"{share}\a.txt")).is_ok(),
            "the administrative share {share} cannot be reached"
        );
        let home = share.clone();
        let ran = bash(&w, "cat ~/a.txt", |b| b.env("HOME", home).add_dir(share)).await;
        check(&ran, Asked, "row 3");
        let _ = std::fs::remove_dir_all(&h);
    }

    #[tokio::test]
    async fn gitbash_ts_07541_accepting_the_suggestion_for_a_tilde_target_approves_the_same_call() {
        let h = c_dir("h41");
        let text = h.to_string_lossy().into_owned();
        let expected = format!("Edit(//{}/x)", text.replace('\\', "/"));
        let w = workdir("07541w");
        let call = ("Bash", json!({"command": "echo hi > ~/x"}));
        let ran = calls(&w, &[call.clone(), call], Callback::accepting(), |b| {
            b.env("HOME", text)
        })
        .await;
        assert_eq!(ran.calls.len(), 1, "the second call is approved");
        let rules = suggested(&ran.calls[0]);
        assert!(rules.contains(&expected), "{expected} in {rules:?}");
        let _ = std::fs::remove_dir_all(&h);
    }

    /// The query starts in the wrapper's log.
    fn query_starts(log: &Path) -> usize {
        std::fs::read_to_string(log)
            .unwrap_or_default()
            .lines()
            .filter(|l| {
                let args: Vec<&str> = l.split('\u{1f}').collect();
                args.starts_with(&["--noprofile", "--norc", "-c"])
                    && args.iter().any(|a| a.contains("/proc/mounts"))
            })
            .count()
    }

    #[tokio::test]
    async fn gitbash_ts_07542_the_session_asks_its_git_bash_once_and_only_when_needed() {
        let u = unique("07542", 1);
        let rows = [
            (format!("echo hi > /tmp/{u}-out"), "cat ~/oxi-b.txt", 1),
            ("make > out.txt".to_owned(), "cat /c/oxi/x.txt", 0),
        ];
        for (row, (call1, call2, n)) in rows.into_iter().enumerate() {
            let w = workdir("07542");
            let log = w.parent().unwrap().join(format!("{u}-{row}.log"));
            let _ = std::fs::remove_file(&log);
            let ran = calls(
                &w,
                &[
                    ("Bash", json!({"command": call1})),
                    ("Bash", json!({"command": call2})),
                ],
                Callback::default(),
                |b| recorder(b, Some(&log), None),
            )
            .await;
            assert_eq!(
                ran.calls.len(),
                2,
                "row {row}: the callback is asked for each call"
            );
            assert_eq!(query_starts(&log), n, "row {row}");
            let _ = std::fs::remove_file(&log);
        }
    }

    #[tokio::test]
    async fn gitbash_ts_07543_a_word_the_mount_table_cannot_give_is_never_another_file() {
        let t = cygpath("-m /tmp");
        let u = unique("07543", 1);
        let input = format!("{t}/{u}-in.txt");
        std::fs::write(&input, "in\n").unwrap();
        let w = workdir("07543");
        for (command, outcome) in [
            ("echo hi > /dev/tty".to_owned(), AskedNoSuggestion),
            ("cat < /proc/version".to_owned(), AskedNoSuggestion),
        ] {
            let ran = bash(&w, &command, |b| b).await;
            check(&ran, outcome, &command);
        }
        for (command, outcome) in [
            (format!("echo hi > /tmp/{u}-out"), AskedNoSuggestion),
            (format!("cat /tmp/{u}-in.txt"), Asked),
            ("echo hi > ~/x".to_owned(), AskedNoSuggestion),
        ] {
            let ran = bash(&w, &command, |b| recorder(b, None, Some("fail"))).await;
            check(&ran, outcome, &format!("failed query: {command}"));
        }
        let ran = bash(&w, "echo hi > /c/oxi-deny/x", |b| {
            recorder(
                with_permissions(b, &rules("deny", "Edit(//C:/oxi-deny/**)")),
                None,
                Some("fail"),
            )
        })
        .await;
        check(&ran, Denied, "failed query: drive form");
        assert_absent(&format!("{t}/{u}-out"), "failed query");
        let _ = std::fs::remove_file(&input);
    }

    #[tokio::test]
    async fn gitbash_ts_07544_accepting_the_suggestion_for_a_target_without_a_drive() {
        let (t, long) = (cygpath("-m /tmp"), cygpath("-m -l /tmp"));
        for (row, (command, expected)) in [
            ("echo hi > /tmp/{u}-out", vec!["Edit(//{t}/{u}-out)"]),
            (
                "make > /tmp/{u}-out",
                vec!["Bash(make)", "Edit(//{t}/{u}-out)"],
            ),
            ("cat < /tmp/{u}-in.txt", vec!["Read(//{t}/{u}-in.txt)"]),
        ]
        .into_iter()
        .enumerate()
        {
            let u = unique("07544", row);
            let fill = |text: &str, t: &str| text.replace("{u}", &u).replace("{t}", t);
            let command = fill(command, &t);
            let input = format!("{t}/{u}-in.txt");
            let out = format!("{t}/{u}-out");
            std::fs::write(&input, "in\n").unwrap();
            assert_absent(&out, &command);
            let w = workdir("07544");
            let call = ("Bash", json!({"command": command}));
            let ran = calls(&w, &[call.clone(), call], Callback::accepting(), |b| b).await;
            assert_eq!(ran.calls.len(), 1, "{command}: the second call is approved");
            let rules = suggested(&ran.calls[0]);
            for rule in &expected {
                assert!(
                    rules.contains(&fill(rule, &t)),
                    "{command}: {rule} in {rules:?}"
                );
                if long != t {
                    assert!(rules.contains(&fill(rule, &long)), "{command}: long form");
                }
            }
            let _ = std::fs::remove_file(&input);
            let _ = std::fs::remove_file(&out);
        }
    }

    #[tokio::test]
    async fn gitbash_ts_07545_mount_lines_split_from_the_right_an_ambiguous_line_leaves_no_table() {
        let git = "Edit(//C:/Program Files/Git/oxi-deny/**)";
        let rows: [(&[&str], &str, &str, Outcome); 7] = [
            (&[GIT_LINE], git, "echo hi > /oxi-deny/x", Denied),
            (
                &[r"C:/Program\040Files/Git / ntfs binary,noacl,auto 1 1"],
                git,
                "echo hi > /oxi-deny/x",
                Denied,
            ),
            (
                &[GIT_LINE, "C:/oxi-m /my dir ntfs binary,noacl 1 1"],
                "Edit(//C:/oxi-m/**)",
                "echo hi > \"/my dir/x\"",
                Denied,
            ),
            (
                &[GIT_LINE, AMBIGUOUS],
                git,
                "echo hi > /oxi-deny/x",
                AskedNoSuggestion,
            ),
            (
                &[GIT_LINE, AMBIGUOUS],
                "",
                "echo hi > /tmp/x",
                AskedNoSuggestion,
            ),
            (
                &[GIT_LINE, "none /oxi-n ntfs binary 0 0"],
                "Edit(//C:/Program Files/Git/oxi-n/**)",
                "echo hi > /oxi-n/x",
                Denied,
            ),
            (
                &[GIT_LINE, AMBIGUOUS],
                "",
                "echo hi > ~/x",
                AskedNoSuggestion,
            ),
        ];
        for (row, (lines, rule, command, outcome)) in rows.into_iter().enumerate() {
            let w = workdir("07545");
            let answer = w.parent().unwrap().join(unique("07545", row));
            let mut bytes = b"H/c/oxi-h\0".to_vec();
            for line in lines {
                bytes.extend_from_slice(line.as_bytes());
                bytes.push(b'\n');
            }
            std::fs::write(&answer, bytes).unwrap();
            let mode = format!("answer:{}", answer.display());
            let ran = bash(&w, command, |b| {
                let b = if rule.is_empty() {
                    b
                } else {
                    with_permissions(b, &rules("deny", rule))
                };
                recorder(b, None, Some(&mode))
            })
            .await;
            check(&ran, outcome, &format!("row {}: {command}", row + 1));
            let _ = std::fs::remove_file(&answer);
        }
    }
}
