//! Read and Edit path patterns (C001-IF-011 §3) translated to `globset` globs
//! (C001-ADR-006 item 6).
//!
//! - `//p` becomes `/p`, or the drive path `C:/p` when `p` starts with a drive (`//C:/p`) or a
//!   Git Bash drive (`//c/p`) on Windows;
//! - `/p` and other patterns containing a `/` that is not trailing are joined to the primary
//!   working directory;
//! - `~/p` is joined to the home directory (no home directory: the pattern matches nothing);
//! - a pattern whose only `/` is trailing, or that has none, becomes `<cwd>/**/p`.
//!
//! The base directories are written with `/` separators and their glob characters escaped. The
//! glob options are those of the Glob tool: `literal_separator(true)`, `backslash_escape(true)`.
//! Under the case-insensitive comparison the glob text and the path are lower-cased with
//! `str::to_lowercase`; `globset`'s own flag is not used. A path matches when it or one of its
//! ancestors matches (directory patterns, C001-REQ-0737).

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use super::case_rule::CaseRule;
use super::path::PathForms;

/// The directories patterns are anchored to: each in every form it has (lexical and canonical),
/// as `/`-separated text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PatternBase {
    cwd: Vec<String>,
    home: Vec<String>,
}

impl PatternBase {
    /// The forms of the primary working directory and of the home directory.
    #[must_use]
    pub fn new(cwd: Vec<String>, home: Vec<String>) -> Self {
        let mut base = Self { cwd, home };
        base.cwd.dedup();
        base.home.dedup();
        base
    }
}

/// The globs of `pattern`: one per form of its base directory.
#[must_use]
pub fn translate(pattern: &str, base: &PatternBase) -> Vec<String> {
    if let Some(rest) = pattern.strip_prefix("//") {
        return vec![absolute(rest)];
    }
    if let Some(rest) = pattern.strip_prefix("~/") {
        return base.home.iter().map(|home| join(home, rest)).collect();
    }
    let trimmed = pattern.strip_suffix('/').unwrap_or(pattern);
    let anchored = trimmed.contains('/');
    base.cwd
        .iter()
        .map(|cwd| {
            if anchored {
                join(cwd, trimmed.strip_prefix('/').unwrap_or(trimmed))
            } else {
                join(cwd, &format!("**/{trimmed}"))
            }
        })
        .collect()
}

/// The glob of an absolute pattern `//rest`.
fn absolute(rest: &str) -> String {
    if cfg!(windows) {
        let bytes = rest.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            return format!("{}{}", rest[..1].to_ascii_uppercase(), &rest[1..]);
        }
        let git_bash = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b'/'
            || bytes.len() == 1 && bytes[0].is_ascii_alphabetic();
        if git_bash {
            return format!(
                "{}:/{}",
                rest[..1].to_ascii_uppercase(),
                rest.get(2..).unwrap_or("")
            );
        }
    }
    format!("/{rest}")
}

/// `dir` (escaped) joined with the glob text `rest`.
fn join(dir: &str, rest: &str) -> String {
    let dir = escape(dir.strip_suffix('/').unwrap_or(dir));
    if rest.is_empty() {
        dir
    } else {
        format!("{dir}/{rest}")
    }
}

/// `text` with the glob characters escaped for `backslash_escape(true)`.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '{' | '}' | '\\' | '!') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The compiled patterns of one layer and behavior.
#[derive(Debug, Clone)]
pub struct PathMatcher {
    exact: GlobSet,
    lowered: GlobSet,
    skipped: Vec<(String, String)>,
}

impl PathMatcher {
    /// Compiles `patterns` (Read or Edit specifiers) against `base`. A pattern whose glob does not
    /// compile matches nothing and is listed by [`PathMatcher::skipped`].
    #[must_use]
    pub fn new(patterns: &[String], base: &PatternBase) -> Self {
        let mut exact = GlobSetBuilder::new();
        let mut lowered = GlobSetBuilder::new();
        let mut skipped = Vec::new();
        for pattern in patterns {
            for glob in translate(pattern, base) {
                match (compile(&glob), compile(&glob.to_lowercase())) {
                    (Ok(e), Ok(l)) => {
                        exact.add(e);
                        lowered.add(l);
                    }
                    (Err(error), _) | (_, Err(error)) => {
                        skipped.push((pattern.clone(), error.to_string()));
                    }
                }
            }
        }
        Self {
            exact: exact.build().unwrap_or_else(|_| GlobSet::empty()),
            lowered: lowered.build().unwrap_or_else(|_| GlobSet::empty()),
            skipped,
        }
    }

    /// Patterns that did not compile, with the reason.
    #[must_use]
    pub fn skipped(&self) -> &[(String, String)] {
        &self.skipped
    }

    /// Whether `path` (`/`-separated text) or one of its ancestors matches, compared exactly or,
    /// with `lowercase`, after lower-casing.
    #[must_use]
    pub fn is_match(&self, path: &str, lowercase: bool) -> bool {
        let (set, text) = if lowercase {
            (&self.lowered, path.to_lowercase())
        } else {
            (&self.exact, path.to_owned())
        };
        if set.is_empty() {
            return false;
        }
        ancestors(&text).any(|candidate| set.is_match(candidate))
    }

    /// For deny and ask rules: whether any form matches under any comparison of `case` (the
    /// stricter outcome, C001-IF-011 §8).
    #[must_use]
    pub fn matches_for_restriction(&self, forms: &PathForms, case: CaseRule) -> bool {
        let texts = std::iter::once(forms.lexical()).chain(forms.resolved());
        texts
            .flat_map(|text| case.comparisons().iter().map(move |lower| (text, *lower)))
            .any(|(text, lower)| self.is_match(text, lower))
    }

