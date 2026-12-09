use crate::LedgerError;

/// One parsed entry: `account amount`.
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub account: String,
    pub cents: i64,
}

pub fn parse_amount(text: &str) -> Result<i64, LedgerError> {
    let (units, cents) = text.split_once('.').unwrap_or((text, "0"));
    let units: i64 = units
        .trim()
        .parse()
        .map_err(|_| LedgerError::Parse(text.to_owned()))?;
    let cents: i64 = format!("{cents:0<2}")[..2]
        .parse()
        .map_err(|_| LedgerError::Parse(text.to_owned()))?;
    Ok(units * 100 + cents)
}

pub fn parse_entry(line: &str) -> Result<Entry, LedgerError> {
    let (account, amount) = line
        .trim()
        .split_once(' ')
        .ok_or_else(|| LedgerError::Parse(line.to_owned()))?;
    Ok(Entry {
        account: account.to_owned(),
        cents: parse_amount(amount)?,
    })
}

/// Every non-empty line of `text` as an entry, stopping at the first bad line.
///
/// # Errors
///
/// [`LedgerError::Parse`] naming the first line that is not `account amount`.
pub fn parse_all(text: &str) -> Result<Vec<Entry>, LedgerError> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_entry)
        .collect()
}

/// Whether `line` is a comment (starts with `#`).
pub fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}
