//! Model client of the oxigent agent SDK (C001-COMP-002).
//!
//! Sends Messages API requests in-process, resolves models through the compiled model table and
//! accounts usage and cost. Implementation crate: no stability promise (C001-CON-02).

pub mod auth;
pub mod base_url;
pub mod cost;
pub mod http;
#[cfg(feature = "mock")]
pub mod mock;
pub mod net;
pub mod policy;
pub mod proxy;
pub mod request;
pub mod retry;
#[doc(hidden)]
pub mod seam;
pub mod sse;
pub mod table;
pub mod tls;
pub mod url_mask;
pub mod usage;
