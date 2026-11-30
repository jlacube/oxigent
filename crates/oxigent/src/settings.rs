//! Settings sources (C001-IF-001 §9; C001-T-032).

/// A settings source (C001-REQ-0801). Without the settings-sources option, or with an empty list,
/// no settings file is loaded (C001-REQ-0802).
///
/// | Source | File |
/// |---|---|
/// | `User` | `settings.json` in the storage directory (`~/.oxigent` by default) |
/// | `Project` | `.claude/settings.json` of the primary working directory |
/// | `Local` | `.claude/settings.local.json` of the primary working directory, and the saved-permission file of the project |
///
/// # Examples
///
/// ```
/// use oxigent::{Options, SettingSource};
///
/// let options = Options::builder()
///     .setting_sources([SettingSource::User, SettingSource::Project])
///     .build()?;
/// # Ok::<(), oxigent::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SettingSource {
    /// The user settings file.
    User,
    /// The shared project settings file.
    Project,
    /// The local project settings file and the saved permissions.
    Local,
}

impl SettingSource {
    pub(crate) fn runtime(self) -> oxigent_core::settings::sources::Source {
        use oxigent_core::settings::sources::Source;
        match self {
            Self::User => Source::User,
            Self::Project => Source::Project,
            Self::Local => Source::Local,
        }
    }
}
