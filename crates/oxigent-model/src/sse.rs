//! Own server-sent events parser (C001-ADR-001 point 5, C001-IF-014 §5).
//!
//! Turns the response byte stream into events following the WHATWG event-stream rules: lines end
//! in LF, CR LF or CR; a line starting with `:` is a comment; `event` sets the type, `data` lines
//! are joined with LF; one leading space after the colon is removed; a blank line dispatches; an
//! event with no data is dropped; an incomplete event at the end of the stream is dropped. Event
//! types the parser does not know pass through unchanged (C001-REQ-0120, C001-REQ-0123). It never
//! panics, whatever the bytes (C001-NFR-009).

use serde_json::Value;

use crate::seam::{ModelFailure, RawEvent};

/// One dispatched event: its type (`message` when no `event` field was given) and its data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    /// The event type.
    pub event: String,
    /// The data lines joined with LF.
    pub data: String,
}

impl SseEvent {
    /// The event as a raw event of the model-client seam: its data parsed as JSON.
    ///
    /// # Errors
    ///
    /// [`ModelFailure::Unparseable`] when the data is not JSON.
    pub fn into_raw(self) -> Result<RawEvent, ModelFailure> {
        match serde_json::from_str::<Value>(&self.data) {
            Ok(data) => Ok(RawEvent::new(self.event, data)),
            Err(e) => Err(ModelFailure::Unparseable {
                message: format!("event {:?}: data is not JSON: {e}", self.event),
            }),
        }
    }
}

/// An incremental parser: feed it chunks as they arrive.
///
/// # Examples
///
/// ```
/// use oxigent_model::sse::SseParser;
///
/// let mut parser = SseParser::new();
/// assert!(parser.push(b"event: ping\nda").is_empty());
/// let events = parser.push(b"ta: {\"type\":\"ping\"}\n\n");
/// assert_eq!(events[0].event, "ping");
/// assert_eq!(events[0].data, "{\"type\":\"ping\"}");
/// ```
#[derive(Debug, Default)]
pub struct SseParser {
    pending: Vec<u8>,
    event: Option<String>,
    data: Option<String>,
    started: bool,
    last_was_cr: bool,
}

