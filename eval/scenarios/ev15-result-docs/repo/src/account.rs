use std::collections::BTreeMap;

use crate::LedgerError;

/// Accounts and their balances in cents.
#[derive(Debug, Default)]
pub struct Accounts {
    balances: BTreeMap<String, i64>,
}

impl Accounts {
    /// An empty set of accounts.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens `name` with a zero balance; opening it again keeps its balance.
    pub fn open(&mut self, name: &str) {
        self.balances.entry(name.to_owned()).or_insert(0);
    }

    pub fn balance(&self, name: &str) -> Result<i64, LedgerError> {
        self.balances
            .get(name)
            .copied()
            .ok_or_else(|| LedgerError::NoAccount(name.to_owned()))
    }

    pub fn deposit(&mut self, name: &str, cents: i64) -> Result<i64, LedgerError> {
        let balance = self
            .balances
            .get_mut(name)
            .ok_or_else(|| LedgerError::NoAccount(name.to_owned()))?;
        *balance += cents;
        Ok(*balance)
    }

    pub fn withdraw(&mut self, name: &str, cents: i64) -> Result<i64, LedgerError> {
        let balance = self
            .balances
            .get_mut(name)
            .ok_or_else(|| LedgerError::NoAccount(name.to_owned()))?;
        if *balance < cents {
            return Err(LedgerError::Overdrawn {
                account: name.to_owned(),
                missing: cents - *balance,
            });
        }
        *balance -= cents;
        Ok(*balance)
    }

    /// Moves `cents` from `from` to `to`.
    ///
    /// # Errors
    ///
    /// [`LedgerError::NoAccount`] when either account is missing, [`LedgerError::Overdrawn`] when
    /// `from` holds less than `cents`.
    pub fn transfer(&mut self, from: &str, to: &str, cents: i64) -> Result<(), LedgerError> {
        self.balance(to)?;
        self.withdraw(from, cents)?;
        self.deposit(to, cents)?;
        Ok(())
    }

    /// The number of accounts.
    pub fn len(&self) -> usize {
        self.balances.len()
    }
}
