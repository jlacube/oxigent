//! WebFetch tool (C001-COMP-013). Hidden: an implementation module of this crate, public only so
//! that the integration tests of the converter gate (C001-TC-006) can reach it.

pub mod body;
pub mod direct;
pub mod fetch;
pub mod headers;
pub mod host;
pub mod markdown;
pub mod tool;