impl SseParser {
    /// A parser at the start of a stream.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds the next chunk and returns the events it completes.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<SseEvent> {
        let mut events = Vec::new();
        for &byte in chunk {
            match byte {
                b'\n' if self.last_was_cr => {
                    // The LF of a CR LF pair: the line already ended at the CR.
                    self.last_was_cr = false;
                }
                b'\n' | b'\r' => {
                    self.last_was_cr = byte == b'\r';
                    let line = std::mem::take(&mut self.pending);
                    if let Some(event) = self.line(&line) {
                        events.push(event);
                    }
                }
                _ => {
                    self.last_was_cr = false;
                    self.pending.push(byte);
                }
            }
        }
        events
    }

    /// Ends the stream. An incomplete event (no blank line after it) is dropped, as the
    /// event-stream rules require; the return value says whether one was dropped.
    pub fn finish(&mut self) -> bool {
        let dropped = !self.pending.is_empty() || self.data.is_some() || self.event.is_some();
        *self = Self::default();
        dropped
    }

    fn line(&mut self, raw: &[u8]) -> Option<SseEvent> {
        let mut line = String::from_utf8_lossy(raw).into_owned();
        if !self.started {
            self.started = true;
            if let Some(rest) = line.strip_prefix('\u{feff}') {
                line = rest.to_owned();
            }
        }
        if line.is_empty() {
            let event = self.event.take();
            let data = self.data.take()?;
            return Some(SseEvent {
                event: event
                    .filter(|e| !e.is_empty())
                    .unwrap_or_else(|| "message".to_owned()),
                data,
            });
        }
        if line.starts_with(':') {
            return None;
        }
        let (field, value) = match line.split_once(':') {
            Some((field, value)) => (field, value.strip_prefix(' ').unwrap_or(value)),
            None => (line.as_str(), ""),
        };
        match field {
            "event" => self.event = Some(value.to_owned()),
            "data" => match &mut self.data {
                Some(data) => {
                    data.push('\n');
                    data.push_str(value);
                }
                None => self.data = Some(value.to_owned()),
            },
            // `id` and `retry` do not apply to a single response; other fields are ignored.
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_all(input: &[u8]) -> Vec<SseEvent> {
        let mut parser = SseParser::new();
        let events = parser.push(input);
        parser.finish();
        events
    }

    fn ev(event: &str, data: &str) -> SseEvent {
        SseEvent {
            event: event.to_owned(),
            data: data.to_owned(),
        }
    }

    const FIXTURES: [(&str, &str); 8] = [
        (
            "text",
            include_str!("../../oxigent-it/fixtures/sse/text.sse"),
        ),
        (
            "tool_use",
            include_str!("../../oxigent-it/fixtures/sse/tool_use.sse"),
        ),
        (
            "thinking",
            include_str!("../../oxigent-it/fixtures/sse/thinking.sse"),
        ),
        (
            "refusal",
            include_str!("../../oxigent-it/fixtures/sse/refusal.sse"),
        ),
        (
            "max_tokens",
            include_str!("../../oxigent-it/fixtures/sse/max_tokens.sse"),
        ),
        (
            "unknown_events",
            include_str!("../../oxigent-it/fixtures/sse/unknown_events.sse"),
        ),
        ("cut", include_str!("../../oxigent-it/fixtures/sse/cut.sse")),
        (
            "error_overloaded",
            include_str!("../../oxigent-it/fixtures/sse/error_overloaded.sse"),
        ),
    ];

    #[test]
    fn sse_parses_every_fixture_into_json_raw_events() {
        for (name, fixture) in FIXTURES {
            let events = parse_all(fixture.as_bytes());
            let expected = fixture.matches("\n\n").count();
            assert_eq!(events.len(), expected, "{name}");
            for event in events {
                let raw = event
                    .clone()
                    .into_raw()
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_eq!(raw.data["type"], raw.event.as_str(), "{name}");
            }
        }
    }

    #[test]
    fn sse_unknown_event_types_pass_through() {
        let fixture = FIXTURES[5].1;
        let events: Vec<String> = parse_all(fixture.as_bytes())
            .into_iter()
            .map(|e| e.event)
            .collect();
        assert!(events.contains(&"future_event".to_owned()));
        assert_eq!(events.first().map(String::as_str), Some("message_start"));
        assert_eq!(events.last().map(String::as_str), Some("message_stop"));
    }

    #[test]
    fn sse_chunk_boundaries_do_not_matter() {
        for (name, fixture) in FIXTURES {
            let whole = parse_all(fixture.as_bytes());
            let mut parser = SseParser::new();
            let mut bytewise = Vec::new();
            for byte in fixture.as_bytes() {
                bytewise.extend(parser.push(std::slice::from_ref(byte)));
            }
            assert_eq!(bytewise, whole, "{name}");
        }
    }

    #[test]
    fn sse_line_endings_comments_and_multi_line_data() {
        let input = b": comment\r\nevent: a\r\ndata: one\r\ndata:two\r\n\r\nevent: b\rdata:  spaced\r\rdata: x\n\n";
        assert_eq!(
            parse_all(input),
            [ev("a", "one\ntwo"), ev("b", " spaced"), ev("message", "x")]
        );
    }

    #[test]
    fn sse_field_rules() {
        // No colon: the whole line is the field name with an empty value.
        assert_eq!(parse_all(b"data\n\n"), [ev("message", "")]);
        // An event with no data is dropped; id and retry are ignored.
        assert!(parse_all(b"event: ping\nid: 7\nretry: 100\n\n").is_empty());
        // An empty event field gives the default type.
        assert_eq!(parse_all(b"event:\ndata: d\n\n"), [ev("message", "d")]);
        // A leading BOM is removed once.
        assert_eq!(
            parse_all("\u{feff}data: d\n\n".as_bytes()),
            [ev("message", "d")]
        );
    }

    #[test]
    fn sse_incomplete_event_at_the_end_is_dropped() {
        let mut parser = SseParser::new();
        assert!(parser.push(b"event: message_stop\ndata: {}").is_empty());
        assert!(parser.finish(), "an incomplete event was dropped");
        assert!(!parser.finish());
    }

    #[test]
    fn sse_invalid_utf8_and_non_json_data() {
        let events = parse_all(b"data: \xff\xfe\n\n");
        assert_eq!(events.len(), 1);
        assert!(events[0].data.contains('\u{fffd}'));
        let failure = ev("message_delta", "not json")
            .into_raw()
            .expect_err("not JSON");
        assert!(matches!(failure, ModelFailure::Unparseable { .. }));
    }
}
