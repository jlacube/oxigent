//! C001-TS-01043: a downstream match on the public message enum with one arm per variant and no
//! wildcard arm. The enum is `#[non_exhaustive]`, so the compiler refuses the match.

use oxigent_protocol::Message;

fn arm(message: &Message) -> &'static str {
    match message {
        Message::Assistant(_) => "assistant",
        Message::User(_) => "user",
        Message::System(_) => "system",
        Message::StreamEvent(_) => "stream event",
        Message::Result(_) => "result",
        Message::Unknown(_) => "unknown",
    }
}

fn main() {
    let _ = arm;
}
