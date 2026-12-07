//! `--list-sessions` (C001-T-142; C001-IF-004 "Session list" items 2 to 6, "Signals", "Exit
//! codes"; C001-IF-016).
//!
//! The listing builds `Options` with the `cwd` option (the `-C` value when given) and the CLI's
//! diagnostics sink, and calls `oxigent::list_sessions`, which opens no session, sends no model
//! request, needs no credential, reads no settings file, takes no lock and writes no file. One
//! line per session goes to standard output, flushed after each line: the `text` line, or one
//! C001-IF-016 object in `json` and `jsonl`. An SDK error is `error: <Display text> (<code>)` with
//! exit code 3 and nothing on standard output. Ctrl+C ends a listing with `error: interrupted`
//! (ERR-CLI-007) and exit 130, a termination signal with exit 143; no session line is written.
//!
//! The call is injected (C001-TS-1371 replaces it with a double); the binary passes
//! `oxigent::list_sessions`.

use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use oxigent::{Error, Options, SessionSummary};

use crate::args::OutputFormat;
use crate::escape::{StderrText, escape};
use crate::exit::{INTERRUPTED, SDK_ERROR, SUCCESS, TERMINATED, sdk_error};
use crate::signals::{Signal, SignalSource};

/// The prompt start is cut after this many characters (Unicode scalar values).
const CUT: usize = 50;

/// The options of a listing: the `cwd` option when `-C` is given (else the current directory,
/// captured at `build()`) and the diagnostics sink that writes `warning: <message>`.
pub(crate) fn options(cwd: Option<&std::path::Path>) -> Result<Options, Error> {
    let builder =
        Options::builder().diagnostics(crate::diagnostics::Diagnostics::new(std::io::stderr()));
    match cwd {
        Some(dir) => builder.cwd(dir),
        None => builder,
    }
    .build()
}

/// Steps 1 and 2 of the prompt start (C001-IF-004 "Session list" item 5): white space trimmed at
/// both ends and each inner run replaced by one space (`char::is_whitespace`), then cut to its
/// first 50 characters, followed by `...` when it was longer. Not escaped.
pub(crate) fn prompt_start(prompt: &str) -> String {
    let folded = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = folded.chars();
    let cut: String = chars.by_ref().take(CUT).collect();
    if chars.next().is_some() {
        format!("{cut}...")
    } else {
        cut
    }
}

