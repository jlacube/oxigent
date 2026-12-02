//! Process runner: process groups and process-tree termination (C001-COMP-016).

pub mod shell;

pub mod runner;
#[cfg(unix)]
pub mod unix;
