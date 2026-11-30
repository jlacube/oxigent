//! C001-TC-006: HTML-to-Markdown converter gate (C001-T-005, C001-ADR-005).
//!
//! Covers C001-TS-0618 (an HTML page is converted), C001-TS-0619 (Markdown passes unchanged), the
//! fixture pages, and the robustness gate: 100 000 nested elements and a 10 MiB page convert
//! without an abort, each on a thread with the default stack size, within 10 s.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use oxigent_tools::web_fetch::markdown::{html_to_markdown, page_text};

/// Time bound of the gate (C001-T-005 step 2) for the shipped (release) build. CI runs this test
/// file with `--release` on Linux, macOS and Windows (`ci.yml`, job `test`).
const RELEASE_BOUND: Duration = Duration::from_secs(10);

/// In debug and coverage builds every hostile input still runs on a default-size stack, so an
/// abort is caught there too; unoptimised code is about ten times slower, so the timing bound is
/// asserted only in the release run and debug builds keep a watchdog against hangs.
const BOUND: Duration = if cfg!(debug_assertions) {
    Duration::from_secs(60)
} else {
    RELEASE_BOUND
};

/// Converts `html` on a new thread with the default stack size (2 MiB, as for
/// `tokio::task::spawn_blocking`) and fails the test if it does not finish within `BOUND`.
fn convert_bounded(html: String) -> (String, Duration) {
    let (tx, rx) = mpsc::channel();
    let started = Instant::now();
    let worker = thread::Builder::new()
        .name("converter".into())
        .spawn(move || {
            let out = html_to_markdown(&html);
            // The receiver may be gone after a timeout; nothing to do then.
            let _ = tx.send(out);
        })
        .expect("spawn converter thread");
    let out = rx
        .recv_timeout(BOUND)
        .unwrap_or_else(|e| panic!("conversion did not finish within {BOUND:?}: {e}"));
    let elapsed = started.elapsed();
    worker.join().expect("converter thread panicked");
    (out, elapsed)
}

fn normalise(s: &str) -> String {
    s.replace("\r\n", "\n")
}

fn assert_no_raw_tags(out: &str, name: &str) {
    for tag in [
        "<p>", "</p>", "<h1>", "<div", "<ul>", "<li>", "<table", "<a ", "<code>", "<pre>",
        "<script", "<style", "<br",
    ] {
        assert!(
            !out.contains(tag),
            "{name}: raw tag {tag} in output:\n{out}"
        );
    }
}

#[test]
fn ts_0618_html_page_is_converted() {
    let body = "<h1>Install</h1><p>Run <code>cargo add oxigent</code></p>";
    for media_type in ["text/html", "text/html; charset=utf-8"] {
        let out = page_text(media_type, body);
        assert!(out.contains("# Install"), "{media_type}: {out}");
        assert!(out.contains("`cargo add oxigent`"), "{media_type}: {out}");
        assert!(!out.contains("<h1>"), "{media_type}: {out}");
    }
}

#[test]
fn ts_0619_markdown_is_passed_unchanged() {
    let body = "# Title\n\n<b>kept</b>\n";
    assert_eq!(page_text("text/markdown", body), body);
    assert_eq!(page_text("text/plain; charset=utf-8", body), body);
}

#[test]
fn fixtures_match_golden_markdown() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/markdown");
    let mut checked = 0;
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .expect("fixture directory")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "html"))
        .collect();
    entries.sort();
    for html_path in entries {
        let name = html_path
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let html = normalise(&std::fs::read_to_string(&html_path).expect("read html"));
        let golden = normalise(
            &std::fs::read_to_string(html_path.with_extension("md")).expect("read golden"),
        );
        let (out, _) = convert_bounded(html);
        assert_eq!(out, golden, "fixture {name}");
        assert_no_raw_tags(&out, &name);
        checked += 1;
    }
    assert!(checked >= 8, "only {checked} fixtures found");
}

#[test]
fn gate_100_000_nested_elements() {
    const DEPTH: usize = 100_000;
    let html = format!(
        "{}deep text{}",
        "<div>".repeat(DEPTH),
        "</div>".repeat(DEPTH)
    );
    let (out, elapsed) = convert_bounded(html);
    assert_eq!(out, "deep text\n");
    eprintln!("100 000 nested div: {elapsed:?}");
}

#[test]
fn gate_100_000_nested_list_items() {
    const DEPTH: usize = 100_000;
    let html = format!(
        "{}leaf{}",
        "<ul><li>".repeat(DEPTH),
        "</li></ul>".repeat(DEPTH)
    );
    let (out, elapsed) = convert_bounded(html);
    assert!(out.contains("leaf"), "leaf text kept");
    // Indentation is capped, so the output stays proportional to the input.
    assert!(out.len() < 4 * 1024 * 1024, "output of {} bytes", out.len());
    eprintln!("100 000 nested ul/li: {elapsed:?}, {} bytes", out.len());
}

#[test]
fn gate_10_mib_page() {
    const SIZE: usize = 10 * 1024 * 1024;
    let unit = "<p>Lorem ipsum <a href=\"https://example.com/a?b=c&amp;d=e\">dolor</a> \
                <b>sit</b> amet &amp; <code>consectetur</code></p>\n";
    let mut html = String::with_capacity(SIZE + unit.len() + 64);
    html.push_str("<html><body>");
    while html.len() < SIZE {
        html.push_str(unit);
    }
    html.push_str("</body></html>");
    let input_len = html.len();
    let (out, elapsed) = convert_bounded(html);
    assert!(out.starts_with(
        "Lorem ipsum [dolor](https://example.com/a?b=c&d=e) **sit** amet & `consectetur`\n"
    ));
    assert_no_raw_tags(&out, "10 MiB page");
    eprintln!(
        "10 MiB page ({input_len} bytes): {elapsed:?}, {} bytes out",
        out.len()
    );
}
