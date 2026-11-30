//! C001-TS-01042: downstream matches with a wildcard arm on the three public enums the scenario
//! names: the message enum, the system-subtype enum and the error enum. They must compile
//! unchanged when a later version adds a variant to any of them.

use oxigent::Error;
use oxigent_protocol::{Message, SystemMessage, UnknownMessage};

fn arm(message: &Message) -> &'static str {
    match message {
        Message::Assistant(_) => "assistant",
        Message::User(_) => "user",
        Message::System(SystemMessage::Init(_)) => "system init",
        Message::System(_) => "system",
        Message::StreamEvent(_) => "stream event",
        Message::Result(_) => "result",
        Message::Unknown(_) => "unknown",
        _ => "a variant added later",
    }
}

fn subtype(system: &SystemMessage) -> &'static str {
    match system {
        SystemMessage::Init(_) => "init",
        SystemMessage::Status(_) => "status",
        SystemMessage::CompactBoundary(_) => "compact_boundary",
        SystemMessage::ApiRetry(_) => "api_retry",
        SystemMessage::PermissionDenied(_) => "permission_denied",
        SystemMessage::Informational(_) => "informational",
        SystemMessage::Unknown(_) => "unknown",
        _ => "a subtype added later",
    }
}

fn error_kind(error: &Error) -> &'static str {
    match error {
        Error::Config(_) => "config",
        Error::MissingCredential => "credential",
        Error::Cancelled => "cancelled",
        _ => "another error",
    }
}

fn main() {
    let message = Message::Unknown(UnknownMessage::new(Default::default()));
    assert_eq!(arm(&message), "unknown");
    let system = SystemMessage::Unknown(UnknownMessage::new(Default::default()));
    assert_eq!(subtype(&system), "unknown");
    assert_eq!(error_kind(&Error::SessionClosed), "another error");
}
