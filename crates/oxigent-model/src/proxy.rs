//! Proxy rule function (C001-IF-014 §2, C001-ADR-001 point 4, C001-ADR-009 point 4).
//!
//! One function reads the proxy variables of the session's merged environment (host process
//! environment read at query start, merged with the applied `env` settings key) and gives the
//! proxy for each URL, or ERR-CFG-021 for a value that is not an absolute `http` or `https` URL.
//! The model client and WebFetch's opt-in path share it, so every evaluation of the same values
//! gives the same outcome (C001-REQ-0239, C001-REQ-0240, C001-REQ-0634). It never reads or writes
//! the process environment itself (C001-REQ-0816).

use std::collections::BTreeMap;
use std::fmt;

use url::Url;

/// The proxy URL variables in the order of the value check (C001-IF-014 §2 "Checked values").
pub const CHECKED_VARIABLES: [&str; 4] = ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"];

/// The default Messages API base URL (C001-REQ-0204).
pub const DEFAULT_BASE_URL: &str = "https://api.anthropic.com";

/// ERR-CFG-021: a proxy variable holds a value that is not an absolute `http` or `https` URL.
///
/// It names the variable as it is set and never shows the value, which can hold credentials
/// (C001-NFR-003): neither [`Display`](fmt::Display) nor [`Debug`] contains it. It is never
/// retried and no request is sent (C001-IF-014 §7).
///
/// # Examples
///
/// ```
/// use oxigent_model::proxy::{ProxyRules, UnsupportedProxyValue};
///
/// let env = [("https_proxy", "socks5://user:secret@127.0.0.1:1080")];
/// let error: UnsupportedProxyValue = ProxyRules::evaluate(env).unwrap_err();
/// assert_eq!(error.variable(), "https_proxy");
/// assert!(!error.to_string().contains("secret"));
/// assert!(!error.is_retryable());
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct UnsupportedProxyValue {
    variable: String,
}

impl UnsupportedProxyValue {
    /// The stable error code.
    pub const CODE: &'static str = "ERR-CFG-021";

    /// The rejected variable, as it is set (for example `https_proxy`).
    #[must_use]
    pub fn variable(&self) -> &str {
        &self.variable
    }

    /// Always false: the error is a configuration error (C001-IF-014 §7).
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        false
    }
}

impl fmt::Display for UnsupportedProxyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: the value is not an http or https URL",
            self.variable
        )
    }
}

impl fmt::Debug for UnsupportedProxyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnsupportedProxyValue")
            .field("code", &Self::CODE)
            .field("variable", &self.variable)
            .finish_non_exhaustive()
    }
}

impl std::error::Error for UnsupportedProxyValue {}

/// Whether `value` is an absolute URL with the scheme `http` or `https` (any letter case) and a
/// host: the rule of C001-REQ-0237, shared by the base URL and the proxy values.
///
/// # Examples
///
/// ```
/// use oxigent_model::proxy::is_absolute_http_url;
///
/// assert!(is_absolute_http_url("HTTP://proxy.local:3128/"));
/// assert!(!is_absolute_http_url("proxy.local:3128"));
/// assert!(!is_absolute_http_url("socks5://127.0.0.1:1080"));
/// ```
#[must_use]
pub fn is_absolute_http_url(value: &str) -> bool {
    parse_http_url(value).is_some()
}

fn parse_http_url(value: &str) -> Option<Url> {
    let url = Url::parse(value).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host().is_some()).then_some(url)
}

/// The base URL to send requests to (C001-REQ-0204): the option, else `ANTHROPIC_BASE_URL`, an
/// empty value counting as not set, else [`DEFAULT_BASE_URL`]. Checking the chosen value is the
/// caller's (ERR-CFG-016, C001-REQ-0236, C001-REQ-0237).
///
/// # Examples
///
/// ```
/// use oxigent_model::proxy::{select_base_url, DEFAULT_BASE_URL};
///
/// assert_eq!(select_base_url(Some(""), Some("http://gw")), "http://gw");
/// assert_eq!(select_base_url(None, Some("")), DEFAULT_BASE_URL);
/// ```
#[must_use]
pub fn select_base_url<'a>(option: Option<&'a str>, variable: Option<&'a str>) -> &'a str {
    option
        .filter(|v| !v.is_empty())
        .or_else(|| variable.filter(|v| !v.is_empty()))
        .unwrap_or(DEFAULT_BASE_URL)
}

/// One `NO_PROXY` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Exclusion {
    /// `*`: every host.
    All,
    /// A host name, IP literal or domain suffix, lower case, without a leading dot.
    Host(String),
}

