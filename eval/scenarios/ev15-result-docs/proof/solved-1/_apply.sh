# Solved: each undocumented function returning Result gets a doc comment with its error cases.
sed -i 's|^    pub fn balance(|    /// The balance of `name`.\n    ///\n    /// # Errors\n    ///\n    /// [`LedgerError::NoAccount`] when `name` is not open.\n    pub fn balance(|' src/account.rs
sed -i 's|^    pub fn deposit(|    /// Adds `cents`; fails with `NoAccount` when the account is missing.\n    pub fn deposit(|' src/account.rs
sed -i 's|^    pub fn withdraw(|    /// Removes `cents`. Errors: `NoAccount`, or `Overdrawn` below zero.\n    pub fn withdraw(|' src/account.rs
sed -i 's|^pub fn parse_amount(|/// Cents of `12.34`.\n///\n/// # Errors\n///\n/// `Parse` for a non-number.\npub fn parse_amount(|' src/parse.rs
sed -i 's|^pub fn parse_entry(|/// One `account amount` line; an error when either part is missing or bad.\npub fn parse_entry(|' src/parse.rs
