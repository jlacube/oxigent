//! User info of URLs in library texts, shown as `***@` (errors.md "URLs in texts"; C001-NFR-003;
//! C001-T-018, Q-dod017obs-01).
//!
//! The user info is found in the text, without parsing the URL, by one of two rules:
//!
//! 1. [`mask_value`], for the `<url>` of ERR-CFG-016 (value-wide; the value is invalid by
//!    definition): everything from the end of a leading `<scheme>://`, or from the first character
//!    when the value does not start with one, up to and including the value's last `@`.
//! 2. [`mask_urls`], for every other URL of a library text (the `://` rule): the authority of each
//!    `<scheme>://` URL up to and including its last `@`.
//!
//! The text outside the replaced part is kept as it is. Output of a command or tool carried in a
//! result is not passed through either rule.

/// The masked replacement of the user info.
const MASK: &str = "***@";

/// Whether `c` may follow the first letter of a scheme.
fn scheme_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')
}

/// The byte length of a leading `<scheme>://` of `text`, if it has one.
fn leading_scheme(text: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    let (_, first) = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    for (i, c) in chars {
        if text[i..].starts_with("://") {
            return Some(i + 3);
        }
        if !scheme_char(c) {
            return None;
        }
    }
    None
}

/// Rule 1: the rejected base-URL value of ERR-CFG-016 with its user info masked value-wide.
///
/// # Examples
///
/// ```
/// use oxigent_model::url_mask::mask_value;
///
/// assert_eq!(mask_value("https://user:p@ss@api.example.com/v1"), "https://***@api.example.com/v1");
/// assert_eq!(mask_value("http//u:p@x"), "***@x");
/// assert_eq!(mask_value("127.0.0.1:8080"), "127.0.0.1:8080");
/// ```
#[must_use]
pub fn mask_value(value: &str) -> String {
    let Some(last_at) = value.rfind('@') else {
        return value.to_owned();
    };
    let start = leading_scheme(value).unwrap_or(0);
    if start > last_at {
        return value.to_owned();
    }
    format!("{}{MASK}{}", &value[..start], &value[last_at + 1..])
}

/// Rule 2: `text` with the user info of every `<scheme>://` URL masked (the `://` rule). Text
/// without `://` is returned unchanged; no generic `user:pass@` pattern is matched.
///
/// # Examples
///
/// ```
/// use oxigent_model::url_mask::mask_urls;
///
/// assert_eq!(
///     mask_urls("error sending request for url (https://user:pass@api.example.com/v1/messages)"),
///     "error sending request for url (https://***@api.example.com/v1/messages)"
/// );
/// assert_eq!(mask_urls("mail ops@example.com or git@host:repo"), "mail ops@example.com or git@host:repo");
/// ```
#[must_use]
pub fn mask_urls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut consumed = 0;
    while let Some(found) = rest.find("://") {
        let at = consumed + found;
        // The scheme runs back from `://` over scheme characters and starts with a letter.
        let before = &text[..at];
        let scheme_start = before
            .char_indices()
            .rev()
            .take_while(|&(_, c)| scheme_char(c))
            .last()
            .map(|(i, _)| i);
        let scheme_start = scheme_start.and_then(|s| {
            // Leading digits, `+`, `-` or `.` are not part of the scheme: start at its first letter.
            before[s..]
                .char_indices()
                .find(|&(_, c)| c.is_ascii_alphabetic())
                .map(|(i, _)| s + i)
        });
        let authority_start = at + 3;
        if scheme_start.is_none() {
            out.push_str(&text[consumed..authority_start]);
            consumed = authority_start;
            rest = &text[consumed..];
            continue;
        }
        let authority_len = text[authority_start..]
            .find(|c: char| matches!(c, '/' | '?' | '#') || c.is_whitespace())
            .unwrap_or(text.len() - authority_start);
        let authority_end = authority_start + authority_len;
        out.push_str(&text[consumed..authority_start]);
        let authority = &text[authority_start..authority_end];
        match authority.rfind('@') {
            Some(last_at) => {
                out.push_str(MASK);
                out.push_str(&authority[last_at + 1..]);
            }
            None => out.push_str(authority),
        }
        consumed = authority_end;
        rest = &text[consumed..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// errors.md "URLs in texts", rule 1, with its examples.
    #[test]
    fn url_mask_rule_1_masks_the_value_up_to_its_last_at() {
        for (value, shown) in [
            (
                "https://user:p@ss@api.example.com/v1",
                "https://***@api.example.com/v1",
            ),
            ("ftp://u:p q@x", "ftp://***@x"),
            ("http//u:p@x", "***@x"),
            ("http:/u:p@x", "***@x"),
            ("//u:p@x", "***@x"),
            ("u:p@h/v1?next=https://x", "***@h/v1?next=https://x"),
            ("user:p@ss@proxy.local:3128", "***@proxy.local:3128"),
            ("127.0.0.1:8080", "127.0.0.1:8080"),
            ("/v1", "/v1"),
            ("ftp://gateway.local", "ftp://gateway.local"),
            ("svn+ssh://u@h", "svn+ssh://***@h"),
            ("1http://u@h", "***@h"),
            ("", ""),
        ] {
            assert_eq!(mask_value(value), shown, "{value:?}");
        }
    }

    /// errors.md "URLs in texts", rule 2 (the `://` rule).
    #[test]
    fn url_mask_rule_2_masks_each_authority_up_to_its_last_at() {
        for (text, shown) in [
            (
                "https://user:pass@api.example.com/v1",
                "https://***@api.example.com/v1",
            ),
            (
                "connect to http://a:b@h:8080 failed; retry https://c@d?x=1#f",
                "connect to http://***@h:8080 failed; retry https://***@d?x=1#f",
            ),
            ("https://u:p@ss@host", "https://***@host"),
            ("http://host/path@x", "http://host/path@x"),
            ("ftp://x y@z", "ftp://x y@z"),
            ("(https://k@h)", "(https://***@h)"),
            (
                "no url ops@example.com git@host:repo",
                "no url ops@example.com git@host:repo",
            ),
            ("a ://u@h", "a ://u@h"),
            ("x://", "x://"),
            ("é https://ü:p@hôte/", "é https://***@hôte/"),
            ("", ""),
        ] {
            assert_eq!(mask_urls(text), shown, "{text:?}");
        }
    }
}
