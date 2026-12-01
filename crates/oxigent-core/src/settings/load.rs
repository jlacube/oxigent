//! Loading the settings layers (C001-REQ-0809; C001-T-032).
//!
//! Each file of a selected source is opened read-only and read whole. A missing file is an empty
//! layer, without a warning (C001-REQ-0809). A file that is not valid JSON is kept as such for
//! the validation of C001-T-033, which skips it with a warning (C001-REQ-0818). The loader never
//! creates, modifies or deletes a file (C001-REQ-0819).

use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::sources::SourceFile;
use crate::permission::rules::Layer;

/// The content of one settings file.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// The file does not exist: an empty layer.
    Missing,
    /// The file's JSON, as read.
    Json(Value),
    /// The file exists but is not valid JSON, or cannot be read; the reason.
    Invalid(String),
}

/// One loaded layer.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// The layer.
    pub layer: Layer,
    /// The file.
    pub path: PathBuf,
    /// What it holds.
    pub content: Content,
}

/// Reads `files` (blocking; the facade runs the whole query start on a blocking thread).
#[must_use]
pub fn load_blocking(files: &[SourceFile]) -> Vec<Loaded> {
    files
        .iter()
        .map(|file| Loaded {
            layer: file.layer,
            path: file.path.clone(),
            content: read(&file.path),
        })
        .collect()
}

/// Reads `files` on a blocking thread.
pub async fn load(files: Vec<SourceFile>) -> Vec<Loaded> {
    tokio::task::spawn_blocking(move || load_blocking(&files))
        .await
        .unwrap_or_default()
}

fn read(path: &Path) -> Content {
    // Read-only open: never creates the file (C001-REQ-0819).
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Content::Missing,
        Err(e) => return Content::Invalid(e.to_string()),
    };
    let mut text = String::new();
    if let Err(e) = file.read_to_string(&mut text) {
        return Content::Invalid(e.to_string());
    }
    match serde_json::from_str(&text) {
        Ok(value) => Content::Json(value),
        Err(e) => Content::Invalid(e.to_string()),
    }
}
