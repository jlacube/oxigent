//! Protected paths (C001-IF-011 §6; C001-REQ-0741, C001-REQ-0742): writes to them need approval
//! unless a deny rule matches or the mode is `bypassPermissions`.
//!
//! A path is protected when a component is one of the protected directory names, its file name is
//! one of the protected file names, or it ends with one of the protected suffixes. Names compare
//! under the case rule; under an unknown rule the stricter outcome applies, so a path protected
//! under either comparison is protected. The storage directory `.oxigent` is protected wherever it
//! is. `.claude` has no exceptions.

use super::case_rule::CaseRule;
use super::path::PathForms;

/// Directory names whose every path is protected; `.bashrc.d` since defect D-034.
pub const PROTECTED_DIRS: [&str; 9] = [
    ".git",
    ".vscode",
    ".idea",
    ".husky",
    ".cargo",
    ".devcontainer",
    ".claude",
    ".oxigent",
    ".bashrc.d",
];

/// Protected file names; `.bash_aliases` since defect D-034.
pub const PROTECTED_FILES: [&str; 28] = [
    ".mcp.json",
    ".claude.json",
    ".bashrc",
    ".bash_profile",
    ".bash_login",
    ".bash_logout",
    ".bash_aliases",
    ".profile",
    ".zshrc",
    ".zshenv",
    ".zprofile",
    ".zlogin",
    ".zlogout",
    ".inputrc",
    ".gitconfig",
    ".git-credentials",
    ".gitmodules",
    ".npmrc",
    ".yarnrc",
    ".yarnrc.yml",
    "bunfig.toml",
    ".pypirc",
    "pip.conf",
    "pip.ini",
    ".condarc",
    ".gemrc",
    "NuGet.Config",
    "nuget.config",
];

/// Protected path endings, as `/`-separated components.
pub const PROTECTED_SUFFIXES: [&str; 5] = [
    ".config/fish/config.fish",
    ".config/git/config",
    ".config/git/credentials",
    ".m2/settings.xml",
    ".gradle/gradle.properties",
];

/// Whether the `/`-separated path `text` is protected, compared exactly or, with `lowercase`,
/// after lower-casing both sides.
#[must_use]
pub fn is_protected_text(text: &str, lowercase: bool) -> bool {
    let fold = |s: &str| {
        if lowercase {
            s.to_lowercase()
        } else {
            s.to_owned()
        }
    };
    let path = fold(text);
    let components: Vec<&str> = path.split('/').filter(|c| !c.is_empty()).collect();
    let Some(name) = components.last() else {
        return false;
    };
    let dir_names: Vec<String> = PROTECTED_DIRS.iter().map(|d| fold(d)).collect();
    // The last component counts too: the protected directory itself is protected.
    if components.iter().any(|c| dir_names.iter().any(|d| d == c)) {
        return true;
    }
    if PROTECTED_FILES.iter().any(|f| fold(f) == *name) {
        return true;
    }
    PROTECTED_SUFFIXES.iter().any(|suffix| {
        let suffix = fold(suffix);
        let wanted: Vec<&str> = suffix.split('/').collect();
        components.len() >= wanted.len()
            && components[components.len() - wanted.len()..] == wanted[..]
    })
}

/// Whether a path is protected in either of its forms under any comparison of `case` (the
/// stricter outcome, C001-IF-011 §6 and §8).
#[must_use]
pub fn is_protected(forms: &PathForms, case: CaseRule) -> bool {
    std::iter::once(forms.lexical())
        .chain(forms.resolved())
        .any(|text| {
            case.comparisons()
                .iter()
                .any(|lower| is_protected_text(text, *lower))
        })
}

#[cfg(test)]
mod tests {
    use super::is_protected_text;

    /// Defect D-034: the start-up files that Debian, Ubuntu, Fedora and RHEL `~/.bashrc` source.
    #[test]
    fn bash_aliases_and_bashrc_d_are_protected() {
        assert!(is_protected_text("/home/u/.bash_aliases", false));
        assert!(is_protected_text("/home/u/.bashrc.d/10-path.sh", false));
        assert!(is_protected_text("/home/u/.bashrc.d", false));
        assert!(!is_protected_text("/home/u/bash_aliases", false));
        assert!(!is_protected_text("/home/u/.bashrc.dx/a", false));
    }
}
