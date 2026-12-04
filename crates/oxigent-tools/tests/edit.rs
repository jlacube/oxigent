//! C001-T-058: the Edit tool (C001-REQ-0420 to C001-REQ-0431; C001-IF-012 §6) through the
//! dispatcher and the permission engine, with the Read, Write and Bash tools of the same session
//! sharing its read state (the shell read of C001-REQ-0431).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, Outcome, PermissionEngine};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::process::shell::{HostEnv, SessionShell};
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall, ToolHandler};
use oxigent_core::tools::schema::compile;
use oxigent_model::table::{ModelTable, PriorRead};
use oxigent_protocol::{
    PermissionMode, RuleBehavior, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use oxigent_tools::bash::BashTool;
use oxigent_tools::edit::EditTool;
use oxigent_tools::read::ReadTool;
use oxigent_tools::read_state::ReadState;
use oxigent_tools::write::{PriorReadRule, WriteTool};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-edit-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let c = std::fs::canonicalize(&dir).unwrap().display().to_string();
    PathBuf::from(c.strip_prefix(r"\\?\").unwrap_or(&c))
}

fn rule_path(p: &Path) -> String {
    let t = p.display().to_string().replace('\\', "/");
    format!("//{}", t.strip_prefix('/').unwrap_or(&t))
}

struct Setup {
    rules: Vec<(RuleBehavior, String)>,
    mode: PermissionMode,
    prior: PriorRead,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            rules: Vec::new(),
            mode: PermissionMode::AcceptEdits,
            prior: PriorRead::Required,
        }
    }
}

struct Session(Dispatcher);

fn session(w: &Path, setup: Setup) -> Session {
    let mut rules = RuleSet::new();
    for (b, t) in &setup.rules {
        rules
            .add_text(Layer::Options, *b, t, &Diagnostics::disabled())
            .unwrap();
    }
    let engine = PermissionEngine::new(EngineConfig {
        rules,
        dirs: WorkingDirs::new(DirForms::of(w, w)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(setup.mode, false)),
        cwd: w.to_path_buf(),
        home: None,
        shell_home: None,
        callback: None,
        diagnostics: Diagnostics::disabled(),
    });
    let state = Arc::new(ReadState::default());
    let dry = engine.clone();
    let prior = PriorReadRule {
        rule: setup.prior,
        read_approved: Some(Arc::new(move |p: &Path| {
            dry.decide("Read", &json!({"file_path": p.to_string_lossy()})) == Outcome::Allow
        })),
    };
    let home = workdir("home");
    let mut env: Vec<_> = std::env::vars_os()
        .filter(|(k, _)| !k.to_string_lossy().eq_ignore_ascii_case("HOME"))
        .collect();
    env.push(("HOME".into(), home.into_os_string()));
    let shell = Arc::new(SessionShell::new(None, HostEnv::from_process()));
    let tool = |h: Arc<dyn ToolHandler>, schema: Value| DispatchTool {
        handler: h,
        schema: Arc::new(compile(&schema).unwrap()),
    };
    Session(Dispatcher::new(
        vec![
            tool(
                Arc::new(ReadTool::new(Arc::clone(&state))),
                oxigent_tools::read::input_schema(),
            ),
            tool(
                Arc::new(WriteTool::new(Arc::clone(&state), prior.clone())),
                oxigent_tools::write::input_schema(),
            ),
            tool(
                Arc::new(EditTool::new(Arc::clone(&state), prior)),
                oxigent_tools::edit::input_schema(),
            ),
            tool(
                Arc::new(BashTool::new(shell).with_env(env).with_read_state(state)),
                oxigent_tools::bash::input_schema(),
            ),
        ],
        Arc::new(engine),
        SessionId::new_random(),
        w.to_path_buf(),
    ))
}

impl Session {
    async fn call(&self, name: &str, input: Value) -> ToolResultBlock {
        self.0
            .dispatch(
                vec![ToolCall {
                    id: "t".into(),
                    name: name.into(),
                    input,
                }],
                &CancellationToken::new(),
            )
            .await
            .results
            .remove(0)
    }

