//! C001-T-056: the Read tool's size rules (C001-REQ-0404 to C001-REQ-0407, C001-REQ-0453;
//! C001-IF-012 §3, §4), calling the tool function with the remaining context the scenario gives.
//! Files are built so their numbered result text has the scenario's exact byte count.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_core::tools::dispatch::CallOutput;
use oxigent_protocol::{ToolErrorKind, ToolResultContent};
use oxigent_tools::read::{TOKEN_LIMIT, estimate, read};
use oxigent_tools::read_state::ReadState;
use serde_json::{Value, json};

fn workdir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-readlim-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn digits(n: usize) -> usize {
    n.to_string().len()
}

/// Writes `n` lines of `x` whose numbered result text (`<i>\t<line>\n`) is `result` bytes.
fn lines_with_result(path: &Path, n: usize, result: usize) {
    let prefix: usize = (1..=n).map(|i| digits(i) + 2).sum();
    let content = result - prefix;
    let (q, r) = (content / n, content % n);
    let text: String = (0..n)
        .map(|i| format!("{}\n", "x".repeat(q + usize::from(i < r))))
        .collect();
    std::fs::write(path, text).unwrap();
}

/// Writes `n` lines of `x` making a file of `size` bytes.
fn lines_with_size(path: &Path, n: usize, size: usize) {
    let content = size - n;
    let (q, r) = (content / n, content % n);
    let text: String = (0..n)
        .map(|i| format!("{}\n", "x".repeat(q + usize::from(i < r))))
        .collect();
    assert_eq!(text.len(), size);
    std::fs::write(path, text).unwrap();
}

fn call(path: &Path, extra: Value, remaining: u64) -> CallOutput {
    let mut input = json!({"file_path": path.to_string_lossy()});
    for (k, v) in extra.as_object().unwrap() {
        input[k] = v.clone();
    }
    read(
        &ReadState::default(),
        &input,
        path.parent().unwrap(),
        remaining,
    )
}

