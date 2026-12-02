//! Result spilling and image saving (C001-T-054; C001-REQ-0309, C001-REQ-0321; C001-IF-012 §2).
//!
//! - **Oversized text**: a text block of a tool result from a custom tool or a built-in tool other
//!   than Read and Bash with more than [`LIMIT`] characters (Unicode scalar values) is saved whole
//!   to a spill file; the model receives its first [`PREVIEW`] characters followed by
//!   `\n… [output truncated; full output saved to <path>]`.
//! - **Images** of another media type than PNG, JPEG, GIF or WebP are saved, decoded, as a spill
//!   file whose extension comes from the media type's subtype (`.bin` when it is not plain
//!   letters and digits), and replaced by the text `Image saved to <path>`.

use oxigent_protocol::{ToolResultBlock, ToolResultContent};

use crate::store::spill::SpillDir;

/// The largest result text sent whole, in characters.
pub const LIMIT: usize = 50_000;

/// The characters of a spilled text the model receives.
pub const PREVIEW: usize = 2_000;

/// The image media types the Messages API takes.
pub const SUPPORTED_IMAGES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/// Applies the rules to the result `block` of `tool`.
pub fn apply(block: &mut ToolResultBlock, tool: &str, spill: &SpillDir) {
    let id = block.tool_use_id.clone();
    let mut images = 0;
    for content in &mut block.content {
        match content {
            ToolResultContent::Text { text } if tool != "Read" && tool != "Bash" => {
                if text.chars().count() > LIMIT {
                    *text = spill_text(text, &format!("{id}.txt"), spill);
                }
            }
            ToolResultContent::Image { source }
                if !SUPPORTED_IMAGES.contains(&source.media_type.as_str()) =>
            {
                images += 1;
                let ext = extension(&source.media_type);
                let name = format!("{id}-image-{images}.{ext}");
                let text = match decode_base64(&source.data)
                    .ok_or_else(|| "the image data is not base64".to_owned())
                    .and_then(|bytes| spill.write(&name, &bytes).map_err(|e| e.to_string()))
                {
                    Ok(path) => format!("Image saved to {}", path.display()),
                    Err(e) => format!("The image could not be saved: {e}"),
                };
                *content = ToolResultContent::Text { text };
            }
            _ => {}
        }
    }
}

/// The preview of `text` with the pointer to its spill file `name`.
#[must_use]
pub fn spill_text(text: &str, name: &str, spill: &SpillDir) -> String {
    let preview: String = text.chars().take(PREVIEW).collect();
    match spill.write(name, text.as_bytes()) {
        Ok(path) => format!(
            "{preview}\n… [output truncated; full output saved to {}]",
            path.display()
        ),
        Err(e) => {
            format!("{preview}\n… [output truncated; the spill file could not be written: {e}]")
        }
    }
}

/// The file extension of an image media type: its subtype when it is plain ASCII letters and
/// digits, else `bin`; `svg+xml` gives `svg`.
#[must_use]
pub fn extension(media_type: &str) -> String {
    let subtype = media_type.split_once('/').map_or("", |(_, s)| s);
    let subtype = subtype.split('+').next().unwrap_or_default();
    if !subtype.is_empty()
        && subtype.len() <= 16
        && subtype.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        subtype.to_ascii_lowercase()
    } else {
        "bin".to_owned()
    }
}

/// Standard base64 (padding optional, whitespace ignored); `None` for another character.
#[must_use]
pub fn decode_base64(data: &str) -> Option<Vec<u8>> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => u32::from(c - b'A'),
            b'a'..=b'z' => u32::from(c - b'a') + 26,
            b'0'..=b'9' => u32::from(c - b'0') + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    };
    let mut out = Vec::with_capacity(data.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in data.bytes() {
        if c.is_ascii_whitespace() {
            continue;
        }
        if c == b'=' {
            break;
        }
        acc = (acc << 6) | value(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((acc >> bits) & 0xff).ok()?);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spill_base64_decodes_the_standard_alphabet() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("aGVsbG8").unwrap(), b"hello");
        assert_eq!(decode_base64("AAEC/w==").unwrap(), [0, 1, 2, 255]);
        assert!(decode_base64("a!b").is_none());
    }

    #[test]
    fn spill_extensions_never_leave_the_directory() {
        assert_eq!(extension("image/bmp"), "bmp");
        assert_eq!(extension("image/svg+xml"), "svg");
        assert_eq!(extension("image/../../../evil"), "bin");
        assert_eq!(extension("image/"), "bin");
    }
}
