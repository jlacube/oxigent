//! Base-URL validation (C001-REQ-0204, C001-REQ-0236, C001-REQ-0237; ERR-CFG-016).
//!
//! The base URL is the `base_url` option, else `ANTHROPIC_BASE_URL`, an empty value counting as
//! not set, else `https://api.anthropic.com`. A chosen value that is not an absolute `http` or
//! `https` URL with a host is a configuration error naming the option or variable and the URL,
//! with no fallback to the default.

use std::fmt;

use url::Url;

use crate::proxy::{is_absolute_http_url, select_base_url};

/// The option name used in ERR-CFG-016 for the builder option.
pub const OPTION: &str = "base_url";
/// The environment variable read at session start when the option is not set.
pub const VARIABLE: &str = "ANTHROPIC_BASE_URL";

/// ERR-CFG-016: a base URL that is not an absolute `http` or `https` URL.
///
/// # Examples
///
/// ```
/// use oxigent_model::base_url;
///
/// let error = base_url::validate(base_url::OPTION, "127.0.0.1:8080").unwrap_err();
/// assert_eq!(error.to_string(), "base_url: 127.0.0.1:8080 is not an absolute http or https URL");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidBaseUrl {
    /// `base_url` or `ANTHROPIC_BASE_URL`.
    pub option: String,
    /// The rejected URL, its user info masked value-wide as `***@` (errors.md "URLs in texts",
    /// rule 1; C001-NFR-003).
    pub url: String,
}

impl InvalidBaseUrl {
    /// The stable error code.
    pub const CODE: &'static str = "ERR-CFG-016";
}

impl fmt::Display for InvalidBaseUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} is not an absolute http or https URL",
            self.option, self.url
        )
    }
}

impl std::error::Error for InvalidBaseUrl {}

/// Checks one base-URL value; `option` names its source in the error.
///
/// # Errors
///
/// [`InvalidBaseUrl`] when `value` is not an absolute `http` or `https` URL with a host.
pub fn validate(option: &str, value: &str) -> Result<Url, InvalidBaseUrl> {
    let invalid = || InvalidBaseUrl {
        option: option.to_owned(),
        url: crate::url_mask::mask_value(value),
    };
    if !is_absolute_http_url(value) {
        return Err(invalid());
    }
    Url::parse(value).map_err(|_| invalid())
}

/// The base URL of a session: the option, else `ANTHROPIC_BASE_URL` (empty counts as unset), else
/// the default, checked.
///
/// # Errors
///
/// [`InvalidBaseUrl`] naming the option or the variable that holds the rejected value.
///
/// # Examples
///
/// ```
/// use oxigent_model::base_url::resolve;
///
/// assert_eq!(resolve(None, Some("")).unwrap().as_str(), "https://api.anthropic.com/");
/// assert_eq!(resolve(None, Some("ftp://x")).unwrap_err().option, "ANTHROPIC_BASE_URL");
/// ```
pub fn resolve(option: Option<&str>, variable: Option<&str>) -> Result<Url, InvalidBaseUrl> {
    let chosen = select_base_url(option, variable);
    let source = if option.is_some_and(|v| !v.is_empty()) {
        OPTION
    } else {
        VARIABLE
    };
    validate(source, chosen)
}

/// The Messages endpoint under `base`: `{base}/v1/messages`, keeping a path prefix of the base
/// (a gateway such as `https://gateway.example.com/llm`).
///
/// # Examples
///
/// ```
/// use oxigent_model::base_url::{messages_endpoint, validate};
///
/// let base = validate("base_url", "https://gateway.example.com/llm/").unwrap();
/// assert_eq!(messages_endpoint(&base).as_str(), "https://gateway.example.com/llm/v1/messages");
/// ```
#[must_use]
pub fn messages_endpoint(base: &Url) -> Url {
    let mut endpoint = base.clone();
    let path = format!("{}/v1/messages", base.path().trim_end_matches('/'));
    endpoint.set_path(&path);
    endpoint.set_query(None);
    endpoint
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_url_rejected_forms_of_ts_02076() {
        for url in [
            "127.0.0.1:8080",
            "/v1",
            "ftp://gateway.local",
            "file:///tmp/socket",
            "http//missing-colon",
        ] {
            let error = validate(OPTION, url).expect_err(url);
            assert_eq!(error.url, url);
            assert_eq!(error.option, OPTION);
            assert!(error.to_string().contains(url));
            assert_eq!(InvalidBaseUrl::CODE, "ERR-CFG-016");
        }
        for (url, shown) in [
            ("ftp://u:p@gateway.local", "ftp://***@gateway.local"),
            ("u:p@gateway.local:8080", "***@gateway.local:8080"),
            ("http//u:p@gateway.local", "***@gateway.local"),
        ] {
            let error = validate(OPTION, url).expect_err(url);
            assert_eq!(error.url, shown);
            assert!(!format!("{error} {error:?}").contains("u:p"), "{error:?}");
        }
    }

    #[test]
    fn base_url_accepted_forms_of_ts_02077() {
        for url in [
            "http://127.0.0.1:8080",
            "https://gateway.example.com/llm",
            "HTTPS://GATEWAY.EXAMPLE.COM",
        ] {
            validate(OPTION, url).unwrap_or_else(|e| panic!("{url}: {e}"));
        }
    }

    #[test]
    fn base_url_option_over_variable_and_empty_counts_as_unset() {
        assert_eq!(
            resolve(Some("http://opt:1"), Some("ftp://bad"))
                .expect("option wins")
                .as_str(),
            "http://opt:1/"
        );
        let error = resolve(Some(""), Some("127.0.0.1:8080")).expect_err("variable checked");
        assert_eq!(
            (error.option.as_str(), error.url.as_str()),
            (VARIABLE, "127.0.0.1:8080")
        );
        let error = resolve(Some("/v1"), None).expect_err("option checked");
        assert_eq!(error.option, OPTION);
        assert_eq!(
            resolve(None, None).expect("default").as_str(),
            "https://api.anthropic.com/"
        );
    }

    #[test]
    fn base_url_endpoint_keeps_a_path_prefix() {
        let endpoint =
            |b: &str| messages_endpoint(&validate(OPTION, b).expect("valid")).to_string();
        assert_eq!(
            endpoint("https://api.anthropic.com"),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            endpoint("http://127.0.0.1:8080/"),
            "http://127.0.0.1:8080/v1/messages"
        );
        assert_eq!(
            endpoint("https://gw.example/llm"),
            "https://gw.example/llm/v1/messages"
        );
        assert_eq!(
            endpoint("https://gw.example/llm/?a=1"),
            "https://gw.example/llm/v1/messages"
        );
    }
}
