//! Credential resolver (C001-COMP-010, C001-REQ-0203, C001-REQ-0205, C001-REQ-0206; C001-T-017).
//!
//! Takes the session credential from the first source set to a non-empty value, in this order:
//! the bearer-token option, the API-key option, the key-helper option, `ANTHROPIC_AUTH_TOKEN`,
//! `ANTHROPIC_API_KEY`, the `apiKeyHelper` settings key. `CLAUDE_CODE_OAUTH_TOKEN` is not a
//! source. Environment values come from the merged environment (host process plus the applied
//! `env` settings key, C001-REQ-0815); the process environment is never written. Running a key
//! helper is C001-T-050's.

use std::fmt;

use oxigent_protocol::CredentialSource;

use crate::secret::Secret;

/// The environment variable of the bearer-token source.
pub const ENV_AUTH_TOKEN: &str = "ANTHROPIC_AUTH_TOKEN";
/// The environment variable of the API-key source.
pub const ENV_API_KEY: &str = "ANTHROPIC_API_KEY";

/// The credential inputs of a session start.
#[derive(Debug, Clone, Default)]
pub struct CredentialInputs<'a> {
    /// The bearer-token option.
    pub bearer_token: Option<&'a Secret>,
    /// The API-key option.
    pub api_key: Option<&'a Secret>,
    /// The key-helper option: a command whose output is the key.
    pub key_helper: Option<&'a str>,
    /// The merged environment as name and value pairs; a later pair replaces an earlier one.
    pub env: &'a [(String, Secret)],
    /// The `apiKeyHelper` settings key (C001-CAP-08).
    pub settings_api_key_helper: Option<&'a str>,
}

/// The selected credential.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credential {
    /// Sent as `authorization: Bearer` (C001-REQ-0202).
    BearerToken(Secret),
    /// Sent as `x-api-key` (C001-REQ-0201).
    ApiKey(Secret),
    /// A key helper command, run by C001-T-050; its output is the key.
    KeyHelper(String),
}

/// The credential and its source, which the init message names (C001-REQ-0205).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The credential.
    pub credential: Credential,
    /// Where it came from.
    pub source: CredentialSource,
}

/// ERR-AUTH-001: no source is set to a non-empty value (C001-REQ-0206).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingCredential;

impl MissingCredential {
    /// The stable error code.
    pub const CODE: &'static str = "ERR-AUTH-001";
}

impl fmt::Display for MissingCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "no credential found; set an API key, a bearer token or a key helper (options), \
             ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY, or apiKeyHelper in settings",
        )
    }
}

impl std::error::Error for MissingCredential {}

fn env_value<'a>(env: &'a [(String, Secret)], name: &str) -> Option<&'a Secret> {
    env.iter()
        .rev()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v)
        .filter(|v| !v.is_empty())
}

/// Selects the session credential (C001-REQ-0203).
///
/// # Errors
///
/// [`MissingCredential`] when no source is set to a non-empty value.
///
/// # Examples
///
/// ```
/// use oxigent_core::credential::{resolve, Credential, CredentialInputs};
/// use oxigent_core::secret::Secret;
/// use oxigent_protocol::CredentialSource;
///
/// let env = vec![("ANTHROPIC_API_KEY".to_owned(), Secret::from("sk-env"))];
/// let resolved = resolve(&CredentialInputs { env: &env, ..CredentialInputs::default() })?;
/// assert_eq!(resolved.source, CredentialSource::EnvApiKey);
/// assert_eq!(resolved.credential, Credential::ApiKey(Secret::from("sk-env")));
/// # Ok::<(), oxigent_core::credential::MissingCredential>(())
/// ```
pub fn resolve(inputs: &CredentialInputs<'_>) -> Result<Resolved, MissingCredential> {
    let set = |s: Option<&Secret>| s.filter(|v| !v.is_empty()).cloned();
    let helper = |s: Option<&str>| s.filter(|v| !v.is_empty()).map(str::to_owned);
    let candidates: [(CredentialSource, Option<Credential>); 6] = [
        (
            CredentialSource::BearerTokenOption,
            set(inputs.bearer_token).map(Credential::BearerToken),
        ),
        (
            CredentialSource::ApiKeyOption,
            set(inputs.api_key).map(Credential::ApiKey),
        ),
        (
            CredentialSource::KeyHelperOption,
            helper(inputs.key_helper).map(Credential::KeyHelper),
        ),
        (
            CredentialSource::EnvAuthToken,
            env_value(inputs.env, ENV_AUTH_TOKEN)
                .cloned()
                .map(Credential::BearerToken),
        ),
        (
            CredentialSource::EnvApiKey,
            env_value(inputs.env, ENV_API_KEY)
                .cloned()
                .map(Credential::ApiKey),
        ),
        (
            CredentialSource::SettingsApiKeyHelper,
            helper(inputs.settings_api_key_helper).map(Credential::KeyHelper),
        ),
    ];
    candidates
        .into_iter()
        .find_map(|(source, credential)| {
            credential.map(|credential| Resolved { credential, source })
        })
        .ok_or(MissingCredential)
}

pub mod helper;