/// The checked proxy rules of one merged environment.
///
/// # Examples
///
/// ```
/// use oxigent_model::proxy::ProxyRules;
/// use url::Url;
///
/// let rules = ProxyRules::evaluate([
///     ("HTTPS_PROXY", "http://proxy.corp:8080"),
///     ("NO_PROXY", ".internal,localhost"),
/// ])?;
/// let api = Url::parse("https://api.anthropic.com/v1/messages").unwrap();
/// assert_eq!(rules.proxy_for(&api).map(Url::as_str), Some("http://proxy.corp:8080/"));
/// let internal = Url::parse("https://git.internal/x").unwrap();
/// assert!(rules.proxy_for(&internal).is_none());
/// # Ok::<(), oxigent_model::proxy::UnsupportedProxyValue>(())
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct ProxyRules {
    https: Option<Url>,
    http: Option<Url>,
    exclusions: Vec<Exclusion>,
}

impl fmt::Debug for ProxyRules {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Proxy URLs can hold credentials (C001-NFR-003): show only whether each is set.
        f.debug_struct("ProxyRules")
            .field("https", &self.https.is_some())
            .field("http", &self.http.is_some())
            .field("exclusions", &self.exclusions.len())
            .finish()
    }
}

impl ProxyRules {
    /// No proxy for any URL.
    #[must_use]
    pub fn none() -> Self {
        Self {
            https: None,
            http: None,
            exclusions: Vec::new(),
        }
    }

    /// Evaluates the proxy variables of a merged environment (name, value pairs; other
    /// variables are ignored, a later pair with the same name replaces an earlier one).
    ///
    /// Every non-empty value of [`CHECKED_VARIABLES`] is checked in that order, also one that the
    /// case rule hides behind its lower-case counterpart; `NO_PROXY` holds no URL and is not
    /// checked, and it exempts no value. Then the lower-case name wins over the upper-case one,
    /// and an empty value counts as not set.
    ///
    /// # Errors
    ///
    /// [`UnsupportedProxyValue`] naming the first rejected variable.
    pub fn evaluate<K, V>(
        env: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Self, UnsupportedProxyValue>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut vars: BTreeMap<&'static str, String> = BTreeMap::new();
        for (k, v) in env {
            if let Some(name) = CHECKED_VARIABLES
                .iter()
                .chain(&["NO_PROXY", "no_proxy"])
                .find(|n| **n == k.as_ref())
            {
                vars.insert(name, v.as_ref().to_owned());
            }
        }
        let value = |name: &str| vars.get(name).map(String::as_str).filter(|v| !v.is_empty());
        let mut parsed: BTreeMap<&str, Url> = BTreeMap::new();
        for name in CHECKED_VARIABLES {
            if let Some(v) = value(name) {
                let url = parse_http_url(v).ok_or_else(|| UnsupportedProxyValue {
                    variable: name.to_owned(),
                })?;
                parsed.insert(name, url);
            }
        }
        let pick =
            |lower: &str, upper: &str| parsed.get(lower).or_else(|| parsed.get(upper)).cloned();
        let no_proxy = value("no_proxy")
            .or_else(|| value("NO_PROXY"))
            .unwrap_or("");
        Ok(Self {
            https: pick("https_proxy", "HTTPS_PROXY"),
            http: pick("http_proxy", "HTTP_PROXY"),
            exclusions: parse_no_proxy(no_proxy),
        })
    }

    /// The proxy for a request to `url`: `HTTPS_PROXY` for `https`, `HTTP_PROXY` for `http`,
    /// none when the variable is unset or `NO_PROXY` excludes the host.
    #[must_use]
    pub fn proxy_for(&self, url: &Url) -> Option<&Url> {
        let proxy = match url.scheme() {
            "https" => self.https.as_ref(),
            "http" => self.http.as_ref(),
            _ => None,
        }?;
        let host = url.host_str()?;
        (!self.excludes(host)).then_some(proxy)
    }

    /// Whether `NO_PROXY` excludes `host`: `*`, the host itself, or a domain suffix of it
    /// (`example.com` and `.example.com` both exclude `api.example.com`). Matching ignores letter
    /// case; brackets of an IPv6 literal are ignored.
    #[must_use]
    pub fn excludes(&self, host: &str) -> bool {
        let host = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim_end_matches('.')
            .to_ascii_lowercase();
        self.exclusions.iter().any(|e| match e {
            Exclusion::All => true,
            Exclusion::Host(entry) => {
                host == *entry
                    || host
                        .strip_suffix(entry.as_str())
                        .is_some_and(|rest| rest.ends_with('.'))
            }
        })
    }
}

