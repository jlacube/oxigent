//! Protocol types of the oxigent agent SDK (C001-COMP-001).
//!
//! Messages, content blocks, usage, permission values and diagnostics, with their JSON form
//! (C001-IF-002, C001-IF-003). This crate performs no file, network or process I/O
//! (C001-CON-13) and carries the semver promise together with the `oxigent` facade.

pub mod diagnostic;
pub mod id;
pub mod message;
pub mod permission;
pub mod usage;
