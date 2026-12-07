//! Diagnostic values reported by the runtime (C001-IF-002 §7).
//!
//! Plain values only: the delivery mechanism (`DiagnosticSink`) is part of the `oxigent` facade
//! (C001-IF-001 §12), and this module performs no I/O (C001-CON-13).

use std::fmt;

use crate::SessionId;

/// Diagnostic record (C001-REQ-0151); delivery mechanism in C001-IF-001 §12.
///
/// Records hold no secret (C001-INV-13).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::{Diagnostic, DiagnosticCode, DiagnosticLevel};
///
/// let diagnostic = Diagnostic::new(DiagnosticLevel::Warning, "no price for m1; its cost counts as 0 USD")
///     .with_code(DiagnosticCode::ModelPriceMissing);
/// assert_eq!(diagnostic.code.as_deref(), Some("model.price_missing"));
/// assert_eq!(diagnostic.known_code(), Some(DiagnosticCode::ModelPriceMissing));
/// assert_eq!(diagnostic.session_id, None);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Diagnostic {
    /// Severity.
    pub level: DiagnosticLevel,
    /// Human-readable text.
    pub message: String,
    /// Stable dotted code, e.g. "settings.invalid_entry"; list in errors.md §5.
    pub code: Option<String>,
    /// Session the record belongs to, when there is one.
    pub session_id: Option<SessionId>,
}

impl Diagnostic {
    /// A record of `level` with `message`, without code and session.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{Diagnostic, DiagnosticLevel};
    ///
    /// let trace = Diagnostic::new(DiagnosticLevel::Debug, "request 1 sent");
    /// assert_eq!(trace.message, "request 1 sent");
    /// assert_eq!(trace.code, None);
    /// ```
    #[must_use]
    pub fn new(level: DiagnosticLevel, message: impl Into<String>) -> Self {
        Self {
            level,
            message: message.into(),
            code: None,
            session_id: None,
        }
    }

    /// The same record with the dotted text of `code`.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{Diagnostic, DiagnosticCode, DiagnosticLevel};
    ///
    /// let d = Diagnostic::new(DiagnosticLevel::Warning, "x").with_code(DiagnosticCode::TrustHandlerFailed);
    /// assert_eq!(d.code.as_deref(), Some("trust.handler_failed"));
    /// ```
    #[must_use]
    pub fn with_code(mut self, code: DiagnosticCode) -> Self {
        self.code = Some(code.as_str().to_owned());
        self
    }

    /// The same record attached to `session_id`.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{Diagnostic, DiagnosticLevel, SessionId};
    ///
    /// let session = SessionId::new_random();
    /// let d = Diagnostic::new(DiagnosticLevel::Info, "x").with_session_id(session);
    /// assert_eq!(d.session_id, Some(session));
    /// ```
    #[must_use]
    pub fn with_session_id(mut self, session_id: SessionId) -> Self {
        self.session_id = Some(session_id);
        self
    }

    /// The code as a [`DiagnosticCode`], when it is one of the codes this version knows.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_protocol::{Diagnostic, DiagnosticCode, DiagnosticLevel};
    ///
    /// let mut d = Diagnostic::new(DiagnosticLevel::Warning, "x");
    /// d.code = Some("settings.invalid_file".to_owned());
    /// assert_eq!(d.known_code(), Some(DiagnosticCode::SettingsInvalidFile));
    /// d.code = Some("future.code".to_owned());
    /// assert_eq!(d.known_code(), None);
    /// ```
    #[must_use]
    pub fn known_code(&self) -> Option<DiagnosticCode> {
        self.code.as_deref().and_then(DiagnosticCode::from_code)
    }
}

/// Severity of a diagnostic, from the most to the least severe; a level filter keeps the
/// records at or below it in this order (default `Warning`, C001-IF-001 §12).
///
/// # Examples
///
/// ```
/// use oxigent_protocol::DiagnosticLevel;
///
/// assert!(DiagnosticLevel::Error < DiagnosticLevel::Warning);
/// assert!(DiagnosticLevel::Debug < DiagnosticLevel::Trace);
/// assert_eq!(DiagnosticLevel::Info.to_string(), "info");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DiagnosticLevel {
    /// An error.
    Error,
    /// A warning (the codes of errors.md §5).
    Warning,
    /// Information.
    Info,
    /// A debug trace.
    Debug,
    /// A detailed trace.
    Trace,
}

impl fmt::Display for DiagnosticLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        })
    }
}

