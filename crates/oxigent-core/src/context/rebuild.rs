//! What a completed compaction adds back (C001-REQ-1006 to C001-REQ-1009; C001-T-075): the
//! session rebuilds its system prompt from its configuration, reads its project context again
//! from disk, forgets the subdirectory context it loaded so that a later file use loads it again,
//! and adds the recently used files to the summary message. This module renders the files.

use std::path::Path;

use serde_json::{Value, json};

use super::recent_files::{MAX_BYTES, RecentFiles, Reinjected, current};

/// The text block of one recently used file, or `None` when it is gone.
#[must_use]
pub fn file_block(path: &Path) -> Option<Value> {
    let text = match current(path)? {
        Reinjected::Content(content) => format!(
            "<recent-file path=\"{}\">\n{}\n</recent-file>",
            path.display(),
            content.trim_end_matches('\n')
        ),
        Reinjected::PathOnly => format!(
            "<recent-file path=\"{}\">\nThe file is larger than {MAX_BYTES} bytes; read it again \
             when you need its content.\n</recent-file>",
            path.display()
        ),
    };
    Some(json!({"type": "text", "text": text}))
}

/// The text blocks of the most recently used files, least recent first (C001-REQ-1008).
#[must_use]
pub fn recent_file_blocks(recent: &RecentFiles) -> Vec<Value> {
    recent
        .latest()
        .iter()
        .filter_map(|p| file_block(p))
        .collect()
}
