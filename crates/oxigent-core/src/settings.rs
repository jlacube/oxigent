//! Settings and workspace trust (C001-COMP-006).
//!
//! [`sources`] names the files of the selected settings sources and [`load`] reads them as
//! layers (C001-T-032); validation, merge and trust follow in C001-T-033 to C001-T-036.

pub mod env;
pub mod load;
pub mod merge;
pub mod reload;
pub mod save;
pub mod sources;
pub mod validate;
