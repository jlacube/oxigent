//! Compiled only by the probe build of C001-TC-001: it names the `#[doc(hidden)]` probe variant,
//! so it compiles only when `cfg(oxigent_semver_probe)` reached `oxigent-protocol`.

use oxigent_protocol::Message;

fn main() {
    let probe = Message::SemverProbe;
    assert_eq!(probe.session_id(), None);
}
