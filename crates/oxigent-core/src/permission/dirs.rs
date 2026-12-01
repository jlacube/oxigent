//! Working directories (C001-IF-011 §8; C001-REQ-0739 to C001-REQ-0746).
//!
//! The working directories are the primary working directory, the additional-directories option,
//! the applied `permissions.additionalDirectories` and the directories added by permission
//! updates, each held per layer (C001-IF-011 §10) in both forms: lexical and canonical. A path is
//! inside when, in the same form, it equals one of them or has it as an ancestor, compared under
//! the case rule. With two forms and, under an unknown case rule, two comparisons, the stricter
//! outcome applies: a path is inside only when every form is inside under every comparison, and a
//! path without a resolved form is outside.
//!
//! Added directories grant file access only: no settings or CLAUDE.md file is read from them
//! (C001-REQ-0743); this type holds nothing else.

use std::path::{Path, PathBuf};

use super::case_rule::CaseRule;
use super::path::{PathForms, lexical, slash_text};
use super::rules::Layer;

/// One working directory in both forms, as `/`-separated text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirForms {
    lexical: String,
    canonical: Option<String>,
}

impl DirForms {
    /// The forms of `dir`, made absolute against `base`. Blocking: it reads the file system.
    #[must_use]
    pub fn of(dir: &Path, base: &Path) -> Self {
        let lexical = lexical(dir, base);
        let canonical = std::fs::canonicalize(&lexical).ok().map(|c| slash_text(&c));
        Self {
            lexical: slash_text(&lexical),
            canonical,
        }
    }

    /// Forms given as text.
    #[must_use]
    pub fn from_text(lexical: String, canonical: Option<String>) -> Self {
        Self { lexical, canonical }
    }

    /// Whether the two are equal in one of their forms under `case` (C001-IF-011 §10).
    fn same(&self, other: &Self, case: CaseRule) -> bool {
        case.comparisons().iter().any(|lower| {
            equal(&self.lexical, &other.lexical, *lower)
                || matches!((&self.canonical, &other.canonical), (Some(a), Some(b)) if equal(a, b, *lower))
        })
    }
}

/// The working directories, per layer.
#[derive(Debug, Clone)]
pub struct WorkingDirs {
    primary: DirForms,
    layers: Vec<(Layer, Vec<DirForms>)>,
    /// The session's spill directory: not a working directory, only the read grant of step 1a
    /// (C001-REQ-0324).
    spill: Option<DirForms>,
}

impl WorkingDirs {
    /// The working directories with only the primary one.
    #[must_use]
    pub fn new(primary: DirForms) -> Self {
        Self {
            primary,
            layers: Vec::new(),
            spill: None,
        }
    }

    /// Sets the session's spill directory (C001-REQ-0324).
    pub fn set_spill(&mut self, dir: DirForms) {
        self.spill = Some(dir);
    }

    /// The session's spill directory.
    #[must_use]
    pub fn spill(&self) -> Option<&DirForms> {
        self.spill.as_ref()
    }

    /// Whether the path lies inside the session's spill directory in both its forms (step 1a).
    #[must_use]
    pub fn in_spill(&self, forms: &PathForms, case: CaseRule) -> bool {
        let Some(spill) = &self.spill else {
            return false;
        };
        let Some(resolved) = forms.resolved() else {
            return false;
        };
        case.comparisons().iter().all(|lower| {
            within(forms.lexical(), &spill.lexical, *lower)
                && spill
                    .canonical
                    .as_deref()
                    .is_some_and(|c| within(resolved, c, *lower))
        })
    }

    /// Adds `dir` to `layer` unless that layer already holds an equal directory.
    pub fn add(&mut self, layer: Layer, dir: DirForms, case: CaseRule) {
        let index = match self.layers.iter().position(|(l, _)| *l == layer) {
            Some(index) => index,
            None => {
                self.layers.push((layer, Vec::new()));
                self.layers.len() - 1
            }
        };
        let list = &mut self.layers[index].1;
        if !list.iter().any(|d| d.same(&dir, case)) {
            list.push(dir);
        }
    }

