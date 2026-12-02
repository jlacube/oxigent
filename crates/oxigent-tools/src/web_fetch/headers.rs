//! The response header checks of a WebFetch page request (C001-T-064, C001-T-123; C001-IF-012 §10
//! "Order of the checks on the response headers"; C001-REQ-0617, C001-REQ-0618, C001-REQ-0630,
//! C001-REQ-0635). They run on the head of the response, before any body byte is read, in the
//! order of the spec: the status, then the media type together with the content coding, then the
//! announced `Content-Length`.
//!
//! For a response refused for both its media type and its coding the spec names no winning text
//! (CR-42, open spec minor); the media type is checked first here, as C001-T-064 did.

use oxigent_protocol::ToolErrorKind;

use super::body::CAP;

/// Whether a media type (without parameters, lower case) is text (C001-REQ-0618).
#[must_use]
pub fn is_text(media_type: &str) -> bool {
    media_type.starts_with("text/")
        || matches!(
            media_type,
            "application/json" | "application/xml" | "application/xhtml+xml"
        )
        || media_type.ends_with("+json")
        || media_type.ends_with("+xml")
}

/// The media type of a `Content-Type` value: before the first `;`, trimmed, as written.
#[must_use]
pub fn media_type(content_type: &str) -> &str {
    content_type.split(';').next().unwrap_or_default().trim()
}

/// The text of the too-large error (ERR-TOOL-012).
#[must_use]
pub fn too_large() -> String {
    format!("Fetch failed: the page body exceeds the 10 MiB limit ({CAP} bytes).")
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

/// Checks the head of a response; the refusal's kind and text otherwise.
///
/// # Errors
///
/// `http_status` for a status of 400 or more; `unsupported_media_type` for a media type that is
/// not text or a content coding other than `identity`; `too_large` for a `Content-Length` above
/// the cap.
pub fn check(status: u16, headers: &[(String, String)]) -> Result<(), (ToolErrorKind, String)> {
    if status >= 400 {
        return Err((
            ToolErrorKind::HttpStatus,
            format!("Fetch failed with HTTP {status}."),
        ));
    }
    if let Some(value) = header(headers, "content-type") {
        let media = media_type(value);
        if !is_text(&media.to_ascii_lowercase()) {
            return Err((
                ToolErrorKind::UnsupportedMediaType,
                format!("Content type {media} is not supported."),
            ));
        }
    }
    if let Some(coding) = header(headers, "content-encoding").map(str::trim)
        && !coding.is_empty()
        && !coding.eq_ignore_ascii_case("identity")
    {
        return Err((
            ToolErrorKind::UnsupportedMediaType,
            format!("Content coding {coding} is not supported."),
        ));
    }
    if let Some(length) =
        header(headers, "content-length").and_then(|v| v.trim().parse::<u64>().ok())
        && length > CAP as u64
    {
        return Err((ToolErrorKind::TooLarge, too_large()));
    }
    Ok(())
}
