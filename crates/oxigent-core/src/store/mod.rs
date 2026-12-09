//! Shared file conventions of the runtime's own files (C001-IF-010; C001-T-031): the storage
//! directory, the canonical path and project key, session and update locks, and atomic replace
//! with owner-only modes set at creation (C001-CON-17, C001-REQ-0828, C001-NFR-007).
//!
//! Settings, trust, saved permissions (C001-COMP-006), transcripts and spill files
//! (C001-COMP-007) build on these. Blocking file work of the async entry points runs in
//! `spawn_blocking`.

pub mod atomic;
pub mod dir;
pub mod fork;
pub mod key;
pub mod lock;
pub mod lookup;
pub mod reading;
pub mod record;
pub mod restore;
pub mod spill;
pub mod transcript;
