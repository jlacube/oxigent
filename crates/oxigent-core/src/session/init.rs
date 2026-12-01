//! The init message (C001-REQ-0119, C001-IF-002 §4; C001-T-019).

use std::path::PathBuf;

use oxigent_protocol::{
    CredentialSource, InitMessage, Message, MessageId, PermissionMode, SessionId, SystemMessage,
};

/// The version written into every init message.
pub const OXIGENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The session facts the init message carries.
#[derive(Debug, Clone, PartialEq)]
pub struct InitFacts {
    /// The primary working directory.
    pub cwd: PathBuf,
    /// The resolved model ID.
    pub model: String,
    /// The permission mode at start.
    pub permission_mode: PermissionMode,
    /// The available tool names, in request order.
    pub tools: Vec<String>,
    /// The source of the selected credential (C001-REQ-0205).
    pub credential_source: CredentialSource,
    /// The sensitive settings keys withheld from untrusted project files, by name only
    /// (C001-REQ-0833); announced by an informational message after the init message.
    pub withheld_keys: Vec<String>,
}

/// The init message of a session start.
///
/// # Examples
///
/// ```
/// use oxigent_core::session::init::{init_message, InitFacts};
/// use oxigent_protocol::{CredentialSource, Message, PermissionMode, SessionId, SystemMessage};
///
/// let session = SessionId::new_random();
/// let message = init_message(session, &InitFacts {
///     cwd: "/work".into(),
///     model: "claude-opus-5-5".into(),
///     permission_mode: PermissionMode::Default,
///     tools: vec!["Read".into()],
///     credential_source: CredentialSource::EnvApiKey,
///     withheld_keys: Vec::new(),
/// });
/// let Message::System(SystemMessage::Init(init)) = message else { panic!("init") };
/// assert_eq!(init.session_id, session);
/// assert_eq!(init.tools, ["Read"]);
/// ```
#[must_use]
pub fn init_message(session_id: SessionId, facts: &InitFacts) -> Message {
    let mut init = InitMessage::new(
        MessageId::new_random(),
        session_id,
        facts.cwd.to_string_lossy(),
        facts.model.clone(),
        facts.permission_mode.clone(),
        facts.credential_source.clone(),
        OXIGENT_VERSION,
    );
    init.tools = facts.tools.clone();
    Message::System(SystemMessage::Init(init))
}