    async fn read(&self, p: &Path) {
        self.call("Read", json!({"file_path": p.to_string_lossy()}))
            .await;
    }

    async fn edit(&self, p: &Path, old: &str, new: &str, all: Option<bool>) -> ToolResultBlock {
        let mut input =
            json!({"file_path": p.to_string_lossy(), "old_string": old, "new_string": new});
        if let Some(all) = all {
            input["replace_all"] = json!(all);
        }
        self.call("Edit", input).await
    }
}

fn text(b: &ToolResultBlock) -> String {
    b.content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn content(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

/// A file with its content, read by the session.
async fn read_file(s: &Session, p: &Path, c: &str) {
    std::fs::write(p, c).unwrap();
    s.read(p).await;
}

#[tokio::test]
async fn edit_replacements_ts_0449_to_ts_0454() {
    let w = workdir("ts0449");
    let s = session(&w, Setup::default());
    let main = w.join("main.rs");
    read_file(&s, &main, "let x = 1;\nlet y = 2;\n").await;
    s.edit(&main, "x = 1", "x = 10", None).await;
    assert_eq!(content(&main), "let x = 10;\nlet y = 2;\n");
    // C001-TS-0450: changed on disk after the read.
    read_file(&s, &main, "let x = 1;\n").await;
    std::fs::write(&main, "let x = 1;\nlet z = 3;\n").unwrap();
    s.edit(&main, "x = 1", "x = 10", None).await;
    assert_eq!(content(&main), "let x = 10;\nlet z = 3;\n");
    // C001-TS-0451: literal matching.
    let re = w.join("re.txt");
    read_file(&s, &re, "axb\na.b\n").await;
    s.edit(&re, "a.b", "A.B", None).await;
    assert_eq!(content(&re), "axb\nA.B\n");
    // C001-TS-0453, C001-TS-0454: replace_all.
    let f = w.join("f.txt");
    read_file(&s, &f, "foo bar foo\nfoo\n").await;
    let b = s.edit(&f, "foo", "baz", Some(true)).await;
    assert_eq!(content(&f), "baz bar baz\nbaz\n");
    assert!(text(&b).contains("3 replacements"), "{}", text(&b));
    read_file(&s, &f, "foo\n").await;
    let b = s.edit(&f, "foo", "baz", Some(true)).await;
    assert_eq!(content(&f), "baz\n");
    assert!(text(&b).contains("1 replacement"), "{}", text(&b));
}

#[tokio::test]
async fn edit_a_read_deny_rule_blocks_an_edit_ts_0452() {
    let w = workdir("ts0452");
    let env = w.join("secret.env");
    std::fs::write(&env, "TOKEN=1\n").unwrap();
    let r = rule_path(&env);
    let s = session(
        &w,
        Setup {
            rules: vec![
                (RuleBehavior::Deny, format!("Read({r})")),
                (RuleBehavior::Allow, format!("Edit({r})")),
            ],
            ..Setup::default()
        },
    );
    let b = s.edit(&env, "TOKEN=1", "TOKEN=2", None).await;
    assert_eq!(b.error_kind, Some(ToolErrorKind::PermissionDenied));
    assert_eq!(content(&env), "TOKEN=1\n");
}

#[tokio::test]
async fn edit_refusals_ts_0455_to_ts_0460() {
    let w = workdir("ts0455");
    let s = session(&w, Setup::default());
    let main = w.join("main.rs");
    read_file(&s, &main, "let x = 1;\n").await;
    for (old, all) in [("x  = 1", false), ("Let x", false), ("x = 2", true)] {
        let b = s.edit(&main, old, "y", Some(all)).await;
        assert_eq!(b.error_kind, Some(ToolErrorKind::NoMatch), "{old}");
        assert!(text(&b).contains("was not found"));
    }
    assert_eq!(content(&main), "let x = 1;\n");
    let f = w.join("f.txt");
    read_file(&s, &f, "foo\nfoo\n").await;
    for all in [None, Some(false)] {
        let b = s.edit(&f, "foo", "bar", all).await;
        assert_eq!(b.error_kind, Some(ToolErrorKind::AmbiguousMatch));
        assert!(text(&b).contains("occurs 2 times"), "{}", text(&b));
    }
    assert_eq!(content(&f), "foo\nfoo\n");
    read_file(&s, &f, "foo\n").await;
    let before = std::fs::metadata(&f).unwrap().modified().unwrap();
    let b = s.edit(&f, "foo", "foo", None).await;
    assert_eq!(b.error_kind, Some(ToolErrorKind::NoChange));
    assert!(text(&b).contains("No change to make"));
    assert_eq!(std::fs::metadata(&f).unwrap().modified().unwrap(), before);
    let b = s.edit(&f, "", "bar", None).await;
    assert!(
        b.is_error && text(&b).contains("Write tool"),
        "{}",
        text(&b)
    );
    assert_eq!(content(&f), "foo\n");
    let missing = w.join("missing.rs");
    let b = s.edit(&missing, "a", "b", None).await;
    assert_eq!(b.error_kind, Some(ToolErrorKind::NotFound));
    assert!(!missing.exists());
}

#[tokio::test]
async fn edit_encodings_ts_0461_ts_0462() {
    let w = workdir("ts0461");
    let s = session(&w, Setup::default());
    let mut be = vec![0xFE, 0xFF];
    for u in "caf\n".encode_utf16() {
        be.extend(u.to_be_bytes());
    }
    for bytes in [b"caf\xe9\n".to_vec(), be] {
        let enc = w.join("enc.txt");
        std::fs::write(&enc, &bytes).unwrap();
        s.read(&enc).await;
        let b = s.edit(&enc, "caf", "tea", None).await;
        assert_eq!(
            b.error_kind,
            Some(ToolErrorKind::EncodingUnsupported),
            "{}",
            text(&b)
        );
        assert_eq!(std::fs::read(&enc).unwrap(), bytes);
    }
    let le = |t: &str| {
        let mut b = vec![0xFF, 0xFE];
        for u in t.encode_utf16() {
            b.extend(u.to_le_bytes());
        }
        b
    };
    let cfg = w.join("cfg.ini");
    std::fs::write(&cfg, le("name = old\r\n")).unwrap();
    s.read(&cfg).await;
    s.edit(&cfg, "old", "new", None).await;
    assert_eq!(std::fs::read(&cfg).unwrap(), le("name = new\r\n"));
}

#[tokio::test]
async fn edit_the_prior_read_rule_ts_0463_to_ts_0467() {
    let table = ModelTable::release().unwrap();
    let w = workdir("ts0463");
    let main = w.join("main.rs");
    std::fs::write(&main, "let x = 1;\n").unwrap();
    let s = session(
        &w,
        Setup {
            prior: table.prior_read("claude-test-unknown-1"),
            ..Setup::default()
        },
    );
    let b = s.edit(&main, "x = 1", "x = 2", None).await;
    assert_eq!(
        text(&b),
        format!("Read {} before changing it.", main.display())
    );
    assert_eq!(content(&main), "let x = 1;\n");
    // C001-TS-0464: a partial view.
    let long = w.join("long.txt");
    let lines: String = std::iter::once("head\n".to_owned())
        .chain((1..5000).map(|i| format!("{i:046}\n")))
        .collect();
    std::fs::write(&long, &lines).unwrap();
    s.read(&long).await;
    assert_eq!(
        s.edit(&long, "head", "top", None).await.error_kind,
        Some(ToolErrorKind::ReadRequired)
    );
    assert_eq!(content(&long), lines);
    // C001-TS-0465 to C001-TS-0467: the relaxed rule.
    let relaxed = session(
        &w,
        Setup {
            prior: PriorRead::Relaxed,
            ..Setup::default()
        },
    );
    relaxed.edit(&main, "x = 1", "x = 2", None).await;
    assert_eq!(content(&main), "let x = 2;\n");
    relaxed.read(&long).await;
    assert_eq!(
        relaxed.edit(&long, "head", "top", None).await.error_kind,
        Some(ToolErrorKind::ReadRequired)
    );
    let guarded = w.join("guarded.txt");
    std::fs::write(&guarded, "keep\n").unwrap();
    let g = rule_path(&guarded);
    let s = session(
        &w,
        Setup {
            prior: PriorRead::Relaxed,
            mode: PermissionMode::Default,
            rules: vec![
                (RuleBehavior::Ask, format!("Read({g})")),
                (RuleBehavior::Allow, format!("Edit({g})")),
            ],
        },
    );
    assert_eq!(
        s.edit(&guarded, "keep", "gone", None).await.error_kind,
        Some(ToolErrorKind::ReadRequired)
    );
    assert_eq!(content(&guarded), "keep\n");
}

fn has(cmd: &str) -> bool {
    std::process::Command::new(cmd)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[tokio::test]
async fn edit_after_a_counted_shell_read_ts_0468() {
    for command in [
        "cat main.rs",
        "head -n 5 main.rs",
        "tail main.rs",
        "sed -n '1,3p' main.rs",
        "grep fn main.rs",
        "rg fn main.rs",
    ] {
        if command.starts_with("rg ") && !has("rg") {
            eprintln!("rg is not installed on this runner; row skipped");
            continue;
        }
        let w = workdir("ts0468");
        let main = w.join("main.rs");
        std::fs::write(&main, "fn main() {}\n").unwrap();
        let s = session(
            &w,
            Setup {
                rules: vec![(RuleBehavior::Allow, "Bash".into())],
                ..Setup::default()
            },
        );
        let ran = s.call("Bash", json!({"command": command})).await;
        assert!(!ran.is_error, "{command}: {}", text(&ran));
        let b = s.edit(&main, "main", "start", None).await;
        assert!(!b.is_error, "{command}: {}", text(&b));
        assert_eq!(content(&main), "fn start() {}\n", "{command}");
    }
}

#[tokio::test]
async fn edit_shell_commands_that_do_not_count_ts_0469() {
    for (command, deny) in [
        ("cat main.rs | head -n 1", false),
        ("cat main.rs > copy.rs", false),
        ("cat main.rs other.rs", false),
        ("cat main.rs && touch x.txt", false),
        ("grep zzz main.rs", false),
        ("cat main.rs", true),
    ] {
        let w = workdir("ts0469");
        let main = w.join("main.rs");
        std::fs::write(&main, "fn main() {}\n").unwrap();
        std::fs::write(w.join("other.rs"), "x\n").unwrap();
        let rule = if deny {
            (RuleBehavior::Deny, "Bash(cat *)".to_owned())
        } else {
            (RuleBehavior::Allow, "Bash".to_owned())
        };
        let s = session(
            &w,
            Setup {
                rules: vec![rule],
                mode: PermissionMode::BypassPermissions,
                ..Setup::default()
            },
        );
        s.call("Bash", json!({"command": command})).await;
        let b = s.edit(&main, "main", "start", None).await;
        assert_eq!(
            b.error_kind,
            Some(ToolErrorKind::ReadRequired),
            "{command}: {}",
            text(&b)
        );
        assert_eq!(content(&main), "fn main() {}\n", "{command}");
    }
}

#[tokio::test]
async fn edit_an_edit_inside_runs_silently_ts_0705() {
    let w = workdir("ts0705");
    std::fs::create_dir_all(w.join("src")).unwrap();
    let main = w.join("src/main.rs");
    let s = session(&w, Setup::default());
    let b = s
        .call(
            "Write",
            json!({"file_path": main.to_string_lossy(), "content": "fn main() {}\n"}),
        )
        .await;
    assert!(!b.is_error, "{}", text(&b));
    assert_eq!(content(&main), "fn main() {}\n");
    let b = s.edit(&main, "main", "start", None).await;
    assert!(!b.is_error, "{}", text(&b));
    assert_eq!(content(&main), "fn start() {}\n");
}