/// The modification time in UTC, cut to whole seconds: `YYYY-MM-DDTHH:MM:SSZ`.
pub(crate) fn utc_seconds(time: SystemTime) -> String {
    let secs = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (hour, minute, second) = (rest / 3600, rest % 3600 / 60, rest % 60);
    // The civil date of a day count (Howard Hinnant's algorithm), days from 1970-01-01.
    let z = i64::try_from(days).unwrap_or(i64::MAX) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// The line of one session in `format`, with its line feed.
pub(crate) fn line(
    format: OutputFormat,
    session_id: &str,
    modified: &str,
    turns: u64,
    first_prompt: &str,
) -> String {
    let start = prompt_start(first_prompt);
    match format {
        OutputFormat::Text => {
            let turns = if turns == 1 {
                "1 turn".to_owned()
            } else {
                format!("{turns} turns")
            };
            if start.is_empty() {
                format!("{session_id}  {modified}  {turns}\n")
            } else {
                format!("{session_id}  {modified}  {turns}  {}\n", escape(&start))
            }
        }
        OutputFormat::Json | OutputFormat::Jsonl => {
            let record = serde_json::json!({
                "session_id": session_id,
                "modified": modified,
                "turns": turns,
                "first_prompt": start,
            });
            format!("{record}\n")
        }
    }
}

/// Writes the listing of `entries` to `out`, one line per entry, flushed after each.
fn write_entries(format: OutputFormat, entries: &[SessionSummary], out: &mut impl Write) {
    for entry in entries {
        let text = line(
            format,
            &entry.session_id.to_string(),
            &utc_seconds(entry.modified),
            entry.turns,
            &entry.first_prompt,
        );
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    }
}

/// The listing: `options` built by [`options`], `list` the call of `oxigent::list_sessions`,
/// `signals` the app's signal source. Returns the exit code.
pub(crate) async fn listing(
    options: Result<Options, Error>,
    format: OutputFormat,
    list: impl AsyncFnOnce(&Options) -> Result<Vec<SessionSummary>, Error>,
    signals: &mut impl SignalSource,
    out: &mut impl Write,
    err: &mut impl Write,
) -> u8 {
    let options = match options {
        Ok(options) => options,
        Err(error) => {
            crate::write_err_to(err, &sdk_error(&error));
            return SDK_ERROR;
        }
    };
    tokio::select! {
        biased;
        signal = signals.next() => match signal {
            Signal::Interrupt => {
                crate::write_err_to(err, &StderrText::fixed("error: interrupted\n"));
                INTERRUPTED
            }
            Signal::Termination => TERMINATED,
        },
        result = list(&options) => match result {
            Ok(entries) => {
                write_entries(format, &entries, out);
                SUCCESS
            }
            Err(error) => {
                crate::write_err_to(err, &sdk_error(&error));
                SDK_ERROR
            }
        },
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

    use std::time::Duration;

    use super::*;

    /// A signal source with no signal.
    struct NoSignal;

    impl SignalSource for NoSignal {
        async fn next(&mut self) -> Signal {
            std::future::pending().await
        }
    }

    /// A signal source that delivers `signal` at once.
    struct Now(Signal);

    impl SignalSource for Now {
        async fn next(&mut self) -> Signal {
            self.0
        }
    }

    fn options_in_temp() -> Options {
        Options::builder()
            .cwd(std::env::temp_dir())
            .build()
            .unwrap()
    }

    /// The listing with `list`, `signals` and `options`; returns (code, stdout, stderr).
    fn run_listing(
        options: Result<Options, Error>,
        list: impl AsyncFnOnce(&Options) -> Result<Vec<SessionSummary>, Error>,
        signals: &mut impl SignalSource,
    ) -> (u8, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(listing(
                options,
                OutputFormat::Text,
                list,
                signals,
                &mut out,
                &mut err,
            ));
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    // C001-TS-1371: an unresolvable storage directory ends the listing with ERR-STO-001.
    #[test]
    fn listing_ts_1371() {
        let double = async |_: &Options| -> Result<Vec<SessionSummary>, Error> {
            Err(Error::Storage {
                path: "~/.oxigent".into(),
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "no home directory"),
            })
        };
        let (code, out, err) = run_listing(Ok(options_in_temp()), double, &mut NoSignal);
        assert_eq!(
            err,
            "error: cannot use ~/.oxigent: no home directory (ERR-STO-001)\n"
        );
        assert_eq!(out, "");
        assert_eq!(code, 3);
    }

    #[test]
    fn listing_a_build_error_is_an_sdk_error_with_nothing_on_standard_output() {
        let never = async |_: &Options| -> Result<Vec<SessionSummary>, Error> {
            panic!("no call after a build error")
        };
        let gone = Options::builder()
            .cwd(std::env::temp_dir().join("oxigent-gone-for-listing-test"))
            .build();
        let (code, out, err) = run_listing(gone, never, &mut NoSignal);
        assert_eq!(code, 3);
        assert_eq!(out, "");
        assert!(
            err.starts_with("error: cwd: ") && err.ends_with("(ERR-CFG-004)\n"),
            "{err}"
        );
    }

    #[test]
    fn listing_ctrl_c_ends_with_error_interrupted_and_130() {
        let slow = async |_: &Options| -> Result<Vec<SessionSummary>, Error> {
            tokio::time::sleep(Duration::from_secs(30)).await;
            Ok(Vec::new())
        };
        let (code, out, err) =
            run_listing(Ok(options_in_temp()), slow, &mut Now(Signal::Interrupt));
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (130, "", "error: interrupted\n")
        );
    }

    #[test]
    fn listing_termination_ends_with_143_and_no_line() {
        let slow = async |_: &Options| -> Result<Vec<SessionSummary>, Error> {
            tokio::time::sleep(Duration::from_secs(30)).await;
            Ok(Vec::new())
        };
        let (code, out, err) =
            run_listing(Ok(options_in_temp()), slow, &mut Now(Signal::Termination));
        assert_eq!((code, out.as_str(), err.as_str()), (143, "", ""));
    }

    #[test]
    fn listing_an_empty_list_writes_nothing_and_exits_0() {
        let empty = async |_: &Options| -> Result<Vec<SessionSummary>, Error> { Ok(Vec::new()) };
        assert_eq!(
            run_listing(Ok(options_in_temp()), empty, &mut NoSignal),
            (0, String::new(), String::new())
        );
    }

    #[test]
    fn prompt_start_folds_white_space_then_cuts_by_scalar_values() {
        assert_eq!(prompt_start("fix   the\tbuild\nnow"), "fix the build now");
        assert_eq!(prompt_start("  \thello\r\nworld\n "), "hello world");
        assert_eq!(
            prompt_start(&format!("   {}", "a".repeat(50))),
            "a".repeat(50)
        );
        assert_eq!(
            prompt_start(&"a".repeat(51)),
            format!("{}...", "a".repeat(50))
        );
        assert_eq!(
            prompt_start(&"é".repeat(51)),
            format!("{}...", "é".repeat(50))
        );
        assert_eq!(prompt_start(" \t\n"), "");
        assert_eq!(prompt_start(""), "");
    }

    #[test]
    fn text_line_escapes_after_the_cut_and_drops_an_empty_start() {
        let at_cut = format!("{}\u{1b}xyz", "a".repeat(49));
        assert_eq!(
            line(OutputFormat::Text, "id", "T", 1, &at_cut),
            format!("id  T  1 turn  {}\\u{{1b}}...\n", "a".repeat(49))
        );
        assert_eq!(
            line(OutputFormat::Text, "id", "T", 0, ""),
            "id  T  0 turns\n"
        );
        assert_eq!(
            line(OutputFormat::Text, "id", "T", 2, "x"),
            "id  T  2 turns  x\n"
        );
    }

    #[test]
    fn json_line_holds_the_cut_start_unescaped_and_json_escapes_controls() {
        let text = line(OutputFormat::Jsonl, "id", "T", 1, "say\u{1b}hi");
        assert!(
            text.ends_with('\n') && !text.trim_end().contains('\n'),
            "{text}"
        );
        assert!(
            text.contains("say\\u001bhi") && !text.contains('\u{1b}'),
            "{text}"
        );
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"session_id": "id", "modified": "T", "turns": 1, "first_prompt": "say\u{1b}hi"})
        );
    }

    #[test]
    fn utc_seconds_cuts_to_whole_seconds() {
        let at = UNIX_EPOCH + Duration::from_millis(1_796_109_345_900); // 2026-12-01T07:15:45.900Z
        assert_eq!(utc_seconds(at), "2026-12-01T07:15:45Z");
        assert_eq!(utc_seconds(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        assert_eq!(
            utc_seconds(UNIX_EPOCH + Duration::from_secs(951_782_400)),
            "2000-02-29T00:00:00Z"
        );
    }
}