    /// Removes the directories equal to `dir` from `layer` only; the primary working directory and
    /// the directories of other layers stay (C001-IF-011 §10).
    pub fn remove(&mut self, layer: Layer, dir: &DirForms, case: CaseRule) {
        if let Some((_, list)) = self.layers.iter_mut().find(|(l, _)| *l == layer) {
            list.retain(|d| !d.same(dir, case));
        }
    }

    /// The directories of `layer`.
    #[must_use]
    pub fn layer(&self, layer: Layer) -> Vec<DirForms> {
        self.layers
            .iter()
            .find(|(l, _)| *l == layer)
            .map(|(_, list)| list.clone())
            .unwrap_or_default()
    }

    /// Replaces the directories of `layer`.
    pub fn set_layer(&mut self, layer: Layer, dirs: Vec<DirForms>) {
        self.layers.retain(|(l, _)| *l != layer);
        if !dirs.is_empty() {
            self.layers.push((layer, dirs));
        }
    }

    /// Every working directory: the primary one first.
    pub fn all(&self) -> impl Iterator<Item = &DirForms> {
        std::iter::once(&self.primary).chain(self.layers.iter().flat_map(|(_, list)| list.iter()))
    }

    /// Whether the path lies inside the working directories (the stricter outcome of §8).
    #[must_use]
    pub fn contains(&self, forms: &PathForms, case: CaseRule) -> bool {
        let Some(resolved) = forms.resolved() else {
            return false;
        };
        case.comparisons().iter().all(|lower| {
            self.all()
                .any(|d| within(forms.lexical(), &d.lexical, *lower))
                && self.all().any(|d| {
                    d.canonical
                        .as_deref()
                        .is_some_and(|c| within(resolved, c, *lower))
                })
        })
    }

    /// Whether the path's physical (resolved) form lies inside the physical form of a working
    /// directory: the rule of the Bash tool's directory carry-over, "compared on physical paths
    /// under the case rule" (C001-IF-012 §9 step 6), where a working directory given through a
    /// link still holds its physical subdirectories.
    #[must_use]
    pub fn contains_physical(&self, forms: &PathForms, case: CaseRule) -> bool {
        let Some(resolved) = forms.resolved() else {
            return false;
        };
        case.comparisons().iter().all(|lower| {
            self.all().any(|d| {
                d.canonical
                    .as_deref()
                    .is_some_and(|c| within(resolved, c, *lower))
            })
        })
    }
}

/// The settings `permissions.blockReadsOutsideWorkingDirectories` and
/// `permissions.blockWritesOutsideWorkingDirectories` (C001-REQ-0744, C001-REQ-0745).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OutsideBlocks {
    /// Deny Read, Glob and Grep calls outside the working directories.
    pub reads: bool,
    /// Deny Write and Edit calls and Bash output redirections outside them.
    pub writes: bool,
}

impl OutsideBlocks {
    /// Whether a read of the path is denied.
    #[must_use]
    pub fn denies_read(self, dirs: &WorkingDirs, forms: &PathForms, case: CaseRule) -> bool {
        self.reads && !dirs.contains(forms, case)
    }

    /// Whether a write of the path is denied.
    #[must_use]
    pub fn denies_write(self, dirs: &WorkingDirs, forms: &PathForms, case: CaseRule) -> bool {
        self.writes && !dirs.contains(forms, case)
    }
}

/// The search path of a Glob or Grep call: its `path`, else the primary working directory
/// (C001-REQ-0746).
#[must_use]
pub fn search_path(path: Option<&Path>, cwd: &Path) -> PathBuf {
    path.map_or_else(|| cwd.to_path_buf(), Path::to_path_buf)
}

fn equal(a: &str, b: &str, lowercase: bool) -> bool {
    let (a, b) = (
        a.strip_suffix('/').unwrap_or(a),
        b.strip_suffix('/').unwrap_or(b),
    );
    if lowercase {
        a.to_lowercase() == b.to_lowercase()
    } else {
        a == b
    }
}

/// Whether `path` equals `dir` or has it as an ancestor, by components.
fn within(path: &str, dir: &str, lowercase: bool) -> bool {
    let (path, dir) = if lowercase {
        (path.to_lowercase(), dir.to_lowercase())
    } else {
        (path.to_owned(), dir.to_owned())
    };
    let dir = dir.strip_suffix('/').unwrap_or(&dir);
    path == dir
        || path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/') || dir.ends_with(':') || dir.is_empty())
}
