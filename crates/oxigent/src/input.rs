//! User messages (C001-IF-001 §2, C001-REQ-0115, C001-REQ-0153).

use oxigent_protocol::MessageId;
use serde_json::{Value, json};

use crate::error::{Error, InvalidInputKind};

/// The media type of an image block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImageMediaType {
    /// `image/png`.
    Png,
    /// `image/jpeg`.
    Jpeg,
    /// `image/gif`.
    Gif,
    /// `image/webp`.
    Webp,
}

impl ImageMediaType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
        }
    }
}

#[derive(Clone, Debug)]
enum Block {
    Text(String),
    Image {
        media_type: ImageMediaType,
        data: String,
    },
}

/// A user message: text and base64 images (C001-REQ-0115). Image data is checked when the message
/// is given to `query()` or `Client::send`: it must be non-empty, standard base64 alphabet with
/// `=` padding and no white space (RFC 4648 §4), else `Error::InvalidInput` (C001-REQ-0153).
///
/// # Examples
///
/// ```
/// use oxigent::{ImageMediaType, UserInput};
///
/// let input = UserInput::text("What is in this picture?").with_image(ImageMediaType::Png, "iVBORw0KGgo=");
/// let same_id = input.id();
/// assert_eq!(input.id(), same_id);
/// let from_str: UserInput = "Hello".into();
/// # let _ = from_str;
/// ```
#[derive(Clone, Debug)]
pub struct UserInput {
    id: MessageId,
    blocks: Vec<Block>,
}

impl UserInput {
    /// A message with one text block.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            id: MessageId::new_random(),
            blocks: vec![Block::Text(text.into())],
        }
    }

    /// Appends a text block.
    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.blocks.push(Block::Text(text.into()));
        self
    }

    /// Appends a base64 image block.
    #[must_use]
    pub fn with_image(
        mut self,
        media_type: ImageMediaType,
        base64_data: impl Into<String>,
    ) -> Self {
        self.blocks.push(Block::Image {
            media_type,
            data: base64_data.into(),
        });
        self
    }

    /// Replaces the message ID assigned at creation (a test seam for scenarios that name the ID,
    /// C001-TS-01027). Not part of the stable API.
    #[doc(hidden)]
    #[must_use]
    pub fn with_id(mut self, id: MessageId) -> Self {
        self.id = id;
        self
    }

    /// The message ID, assigned at creation; listed in `ResultMessage::user_message_uuids`.
    #[must_use]
    pub fn id(&self) -> MessageId {
        self.id
    }

    /// The Messages API content blocks, after checking every image (C001-REQ-0153).
    pub(crate) fn content(&self) -> Result<Vec<Value>, Error> {
        self.blocks
            .iter()
            .enumerate()
            .map(|(block, b)| match b {
                Block::Text(text) => Ok(json!({"type": "text", "text": text})),
                Block::Image { media_type, data } => {
                    let kind = if data.is_empty() {
                        Some(InvalidInputKind::EmptyImageData { block })
                    } else if !is_standard_base64(data) {
                        Some(InvalidInputKind::InvalidImageBase64 { block })
                    } else {
                        None
                    };
                    match kind {
                        Some(kind) => Err(Error::InvalidInput {
                            message_id: self.id,
                            kind,
                        }),
                        None => Ok(json!({"type": "image", "source": {
                            "type": "base64", "media_type": media_type.as_str(), "data": data}})),
                    }
                }
            })
            .collect()
    }
}

impl From<&str> for UserInput {
    fn from(s: &str) -> Self {
        Self::text(s)
    }
}

impl From<String> for UserInput {
    fn from(s: String) -> Self {
        Self::text(s)
    }
}

/// RFC 4648 §4: standard alphabet, `=` padding to a multiple of 4, no white space.
fn is_standard_base64(data: &str) -> bool {
    let bytes = data.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return false;
    }
    let padding = bytes.iter().rev().take_while(|b| **b == b'=').count();
    if padding > 2 {
        return false;
    }
    bytes[..bytes.len() - padding]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'+' || *b == b'/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_base64_rule() {
        for ok in ["iVBORw0KGgo=", "QUJD", "QQ==", "a+b/"] {
            assert!(is_standard_base64(ok), "{ok}");
        }
        for bad in ["QUJ", "QU JD", "QUJD\n", "Q===", "QU=D", "a-b_"] {
            assert!(!is_standard_base64(bad), "{bad}");
        }
    }

    #[test]
    fn input_invalid_images_name_their_block() {
        let empty = UserInput::text("x").with_image(ImageMediaType::Png, "");
        assert!(matches!(
            empty.content(),
            Err(Error::InvalidInput {
                kind: InvalidInputKind::EmptyImageData { block: 1 },
                ..
            })
        ));
        let bad = UserInput::text("x").with_image(ImageMediaType::Gif, "not base64!");
        assert!(matches!(
            bad.content(),
            Err(Error::InvalidInput {
                kind: InvalidInputKind::InvalidImageBase64 { block: 1 },
                ..
            })
        ));
        let good = UserInput::text("x")
            .with_image(ImageMediaType::Webp, "QUJD")
            .content()
            .expect("valid");
        assert_eq!(good[1]["source"]["media_type"], "image/webp");
    }
}
