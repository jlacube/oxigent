//! The bounded body reader and the character decoding of a WebFetch page (C001-T-123;
//! C001-IF-012 §10 "Body cap" and "Character encoding"; C001-REQ-0630 to C001-REQ-0633).
//!
//! - **Cap:** the reader counts the body bytes as they arrive and stops at the first read that
//!   brings the count above 10 485 760 bytes; the body is discarded and the connection closed.
//! - **Decoding:** a UTF-8, UTF-16LE or UTF-16BE byte-order mark wins and is removed; otherwise the
//!   `charset` parameter of `Content-Type`, looked up with `Encoding::for_label`; no label, an
//!   unknown one or one of the `replacement` encoding decodes as UTF-8. Invalid sequences become
//!   U+FFFD. An HTML `<meta>` declaration is not read.

use encoding_rs::{Encoding, REPLACEMENT, UTF_8};
use http_body_util::BodyExt;

/// The most body bytes of a page (10 MiB).
pub const CAP: usize = 10_485_760;

/// Reads `body` up to the cap.
///
/// # Errors
///
/// `Err(None)` when the body exceeds the cap; `Err(Some(cause))` for a transport failure.
pub async fn read_capped<B>(mut body: B) -> Result<Vec<u8>, Option<String>>
where
    B: hyper::body::Body + Unpin,
    B::Data: AsRef<[u8]>,
    B::Error: std::fmt::Display,
{
    let mut out = Vec::new();
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|e| Some(e.to_string()))?;
        if let Some(data) = frame.data_ref() {
            let bytes = data.as_ref();
            if out.len() + bytes.len() > CAP {
                return Err(None);
            }
            out.extend_from_slice(bytes);
        }
    }
    Ok(out)
}

/// The `charset` parameter of a `Content-Type` value, without quotes.
fn charset(content_type: &str) -> Option<&str> {
    content_type.split(';').skip(1).find_map(|param| {
        let (name, value) = param.split_once('=')?;
        name.trim()
            .eq_ignore_ascii_case("charset")
            .then(|| value.trim().trim_matches('"').trim())
    })
}

/// Decodes `bytes` by byte-order mark, declared charset or UTF-8 (C001-IF-012 §10).
#[must_use]
pub fn decode(bytes: &[u8], content_type: Option<&str>) -> String {
    if let Some((encoding, bom)) = Encoding::for_bom(bytes) {
        return encoding
            .decode_without_bom_handling(&bytes[bom..])
            .0
            .into_owned();
    }
    let encoding = content_type
        .and_then(charset)
        .and_then(|label| Encoding::for_label(label.as_bytes()))
        .filter(|e| *e != REPLACEMENT)
        .unwrap_or(UTF_8);
    encoding.decode_without_bom_handling(bytes).0.into_owned()
}
