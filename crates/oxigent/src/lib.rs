//! Rust agent SDK with a native, in-process agent runtime (C001-COMP-014).
//!
//! The `oxigent` facade is the public entry point of the SDK (C001-IF-001). It carries the semver
//! promise together with `oxigent-protocol`; nothing from the implementation crates appears in
//! its public API (C001-CON-12).
