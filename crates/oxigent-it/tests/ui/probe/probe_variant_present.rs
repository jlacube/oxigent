//! Compiled only by the probe build of C001-TC-001: it names the `#[doc(hidden)]` probe variant of
//! each of the three enums, so it compiles only when `cfg(oxigent_semver_probe)` reached
//! `oxigent-protocol` and `oxigent`.

use oxigent::Error;
use oxigent_protocol::{Message, SystemMessage};

fn main() {
    let probe = Message::SemverProbe;
    assert_eq!(probe.session_id(), None);
    let system = Message::System(SystemMessage::SemverProbe);
    assert_eq!(system.session_id(), None);
    assert_eq!(Error::SemverProbe.code(), "ERR-PROBE");
}