macro_rules! diagnostic_codes {
    ($($(#[$doc:meta])* $variant:ident => $code:literal, $id:literal;)+) => {
        /// The diagnostic codes of errors.md §5 (ERR-DIAG-001 to ERR-DIAG-016).
        ///
        /// [`Diagnostic::code`] holds the dotted text of [`DiagnosticCode::as_str`].
        ///
        /// # Examples
        ///
        /// ```
        /// use oxigent_protocol::DiagnosticCode;
        ///
        /// let code = DiagnosticCode::SettingsInvalidEntry;
        /// assert_eq!(code.as_str(), "settings.invalid_entry");
        /// assert_eq!(code.catalogue_id(), "ERR-DIAG-001");
        /// assert_eq!(DiagnosticCode::from_code("settings.invalid_entry"), Some(code));
        /// assert_eq!(DiagnosticCode::ALL.len(), 16);
        /// // C001-T-140: the listing's warning (C001-IF-002; C001-IF-010 §4 "Listing", item 5).
        /// let unreadable = DiagnosticCode::from_code("session.transcript_unreadable").unwrap();
        /// assert_eq!(unreadable.as_str(), "session.transcript_unreadable");
        /// assert_eq!(unreadable.catalogue_id(), "ERR-DIAG-016");
        /// assert_eq!(DiagnosticCode::ALL.last(), Some(&unreadable));
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum DiagnosticCode {
            $($(#[$doc])* $variant,)+
        }

        impl DiagnosticCode {
            /// Every code, in catalogue order.
            ///
            /// # Examples
            ///
            /// ```
            /// use oxigent_protocol::DiagnosticCode;
            ///
            /// assert_eq!(DiagnosticCode::ALL[0], DiagnosticCode::SettingsInvalidEntry);
            /// ```
            pub const ALL: &'static [DiagnosticCode] = &[$(Self::$variant,)+];

            /// The stable dotted text, e.g. `"settings.invalid_entry"`.
            ///
            /// # Examples
            ///
            /// ```
            /// use oxigent_protocol::DiagnosticCode;
            ///
            /// assert_eq!(DiagnosticCode::BashGitBashMissing.as_str(), "bash.git_bash_missing");
            /// ```
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)+
                }
            }

            /// The entry of errors.md §5, e.g. `"ERR-DIAG-001"`.
            ///
            /// # Examples
            ///
            /// ```
            /// use oxigent_protocol::DiagnosticCode;
            ///
            /// assert_eq!(DiagnosticCode::SessionCwdRestored.catalogue_id(), "ERR-DIAG-015");
            /// ```
            #[must_use]
            pub const fn catalogue_id(self) -> &'static str {
                match self {
                    $(Self::$variant => $id,)+
                }
            }

            /// The code of a dotted text; `None` for a text this version does not know.
            ///
            /// # Examples
            ///
            /// ```
            /// use oxigent_protocol::DiagnosticCode;
            ///
            /// assert_eq!(DiagnosticCode::from_code("auth.key_helper_slow"), Some(DiagnosticCode::AuthKeyHelperSlow));
            /// assert_eq!(DiagnosticCode::from_code("auth.other"), None);
            /// ```
            #[must_use]
            pub fn from_code(code: &str) -> Option<Self> {
                match code {
                    $($code => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

diagnostic_codes! {
    /// An entry of wrong type or an unparseable rule in a settings file was skipped.
    SettingsInvalidEntry => "settings.invalid_entry", "ERR-DIAG-001";
    /// A settings file is not valid JSON at start.
    SettingsInvalidFile => "settings.invalid_file", "ERR-DIAG-002";
    /// A settings file is broken on reload; the previous content is kept.
    SettingsReloadFailed => "settings.reload_failed", "ERR-DIAG-003";
    /// A `bypassPermissions` default mode was ignored.
    SettingsBypassIgnored => "settings.bypass_ignored", "ERR-DIAG-004";
    /// An allow rule with a tool-name wildcard was ignored.
    PermissionsAllowGlobIgnored => "permissions.allow_glob_ignored", "ERR-DIAG-005";
    /// A rule that can never match was ignored.
    PermissionsRuleNeverMatches => "permissions.rule_never_matches", "ERR-DIAG-006";
    /// A permission update could not be saved.
    PermissionsSaveFailed => "permissions.save_failed", "ERR-DIAG-007";
    /// The trust handler failed; the folder is treated as not trusted.
    TrustHandlerFailed => "trust.handler_failed", "ERR-DIAG-008";
    /// The key helper took longer than 10 s.
    AuthKeyHelperSlow => "auth.key_helper_slow", "ERR-DIAG-009";
    /// A parameter the model does not support was left out.
    ModelUnsupportedParameter => "model.unsupported_parameter", "ERR-DIAG-010";
    /// A model has no price; its cost counts as 0 USD.
    ModelPriceMissing => "model.price_missing", "ERR-DIAG-011";
    /// Git Bash was not found; the Bash tool will fail.
    BashGitBashMissing => "bash.git_bash_missing", "ERR-DIAG-012";
    /// A context file is unreadable or not UTF-8 and was skipped.
    ContextFileUnreadable => "context.file_unreadable", "ERR-DIAG-013";
    /// A recorded `bypassPermissions` mode was not restored.
    SessionBypassNotRestored => "session.bypass_not_restored", "ERR-DIAG-014";
    /// A session continues in its recorded working directory, not the query's.
    SessionCwdRestored => "session.cwd_restored", "ERR-DIAG-015";
    /// `list_sessions` left out a transcript that cannot be read (C001-REQ-0933).
    SessionTranscriptUnreadable => "session.transcript_unreadable", "ERR-DIAG-016";
}

impl fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
