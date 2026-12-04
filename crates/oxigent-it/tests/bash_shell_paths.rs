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
#[cfg_attr(windows, allow(dead_code))] // the Windows blocks need the session query (D-021)
mod tilde {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use oxigent::{
        BoxFuture, HandlerError, OptionsBuilder, PermissionDecision, PermissionHandler,
        PermissionRequest, PermissionUpdateKind,
    };
    use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
    use serde_json::{Value, json};

    use crate::support::{against, run, temp_dir, text_response, tool_call};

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
