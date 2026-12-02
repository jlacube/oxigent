//! The versioned description texts of the built-in tools (C001-T-066; C001-IF-012 §1).
//!
//! One file per tool. Its first line is the version header `version: <n>`; the rest is the
//! description the model receives, written from scratch (C001-CON-07). A changed text gets a
//! new version, so an evaluation report can name the description each run used.

/// The description of one built-in tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Description {
    /// The tool's reference name.
    pub tool: &'static str,
    /// The version from the file's header.
    pub version: &'static str,
    /// The text sent to the model.
    pub text: &'static str,
}

/// The files, in the reference order of the built-in tools.
const FILES: [(&str, &str); 8] = [
    ("Read", include_str!("read.txt")),
    ("Write", include_str!("write.txt")),
    ("Edit", include_str!("edit.txt")),
    ("Glob", include_str!("glob.txt")),
    ("Grep", include_str!("grep.txt")),
    ("Bash", include_str!("bash.txt")),
    ("WebFetch", include_str!("web_fetch.txt")),
    ("WebSearch", include_str!("web_search.txt")),
];

fn parse(tool: &'static str, file: &'static str) -> Description {
    let (header, text) = file.split_once('\n').unwrap_or((file, ""));
    let version = header.strip_prefix("version:").unwrap_or_default().trim();
    let text = text.trim_end_matches(['\n', '\r']);
    Description {
        tool,
        version,
        text,
    }
}

/// Every built-in tool's description, in the reference order.
#[must_use]
pub fn all() -> Vec<Description> {
    FILES.iter().map(|(tool, file)| parse(tool, file)).collect()
}

/// The description of `tool`, if it is a built-in.
#[must_use]
pub fn get(tool: &str) -> Option<Description> {
    FILES
        .iter()
        .find(|(name, _)| *name == tool)
        .map(|(name, file)| parse(name, file))
}

/// The description text of built-in `tool`; empty for another name.
#[must_use]
pub fn text(tool: &str) -> &'static str {
    get(tool).map_or("", |d| d.text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_has_a_versioned_non_empty_description() {
        let all = all();
        assert_eq!(all.len(), 8);
        for d in all {
            assert!(!d.version.is_empty(), "{}", d.tool);
            assert!(
                !d.text.is_empty() && !d.text.starts_with("version"),
                "{}",
                d.tool
            );
        }
    }
}
