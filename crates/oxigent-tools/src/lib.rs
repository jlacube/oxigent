//! Built-in tools of the oxigent agent SDK.
//!
//! File and search tools, the Bash tool and the web tools (C001-COMP-011 to C001-COMP-013).
//! Implementation crate: no stability promise (C001-CON-02).

pub mod bash;
pub mod descriptions;
pub mod edit;
pub mod file;
pub mod glob;
pub mod grep;
pub mod read;
pub mod read_state;
#[doc(hidden)]
pub mod web_fetch;
pub mod web_search;
pub mod write;
