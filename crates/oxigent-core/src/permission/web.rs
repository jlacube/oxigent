//! WebFetch domain rules (C001-IF-011 §3; C001-REQ-0604, C001-REQ-0605; C001-T-044).
//!
//! `WebFetch(domain:<host>)` matches a call whose URL host equals `<host>`;
//! `WebFetch(domain:*.<host>)` one whose host ends with `.<host>` (not `<host>` itself); both
//! without regard to case. The host comes from the WHATWG URL parser (`url`), so user information
//! (`docs.example.test@evil.test` names `evil.test`), ports and letter case are handled as a
//! browser would; C001-T-062 brings the web tool's own parser and the same rules apply.
//!
//! No domain is approved by default: without a rule, mode or callback answer the call reaches the
//! ask outcome (C001-REQ-0603), and nothing is fetched before the engine allows it
//! (C001-REQ-0602), because the gate decides before dispatch runs the tool.

/// The lower-case host of an absolute URL; an IPv6 host without its brackets. `None` when the
/// text does not parse or has no host.
#[must_use]
pub fn url_host(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    let host = parsed.host_str()?;
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    Some(host.to_ascii_lowercase())
}

/// Whether the WebFetch specifier `spec` (`domain:<host>` or `domain:*.<host>`) matches `host`;
/// any other specifier matches nothing.
#[must_use]
pub fn domain_matches(spec: &str, host: &str) -> bool {
    let Some(domain) = spec.strip_prefix("domain:") else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    match domain.strip_prefix("*.") {
        Some(parent) => {
            let parent = parent.to_ascii_lowercase();
            !parent.is_empty()
                && host
                    .strip_suffix(&parent)
                    .is_some_and(|rest| rest.ends_with('.') && rest.len() > 1)
        }
        None => !domain.is_empty() && host == domain.to_ascii_lowercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_url_host_follows_the_whatwg_parser() {
        assert_eq!(
            url_host("http://DOCS.Example.TEST/page").as_deref(),
            Some("docs.example.test")
        );
        assert_eq!(
            url_host("http://docs.example.test:8080/p").as_deref(),
            Some("docs.example.test")
        );
        assert_eq!(
            url_host("http://docs.example.test@evil.test/p").as_deref(),
            Some("evil.test")
        );
        assert_eq!(url_host("http://[::1]:80/").as_deref(), Some("::1"));
        assert_eq!(url_host("not a url"), None);
    }
}
