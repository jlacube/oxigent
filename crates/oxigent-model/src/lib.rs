//! Model client of the oxigent agent SDK (C001-COMP-002).
//!
//! Sends Messages API requests in-process, resolves models through the compiled model table and
//! accounts usage and cost. Implementation crate: no stability promise (C001-CON-02).

pub mod cost;
#[cfg(feature = "mock")]
pub mod mock;
#[doc(hidden)]
pub mod seam;
pub mod table;
pub mod transport;
