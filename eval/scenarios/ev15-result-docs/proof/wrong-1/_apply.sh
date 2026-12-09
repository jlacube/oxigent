# Wrong: doc comments added but they do not state the error cases.
sed -i 's|^    pub fn balance(|    /// The balance of `name`.\n    pub fn balance(|' src/account.rs
sed -i 's|^    pub fn deposit(|    /// Adds `cents`.\n    pub fn deposit(|' src/account.rs
sed -i 's|^    pub fn withdraw(|    /// Removes `cents`.\n    pub fn withdraw(|' src/account.rs
sed -i 's|^pub fn parse_amount(|/// Cents of `12.34`.\npub fn parse_amount(|' src/parse.rs
sed -i 's|^pub fn parse_entry(|/// One `account amount` line.\npub fn parse_entry(|' src/parse.rs
