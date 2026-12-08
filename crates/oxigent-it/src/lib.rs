//! Integration, NFR and end-to-end tests of the oxigent workspace.
//!
//! Never published. Test modules live under `tests/`; shared helpers will live in this crate.

// Test infrastructure: assertions may panic (C001-T-018 lints apply to library crates).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod cli;
pub mod console;
pub mod handlers;
pub mod mock_api;
pub mod recording_proxy;
pub mod schema;
pub mod session_files;
pub mod sink;
pub mod tools;