    /// For allow rules: whether both forms match under every comparison of `case`; a path without
    /// a resolved form is never approved (C001-IF-011 §8).
    #[must_use]
    pub fn matches_for_approval(&self, forms: &PathForms, case: CaseRule) -> bool {
        let Some(resolved) = forms.resolved() else {
            return false;
        };
        [forms.lexical(), resolved].into_iter().all(|text| {
            case.comparisons()
                .iter()
                .all(|lower| self.is_match(text, *lower))
        })
    }
}

/// For allow rules (C001-IF-011 §8): whether each form of the path, under every comparison of
/// `case`, is matched by at least one of `matchers`. The rules are evaluated on each form and the
/// stricter outcome applies, so the lexical form may be approved by one rule and the resolved
/// form by another, as the two-rule suggestion of §9 "Both forms" relies on (Q-suggestforms-01,
/// defect D-008). A path without a resolved form is never approved.
#[must_use]
pub fn approved_by(matchers: &[&PathMatcher], forms: &PathForms, case: CaseRule) -> bool {
    let Some(resolved) = forms.resolved() else {
        return false;
    };
    [forms.lexical(), resolved].into_iter().all(|text| {
        case.comparisons()
            .iter()
            .all(|lower| matchers.iter().any(|m| m.is_match(text, *lower)))
    })
}

impl PathMatcher {
    /// For deny and ask rules on the search path of a Glob or Grep call (C001-REQ-0746): whether
    /// the directory or an ancestor matches, or a rule for the directory's content matches an
    /// entry directly inside it, in any form under any comparison of `case`. `Read(/secrets/**)`
    /// and `Read(/secrets/*)` therefore match a search of `/work/proj/secrets`; a pattern for some
    /// files only, such as `Read(**/*.pem)`, does not deny searching the directories that hold
    /// them.
    #[must_use]
    pub fn matches_search_for_restriction(&self, forms: &PathForms, case: CaseRule) -> bool {
        if self.matches_for_restriction(forms, case) {
            return true;
        }
        let texts = std::iter::once(forms.lexical()).chain(forms.resolved());
        texts
            .flat_map(|text| case.comparisons().iter().map(move |lower| (text, *lower)))
            .any(|(text, lower)| {
                let dir = text.strip_suffix('/').unwrap_or(text);
                self.is_match(&format!("{dir}/{SEARCH_PROBE}"), lower)
            })
    }
}

/// An entry name no pattern names on purpose: it matches `*` and `**`, not `*.pem` or `.env`.
const SEARCH_PROBE: &str = "oxigent-search-probe";

fn compile(glob: &str) -> Result<globset::Glob, globset::Error> {
    GlobBuilder::new(glob)
        .literal_separator(true)
        .backslash_escape(true)
        .build()
}

/// `path` and its ancestors, nearest first: `/a/b`, `/a`, `/`; `C:/a`, `C:/`.
fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    let mut next = Some(path);
    std::iter::from_fn(move || {
        let current = next?;
        next = match current.rfind('/') {
            Some(0) if current.len() > 1 => Some("/"),
            Some(index) if index + 1 < current.len() => {
                let parent = &current[..index];
                // `C:` is the drive of `C:/`.
                Some(if parent.ends_with(':') {
                    &current[..=index]
                } else {
                    parent
                })
            }
            _ => None,
        };
        Some(current)
    })
}

#[cfg(test)]
mod tests {
    use super::{PathMatcher, PatternBase, ancestors, approved_by};
    use crate::permission::case_rule::CaseRule;
    use crate::permission::path::PathForms;

    #[test]
    fn each_form_may_be_approved_by_its_own_rule() {
        let base = PatternBase::new(vec!["/work/proj".into()], Vec::new());
        let lexical = PathMatcher::new(&["//home/u/link/notes.txt".to_owned()], &base);
        let resolved = PathMatcher::new(&["//data/real/notes.txt".to_owned()], &base);
        let forms = PathForms::from_text(
            "/home/u/link/notes.txt".into(),
            Some("/data/real/notes.txt".into()),
        );
        assert!(approved_by(
            &[&lexical, &resolved],
            &forms,
            CaseRule::Sensitive
        ));
        assert!(approved_by(
            &[&resolved, &lexical],
            &forms,
            CaseRule::Unknown
        ));
        assert!(
            !approved_by(&[&lexical], &forms, CaseRule::Sensitive),
            "one form only"
        );
        assert!(
            !approved_by(&[&resolved], &forms, CaseRule::Sensitive),
            "one form only"
        );
        let unresolved = PathForms::from_text("/home/u/link/notes.txt".into(), None);
        assert!(!approved_by(
            &[&lexical, &resolved],
            &unresolved,
            CaseRule::Sensitive
        ));
    }

    #[test]
    fn pattern_ancestors_walk_up_to_the_root() {
        assert_eq!(
            ancestors("/a/b/c").collect::<Vec<_>>(),
            ["/a/b/c", "/a/b", "/a", "/"]
        );
        assert_eq!(
            ancestors("C:/a/b").collect::<Vec<_>>(),
            ["C:/a/b", "C:/a", "C:/"]
        );
        assert_eq!(ancestors("/").collect::<Vec<_>>(), ["/"]);
        assert_eq!(ancestors("rel/x").collect::<Vec<_>>(), ["rel/x", "rel"]);
    }
}
