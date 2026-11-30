//! Settings sources and their files (C001-IF-010 §2, §8; C001-REQ-0801 to C001-REQ-0807;
//! C001-T-032).
//!
//! | Source | Files, in layer order (highest first) |
//! |---|---|
//! | `local` | the saved-permission file of the primary working directory, then `<cwd>/.claude/settings.local.json` |
//! | `project` | `<cwd>/.claude/settings.json` |
//! | `user` | `<storage dir>/settings.json` |
//!
//! No source, no file (C001-REQ-0802). The project files are read from the primary working
//! directory only, never from its parents (C001-REQ-0804, C001-REQ-0805). Claude Code's own
//! user-level and managed-policy files (`~/.claude/`, `~/.claude.json`) are never named here, so
//! they are never read (C001-REQ-0807), and nothing here writes (C001-REQ-0819).

use std::path::{Path, PathBuf};

use crate::permission::rules::Layer;

/// A settings source of the settings-sources option (C001-REQ-0801).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    /// The user settings file in the storage directory.
    User,
    /// `.claude/settings.json` of the primary working directory.
    Project,
    /// `.claude/settings.local.json` and the saved-permission file.
    Local,
}

/// One settings file of a selected source and the layer it fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// The layer (C001-IF-011 §10).
    pub layer: Layer,
    /// The file.
    pub path: PathBuf,
}

/// The files of `sources`, highest layer first: saved permissions, local, project, user.
/// `saved_permissions` is the saved-permission file of the primary working directory, `None`
/// when its project directory does not exist yet (an empty layer, C001-REQ-0809).
#[must_use]
pub fn files(
    sources: &[Source],
    storage_dir: &Path,
    cwd: &Path,
    saved_permissions: Option<PathBuf>,
) -> Vec<SourceFile> {
    let mut out = Vec::new();
    if sources.contains(&Source::Local) {
        if let Some(path) = saved_permissions {
            out.push(SourceFile {
                layer: Layer::SavedPermissions,
                path,
            });
        }
        out.push(SourceFile {
            layer: Layer::LocalSettings,
            path: cwd.join(".claude").join("settings.local.json"),
        });
    }
    if sources.contains(&Source::Project) {
        out.push(SourceFile {
            layer: Layer::ProjectSettings,
            path: cwd.join(".claude").join("settings.json"),
        });
    }
    if sources.contains(&Source::User) {
        out.push(SourceFile {
            layer: Layer::UserSettings,
            path: storage_dir.join("settings.json"),
        });
    }
    out
}