fn parse_no_proxy(value: &str) -> Vec<Exclusion> {
    value
        .split(',')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .map(|e| {
            if e == "*" {
                Exclusion::All
            } else {
                let host = e
                    .trim_start_matches('.')
                    .trim_start_matches('[')
                    .trim_end_matches(']')
                    .trim_end_matches('.')
                    .to_ascii_lowercase();
                Exclusion::Host(host)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(env: &[(&str, &str)]) -> Result<ProxyRules, UnsupportedProxyValue> {
        ProxyRules::evaluate(env.iter().copied())
    }

    fn url(s: &str) -> Url {
        Url::parse(s).expect("test URL")
    }

    fn proxy(rules: &ProxyRules, target: &str) -> Option<String> {
        rules.proxy_for(&url(target)).map(|u| u.as_str().to_owned())
    }

    #[test]
    fn proxy_accepted_value_forms() {
        for value in [
            "http://127.0.0.1:3128",
            "https://proxy.local",
            "HTTP://PROXY.LOCAL:8080",
            "http://user:secret@proxy.local:3128/",
            "http://proxy.local/path",
            "http://[::1]:3128",
        ] {
            let rules = eval(&[("HTTPS_PROXY", value)]).unwrap_or_else(|e| panic!("{value}: {e}"));
            assert!(
                proxy(&rules, "https://api.anthropic.com").is_some(),
                "{value}"
            );
        }
    }

    #[test]
    fn proxy_rejected_value_forms_name_the_variable_and_hide_the_value() {
        for value in [
            "socks5://127.0.0.1:1080",
            "socks5h://user:secret@host:1080",
            "ftp://proxy.local",
            "proxy.local:3128",
            "127.0.0.1:3128",
            "not a url",
            "http://",
            "file:///tmp/proxy",
        ] {
            for variable in CHECKED_VARIABLES {
                let error = eval(&[(variable, value)]).expect_err(value);
                assert_eq!(error.variable(), variable, "{value}");
                assert!(!error.is_retryable());
                assert_eq!(
                    error.to_string(),
                    format!("{variable}: the value is not an http or https URL")
                );
                for shown in [error.to_string(), format!("{error:?}")] {
                    assert!(!shown.contains(value), "{shown} shows {value}");
                    assert!(!shown.contains("secret"), "{shown}");
                }
            }
        }
    }

    #[test]
    fn proxy_first_rejected_variable_in_check_order() {
        let all_bad = [
            ("http_proxy", "socks5://a"),
            ("HTTP_PROXY", "socks5://b"),
            ("https_proxy", "socks5://c"),
            ("HTTPS_PROXY", "socks5://d"),
        ];
        assert_eq!(eval(&all_bad).expect_err("bad").variable(), "HTTPS_PROXY");
        assert_eq!(
            eval(&all_bad[..3]).expect_err("bad").variable(),
            "https_proxy"
        );
        assert_eq!(
            eval(&all_bad[..2]).expect_err("bad").variable(),
            "HTTP_PROXY"
        );
        assert_eq!(
            eval(&all_bad[..1]).expect_err("bad").variable(),
            "http_proxy"
        );
    }

    #[test]
    fn proxy_a_hidden_upper_case_value_is_still_checked() {
        // https_proxy wins the case rule, but HTTPS_PROXY is checked first and rejected.
        let error = eval(&[
            ("https_proxy", "http://good:1"),
            ("HTTPS_PROXY", "proxy.local:3128"),
        ])
        .expect_err("hidden value checked");
        assert_eq!(error.variable(), "HTTPS_PROXY");
    }

    #[test]
    fn proxy_no_proxy_exempts_no_value() {
        for no_proxy in ["*", "api.anthropic.com", ".anthropic.com"] {
            let error =
                eval(&[("NO_PROXY", no_proxy), ("HTTP_PROXY", "socks5://x")]).expect_err(no_proxy);
            assert_eq!(error.variable(), "HTTP_PROXY");
        }
    }

    #[test]
    fn proxy_lower_case_wins_and_empty_counts_as_unset() {
        let rules = eval(&[
            ("HTTPS_PROXY", "http://upper:1"),
            ("https_proxy", "http://lower:2"),
        ])
        .expect("valid");
        assert_eq!(
            proxy(&rules, "https://a.example").as_deref(),
            Some("http://lower:2/")
        );

        let rules = eval(&[("HTTPS_PROXY", "http://upper:1"), ("https_proxy", "")]).expect("valid");
        assert_eq!(
            proxy(&rules, "https://a.example").as_deref(),
            Some("http://upper:1/")
        );

        let rules = eval(&[("HTTPS_PROXY", ""), ("HTTP_PROXY", "")]).expect("empty is unset");
        assert_eq!(rules, ProxyRules::none());
    }

    #[test]
    fn proxy_variable_per_url_scheme() {
        let rules = eval(&[
            ("HTTPS_PROXY", "http://tls-proxy:1"),
            ("HTTP_PROXY", "http://plain-proxy:2"),
        ])
        .expect("valid");
        assert_eq!(
            proxy(&rules, "https://a.example").as_deref(),
            Some("http://tls-proxy:1/")
        );
        assert_eq!(
            proxy(&rules, "http://a.example").as_deref(),
            Some("http://plain-proxy:2/")
        );
        let only_http = eval(&[("HTTP_PROXY", "http://plain-proxy:2")]).expect("valid");
        assert!(proxy(&only_http, "https://a.example").is_none());
    }

    #[test]
    fn proxy_no_proxy_hosts_suffixes_and_star() {
        let rules = eval(&[
            ("HTTPS_PROXY", "http://p:1"),
            (
                "no_proxy",
                " example.com , .corp.internal,10.0.0.5,[::1],localhost ",
            ),
        ])
        .expect("valid");
        for direct in [
            "https://example.com",
            "https://api.example.com",
            "https://API.EXAMPLE.COM.",
            "https://a.corp.internal",
            "https://corp.internal",
            "https://10.0.0.5",
            "https://[::1]:8443",
            "https://localhost",
        ] {
            assert!(proxy(&rules, direct).is_none(), "{direct} is excluded");
        }
        for proxied in [
            "https://notexample.com",
            "https://example.com.evil.net",
            "https://10.0.0.50",
            "https://api.anthropic.com",
        ] {
            assert!(proxy(&rules, proxied).is_some(), "{proxied} uses the proxy");
        }
        let star = eval(&[("HTTPS_PROXY", "http://p:1"), ("NO_PROXY", "*")]).expect("valid");
        assert!(proxy(&star, "https://api.anthropic.com").is_none());
        let lower_wins = eval(&[
            ("HTTPS_PROXY", "http://p:1"),
            ("NO_PROXY", "*"),
            ("no_proxy", "x.test"),
        ])
        .expect("valid");
        assert!(proxy(&lower_wins, "https://api.anthropic.com").is_some());
    }

    #[test]
    fn proxy_merged_env_key_entries_count_like_process_values() {
        // The caller merges the host environment with the `env` settings key; a later pair with
        // the same name (the settings value) replaces the earlier one.
        let host = [("HTTPS_PROXY", "http://host-proxy:1")];
        let settings = [("HTTPS_PROXY", "http://settings-proxy:2")];
        let rules = ProxyRules::evaluate(host.iter().chain(settings.iter()).copied()).expect("ok");
        assert_eq!(
            proxy(&rules, "https://api.anthropic.com").as_deref(),
            Some("http://settings-proxy:2/")
        );
        let bad_settings = [("HTTPS_PROXY", "proxy.local:3128")];
        let error = ProxyRules::evaluate(host.iter().chain(bad_settings.iter()).copied())
            .expect_err("settings value checked");
        assert_eq!(error.variable(), "HTTPS_PROXY");
    }

    #[test]
    fn proxy_every_later_evaluation_gives_the_same_error() {
        let env = [("https_proxy", "socks5://127.0.0.1:1080")];
        let first = ProxyRules::evaluate(env).expect_err("rejected");
        // A changed merged environment that keeps the rejected value: same error again.
        let changed = [
            ("https_proxy", "socks5://127.0.0.1:1080"),
            ("NO_PROXY", "*"),
            ("OTHER", "x"),
        ];
        let second = ProxyRules::evaluate(changed).expect_err("rejected again");
        assert_eq!(first, second);
        let third = ProxyRules::evaluate(env).expect_err("rejected again");
        assert_eq!(first, third);
    }

    #[test]
    fn proxy_other_variables_are_ignored() {
        let rules =
            eval(&[("ALL_PROXY", "socks5://x"), ("https_Proxy", "nonsense")]).expect("ignored");
        assert_eq!(rules, ProxyRules::none());
    }

    #[test]
    fn proxy_base_url_selection() {
        assert_eq!(
            select_base_url(Some("http://opt"), Some("http://env")),
            "http://opt"
        );
        assert_eq!(select_base_url(None, Some("http://env")), "http://env");
        assert_eq!(select_base_url(Some(""), Some("")), DEFAULT_BASE_URL);
        assert_eq!(select_base_url(None, None), DEFAULT_BASE_URL);
    }

    #[test]
    fn proxy_debug_of_rules_hides_urls() {
        let rules = eval(&[("HTTPS_PROXY", "http://user:secret@p:1")]).expect("valid");
        assert!(!format!("{rules:?}").contains("secret"));
    }
}
