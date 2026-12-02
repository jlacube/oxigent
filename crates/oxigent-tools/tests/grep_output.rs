//! C001-T-061: the Grep tool's output modes and paging (C001-REQ-0439 to C001-REQ-0442,
//! C001-REQ-0447, C001-REQ-0448; C001-IF-012 §8), calling the tool through the dispatcher.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use oxigent_core::permission::gate::AllowAll;
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall};
use oxigent_core::tools::schema::compile;
use oxigent_protocol::{SessionId, ToolResultBlock, ToolResultContent};
use oxigent_tools::grep::{GrepTool, input_schema};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-grepout-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let c = std::fs::canonicalize(&dir).unwrap().display().to_string();
    PathBuf::from(c.strip_prefix(r"\\?\").unwrap_or(&c))
}

async fn grep(w: &Path, input: Value) -> String {
    let d = Dispatcher::new(
        vec![DispatchTool {
            handler: Arc::new(GrepTool::new(None)),
            schema: Arc::new(compile(&input_schema()).unwrap()),
        }],
        Arc::new(AllowAll),
        SessionId::new_random(),
        w.to_path_buf(),
    );
    let block: ToolResultBlock = d
        .dispatch(
            vec![ToolCall {
                id: "g".into(),
                name: "Grep".into(),
                input,
            }],
            &CancellationToken::new(),
        )
        .await
        .results
        .remove(0);
    assert!(!block.is_error);
    block
        .content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn show(w: &Path, name: &str) -> String {
    w.join(name).display().to_string()
}

/// The line numbers of `file` in a content-mode result.
fn numbers(text: &str, file: &str) -> Vec<u64> {
    text.lines()
        .filter_map(|l| l.strip_prefix(file))
        .filter_map(|rest| rest[1..].split([':', '-']).next()?.parse().ok())
        .collect()
}

#[tokio::test]
async fn grep_output_files_with_matches_ts_0482() {
    let w = workdir("ts0482");
    std::fs::write(w.join("a.rs"), "todo\ntodo\ntodo\n").unwrap();
    std::fs::write(w.join("b.rs"), "todo\n").unwrap();
    std::fs::write(w.join("c.rs"), "none\n").unwrap();
    for input in [
        json!({"pattern": "todo"}),
        json!({"pattern": "todo", "output_mode": "files_with_matches"}),
    ] {
        let mut lines: Vec<String> = grep(&w, input).await.lines().map(str::to_owned).collect();
        lines.sort();
        assert_eq!(lines, vec![show(&w, "a.rs"), show(&w, "b.rs")]);
    }
}

#[tokio::test]
async fn grep_output_content_mode_ts_0483() {
    let w = workdir("ts0483");
    std::fs::create_dir_all(w.join("src")).unwrap();
    std::fs::write(
        w.join("src/a.rs"),
        "let a = 0;\nlet total = 0;\nreturn total;\n",
    )
    .unwrap();
    let text = grep(&w, json!({"pattern": "total", "output_mode": "content"})).await;
    let file = w.join("src").join("a.rs").display().to_string();
    assert_eq!(
        text,
        format!("{file}:2:let total = 0;\n{file}:3:return total;\n")
    );
}

#[tokio::test]
async fn grep_output_context_lines_ts_0484_ts_0485() {
    let w = workdir("ts0484");
    let nine: String = (1..=9).map(|i| format!("l{i}\n")).collect();
    std::fs::write(w.join("n.txt"), nine).unwrap();
    let file = show(&w, "n.txt");
    for (option, lines) in [
        ("-A", vec![5, 6]),
        ("-B", vec![4, 5]),
        ("-C", vec![4, 5, 6]),
    ] {
        let text = grep(
            &w,
            json!({"pattern": "^l5$", "output_mode": "content", option: 1}),
        )
        .await;
        assert_eq!(numbers(&text, &file), lines, "{option}: {text}");
    }
    let text = grep(
        &w,
        json!({"pattern": "^l1$", "output_mode": "content", "-B": 2}),
    )
    .await;
    assert_eq!(numbers(&text, &file), vec![1]);
}

#[tokio::test]
async fn grep_output_count_mode_ts_0486() {
    let w = workdir("ts0486");
    std::fs::write(w.join("a.rs"), "todo\ntodo\ntodo\n").unwrap();
    std::fs::write(w.join("b.rs"), "todo\n").unwrap();
    std::fs::write(w.join("c.rs"), "none\n").unwrap();
    let text = grep(&w, json!({"pattern": "todo", "output_mode": "count"})).await;
    assert!(text.contains(&format!("{}:3", show(&w, "a.rs"))), "{text}");
    assert!(text.contains(&format!("{}:1", show(&w, "b.rs"))), "{text}");
    assert!(text.contains("Total: 4 matches in 2 files"), "{text}");
    assert!(!text.contains("c.rs"));
}

/// Ten files m01 to m10, each with "hit", m10 modified last.
fn ten(w: &Path) {
    let base = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    for i in 1..=10 {
        let p = w.join(format!("m{i:02}.txt"));
        std::fs::write(&p, "hit\n").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&p)
            .unwrap()
            .set_modified(base + Duration::from_secs(i))
            .unwrap();
    }
}

#[tokio::test]
async fn grep_output_paging_ts_0491_ts_0492() {
    let w = workdir("ts0491");
    ten(&w);
    let all: Vec<String> = grep(&w, json!({"pattern": "hit"}))
        .await
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(all.len(), 10);
    for (offset, limit, range) in [
        (Some(0), Some(3), 0..3),
        (Some(3), Some(3), 3..6),
        (Some(8), None, 8..10),
        (Some(9), Some(5), 9..10),
    ] {
        let mut input = json!({"pattern": "hit"});
        if let Some(o) = offset {
            input["offset"] = json!(o);
        }
        if let Some(l) = limit {
            input["head_limit"] = json!(l);
        }
        let page: Vec<String> = grep(&w, input).await.lines().map(str::to_owned).collect();
        assert_eq!(page, all[range.clone()].to_vec(), "{offset:?} {limit:?}");
    }
    let content: Vec<String> = grep(&w, json!({"pattern": "hit", "output_mode": "content"}))
        .await
        .lines()
        .map(str::to_owned)
        .collect();
    let page: Vec<String> = grep(
        &w,
        json!({"pattern": "hit", "output_mode": "content", "head_limit": 2}),
    )
    .await
    .lines()
    .map(str::to_owned)
    .collect();
    assert_eq!(page, content[..2].to_vec());
}

#[tokio::test]
async fn grep_output_offset_past_the_entries_ts_0493() {
    let w = workdir("ts0493");
    ten(&w);
    for offset in [10, 15] {
        let text = grep(&w, json!({"pattern": "hit", "offset": offset})).await;
        assert!(
            text.contains("No entries at this offset") && text.contains("10"),
            "{text}"
        );
    }
}
