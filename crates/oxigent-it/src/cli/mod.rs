//! CLI test harness (C001-T-077, C001-COMP-015, C001-ADR-011).
//!
//! Drives the real `oxigent` binary, or any other program, with a temporary home and either
//! pipes, a pseudo terminal (a Unix pty, ConPTY on Windows) or a closed standard input:
//!
//! - [`CliRun`] builds a run: program, arguments, environment, working directory, stdin mode;
//! - [`CliProcess`] types input, waits for output, delivers the interrupt and the termination of
//!   the CAP-12 conventions, and collects standard output and standard error separately (a
//!   pseudo terminal merges them into one transcript);
//! - [`oxigent_binary`] builds the binary with `test-connector` into its own target directory;
//! - [`signals`] holds the delivery mechanisms and the Windows Ctrl+C preflight.
//!
//! No `unsafe` code (C001-CON-16): the pseudo terminal uses the safe API of rule 2 only.

mod harness;
pub mod pty;
pub mod signals;

pub use harness::{CliOutput, CliProcess, CliRun, Exit, StdinMode, TEST_API_KEY, oxigent_binary};

use crate::mock_api::MockApi;

/// The mock Messages API of one run of oxigent (CAP-12 test setup, C001-T-137): each run has its
/// own script, and once the script is exhausted each further request gets an end_turn text "OK"
/// answer. A test that needs an error after its script scripts that error.
///
/// # Errors
///
/// The listener cannot be bound.
pub async fn mock_api() -> std::io::Result<MockApi> {
    let mock = MockApi::start().await?;
    mock.answer_ok_after_script();
    Ok(mock)
}