fn text(out: &CallOutput) -> String {
    out.content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn numbered(out: &CallOutput) -> Vec<usize> {
    text(out)
        .lines()
        .filter_map(|l| l.split_once('\t').and_then(|(n, _)| n.parse().ok()))
        .collect()
}

const ANY: u64 = TOKEN_LIMIT;

#[test]
fn read_limits_a_range_above_the_token_limit_ts_0410_ts_0411() {
    let w = workdir();
    let big = w.join("big.log");
    lines_with_result(&big, 4000, 240_000);
    let out = call(&big, json!({"offset": 1, "limit": 4000}), ANY);
    assert_eq!(out.error_kind, Some(ToolErrorKind::TooLarge));
    let t = text(&out);
    assert!(
        t.contains("60000") && t.contains("offset and limit") && !t.contains("\tx"),
        "{t}"
    );
    for (bytes, ok) in [(100_000, true), (100_001, false)] {
        let edge = w.join(format!("edge{bytes}.log"));
        lines_with_result(&edge, 500, bytes);
        let out = call(&edge, json!({"offset": 1, "limit": 500}), ANY);
        if ok {
            assert_eq!(numbered(&out), (1..=500).collect::<Vec<_>>());
        } else {
            assert!(text(&out).contains("25001"), "{}", text(&out));
        }
    }
}

#[test]
fn read_limits_whole_file_size_ts_0412_to_ts_0414() {
    let w = workdir();
    let dump = w.join("dump.txt");
    lines_with_size(&dump, 20_000, 1_048_576);
    let out = call(&dump, json!({}), ANY);
    let t = text(&out);
    assert!(
        t.contains("1048576 bytes") && t.contains("offset and limit"),
        "{t}"
    );
    for (size, ok) in [(262_144, true), (262_145, false)] {
        let edge = w.join(format!("edge{size}.txt"));
        lines_with_size(&edge, 2_000, size);
        let out = call(&edge, json!({}), ANY);
        if ok {
            assert_ne!(out.error_kind, Some(ToolErrorKind::TooLarge));
            assert!(text(&out).starts_with("1\t"));
        } else {
            assert!(text(&out).contains("262145 bytes"));
        }
    }
    // C001-TS-0414: a ranged read is not refused by size.
    let out = call(&dump, json!({"offset": 100, "limit": 10}), ANY);
    assert_eq!(numbered(&out), (100..=109).collect::<Vec<_>>());
}

#[test]
fn read_limits_partial_view_and_exact_fit_ts_0415_ts_0416() {
    let w = workdir();
    let long = w.join("long.txt");
    lines_with_result(&long, 5000, 240_000);
    let out = call(&long, json!({}), ANY);
    let lines = numbered(&out);
    let n = lines.len();
    assert!(n < 5000 && lines == (1..=n).collect::<Vec<_>>());
    let t = text(&out);
    let body: String = t
        .lines()
        .filter(|l| l.contains('\t'))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(estimate(&body) <= 25_000);
    assert!(
        t.trim_end().ends_with(&format!(
            "[PARTIAL view: lines 1-{n} of 5000. Read more with offset and limit.]"
        )),
        "{}",
        &t[t.len() - 120..]
    );
    let fit = w.join("fit.txt");
    lines_with_result(&fit, 1200, 100_000);
    let out = call(&fit, json!({}), ANY);
    assert_eq!(numbered(&out), (1..=1200).collect::<Vec<_>>());
    assert!(!text(&out).contains("PARTIAL"));
}

#[test]
fn read_limits_allow_large_ts_0417_ts_04502_ts_04504() {
    let w = workdir();
    let large = w.join("large.txt");
    lines_with_result(&large, 8000, 440_000);
    let out = call(&large, json!({"allow_large": true}), 150_000);
    assert_eq!(numbered(&out).len(), 8000);
    assert!(!text(&out).contains("PARTIAL") && out.error_kind.is_none());
    for (space, tokens, ok) in [
        (40_000, 40_000, true),
        (40_000, 30_000, true),
        (40_000, 40_001, false),
    ] {
        let range = w.join(format!("range{tokens}.txt"));
        lines_with_result(&range, 2000, tokens * 4);
        let out = call(
            &range,
            json!({"offset": 1, "limit": 2000, "allow_large": true}),
            space,
        );
        if ok {
            assert_eq!(numbered(&out).len(), 2000, "{tokens}");
        } else {
            let t = text(&out);
            assert!(t.contains("40001") && t.contains("40000"), "{t}");
        }
    }
}

#[test]
fn read_limits_the_estimate_counts_utf8_bytes_ts_04501() {
    let w = workdir();
    let cjk = w.join("cjk.txt");
    let text_: String = (0..400)
        .map(|_| format!("{}\n", "漢".repeat(100)))
        .collect();
    std::fs::write(&cjk, text_).unwrap();
    let out = call(&cjk, json!({"offset": 1, "limit": 400}), ANY);
    let t = text(&out);
    let n: u64 = t
        .split("about ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap();
    assert!(n >= 30_000, "{t}");
}

#[test]
fn read_limits_allow_large_above_the_remaining_space_ts_04503_ts_04505() {
    let w = workdir();
    let mid = w.join("mid.txt");
    lines_with_result(&mid, 3000, 128_000);
    let out = call(&mid, json!({"allow_large": true}), 20_000);
    assert_eq!(out.error_kind, Some(ToolErrorKind::TooLarge));
    let t = text(&out);
    assert!(
        t.contains("32000")
            && t.contains("20000")
            && t.contains("offset and limit")
            && !t.contains("\tx")
            && !t.contains("PARTIAL"),
        "{t}"
    );
    let dump = w.join("dump.txt");
    lines_with_size(&dump, 20_000, 1_048_576);
    let out = call(&dump, json!({"allow_large": true}), 5_000);
    let t = text(&out);
    let n: u64 = t
        .split("about ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap();
    assert!(
        n > 262_144 && t.contains("5000") && !t.contains("\tx"),
        "{t}"
    );
}
