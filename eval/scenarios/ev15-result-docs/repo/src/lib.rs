//! A small in-memory ledger.

pub mod account;
pub mod parse;

/// The ledger's errors.
#[derive(Debug, PartialEq)]
pub enum LedgerError {
    /// A line could not be parsed.
    Parse(String),
    /// The account does not exist.
    NoAccount(String),
    /// The balance would go below zero.
    Overdrawn { account: String, missing: i64 },
}

/// The ledger's version string.
pub fn version() -> &'static str {
    "0.1.0"
}
