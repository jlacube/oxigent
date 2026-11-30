//! Request headers and credential placement (C001-REQ-0201, C001-REQ-0202, C001-IF-014 §2).
//!
//! The selected credential goes into `x-api-key` (an API key) or `authorization: Bearer` (a
//! bearer token). Header values that carry it are marked sensitive, so `Debug` of the header map
//! never shows them, and [`Credential`] never shows its value either (C001-NFR-003). Choosing the
//! credential is `oxigent-core`'s (C001-T-017).

use std::fmt;

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue, USER_AGENT};

/// The `anthropic-version` header value (C001-IF-014 §2).
pub const ANTHROPIC_VERSION: &str = "2023-06-01";

/// The `user-agent` header value: `oxigent/<version>`.
pub const USER_AGENT_VALUE: &str = concat!("oxigent/", env!("CARGO_PKG_VERSION"));

/// The credential of a request.
///
/// # Examples
///
/// ```
/// use oxigent_model::auth::Credential;
///
/// let key = Credential::ApiKey("sk-ant-secret".to_owned());
/// assert!(!format!("{key:?}").contains("sk-ant-secret"));
/// ```
#[derive(Clone, PartialEq, Eq)]
pub enum Credential {
    /// Sent as `x-api-key` (C001-REQ-0201).
    ApiKey(String),
    /// Sent as `authorization: Bearer <token>` (C001-REQ-0202).
    BearerToken(String),
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiKey(_) => f.write_str("ApiKey(<redacted>)"),
            Self::BearerToken(_) => f.write_str("BearerToken(<redacted>)"),
        }
    }
}

/// A credential that cannot be a header value (it holds a control character or a non-ASCII
/// byte). The value is not shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidCredential;

impl fmt::Display for InvalidCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the credential holds a character that a header value cannot carry")
    }
}

impl std::error::Error for InvalidCredential {}

/// The headers of every Messages API request: `anthropic-version`, `content-type`, `accept`,
/// `user-agent` and the credential, marked sensitive. No `anthropic-beta` header (C001-REQ-1003).
///
/// # Errors
///
/// [`InvalidCredential`] when the credential cannot be a header value.
///
/// # Examples
///
/// ```
/// use oxigent_model::auth::{headers, Credential};
///
/// let map = headers(&Credential::BearerToken("tok".to_owned()))?;
/// assert_eq!(map["authorization"], "Bearer tok");
/// assert!(map["authorization"].is_sensitive());
/// # Ok::<(), oxigent_model::auth::InvalidCredential>(())
/// ```
pub fn headers(credential: &Credential) -> Result<HeaderMap, InvalidCredential> {
    let mut map = HeaderMap::new();
    map.insert(
        "anthropic-version",
        HeaderValue::from_static(ANTHROPIC_VERSION),
    );
    map.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    map.insert(ACCEPT, HeaderValue::from_static("text/event-stream"));
    map.insert(USER_AGENT, HeaderValue::from_static(USER_AGENT_VALUE));
    let (name, value) = match credential {
        Credential::ApiKey(key) => ("x-api-key", key.clone()),
        Credential::BearerToken(token) => (AUTHORIZATION.as_str(), format!("Bearer {token}")),
    };
    let mut value = HeaderValue::from_str(&value).map_err(|_| InvalidCredential)?;
    value.set_sensitive(true);
    map.insert(name, value);
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_api_key_goes_to_x_api_key() {
        let map = headers(&Credential::ApiKey("sk-ant-api-secret".to_owned())).expect("valid");
        assert_eq!(map["x-api-key"], "sk-ant-api-secret");
        assert!(map["x-api-key"].is_sensitive());
        assert!(map.get(AUTHORIZATION).is_none());
    }

    #[test]
    fn auth_bearer_token_goes_to_authorization() {
        let map = headers(&Credential::BearerToken("oauth-secret".to_owned())).expect("valid");
        assert_eq!(map[AUTHORIZATION], "Bearer oauth-secret");
        assert!(map[AUTHORIZATION].is_sensitive());
        assert!(map.get("x-api-key").is_none());
    }

    #[test]
    fn auth_fixed_headers() {
        let map = headers(&Credential::ApiKey("k".to_owned())).expect("valid");
        assert_eq!(map["anthropic-version"], "2023-06-01");
        assert_eq!(map[CONTENT_TYPE], "application/json");
        assert_eq!(map[ACCEPT], "text/event-stream");
        assert!(
            map[USER_AGENT]
                .to_str()
                .expect("ascii")
                .starts_with("oxigent/")
        );
        assert!(map.get("anthropic-beta").is_none());
    }

    #[test]
    fn auth_secrets_never_appear_in_debug() {
        for credential in [
            Credential::ApiKey("sk-ant-api-secret".to_owned()),
            Credential::BearerToken("oauth-secret".to_owned()),
        ] {
            let map = headers(&credential).expect("valid");
            for shown in [format!("{map:?}"), format!("{credential:?}")] {
                assert!(!shown.contains("secret"), "{shown}");
            }
        }
    }

    #[test]
    fn auth_a_credential_with_a_newline_is_refused_without_showing_it() {
        let error = headers(&Credential::ApiKey("sk\nsecret".to_owned())).expect_err("invalid");
        assert!(!error.to_string().contains("secret"));
    }
}
