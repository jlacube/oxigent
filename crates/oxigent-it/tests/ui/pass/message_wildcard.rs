//! C001-TS-01042: a downstream match on the public message enum with a wildcard arm. It must
//! compile unchanged when a later version adds a variant.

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

fn main() {
    let message = Message::Unknown(UnknownMessage::new(Default::default()));
    assert_eq!(arm(&message), "unknown");
}
