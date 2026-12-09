//! The precedence function of C001-TC-015 (C001-T-017): every row of the precedence table of
//! C001-REQ-0203, empty values skipped, `CLAUDE_CODE_OAUTH_TOKEN` ignored, the missing-credential
//! result, and redaction of every secret-carrying type.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use oxigent_core::credential::{Credential, CredentialInputs, MissingCredential, resolve};
use oxigent_core::secret::Secret;
use oxigent_protocol::CredentialSource;

/// Every source set, each with its own value.
struct All {
    bearer: Secret,
    key: Secret,
    env: Vec<(String, Secret)>,
}

fn all() -> All {
    All {
        bearer: Secret::from("opt-bearer"),
        key: Secret::from("opt-key"),
        env: vec![
            (
                "ANTHROPIC_AUTH_TOKEN".to_owned(),
                Secret::from("env-bearer"),
            ),
            ("ANTHROPIC_API_KEY".to_owned(), Secret::from("env-key")),
            (
                "CLAUDE_CODE_OAUTH_TOKEN".to_owned(),
                Secret::from("oauth-ignored"),
            ),
        ],
    }
}

/// The inputs with the first `skip` sources of the precedence order removed.
fn inputs_without_first<'a>(
    a: &'a All,
    skip: usize,
    env: &'a [(String, Secret)],
) -> CredentialInputs<'a> {
    CredentialInputs {
        bearer_token: (skip < 1).then_some(&a.bearer),
        api_key: (skip < 2).then_some(&a.key),
        key_helper: (skip < 3).then_some("opt-helper"),
        env,
        settings_api_key_helper: (skip < 6).then_some("settings-helper"),
    }
}

#[test]
fn credential_each_row_of_the_precedence_table() {
    let a = all();
    let expected = [
        (
            CredentialSource::BearerTokenOption,
            Credential::BearerToken(Secret::from("opt-bearer")),
        ),
        (
            CredentialSource::ApiKeyOption,
            Credential::ApiKey(Secret::from("opt-key")),
        ),
        (
            CredentialSource::KeyHelperOption,
            Credential::KeyHelper("opt-helper".to_owned()),
        ),
        (
            CredentialSource::EnvAuthToken,
            Credential::BearerToken(Secret::from("env-bearer")),
        ),
        (
            CredentialSource::EnvApiKey,
            Credential::ApiKey(Secret::from("env-key")),
        ),
        (
            CredentialSource::SettingsApiKeyHelper,
            Credential::KeyHelper("settings-helper".to_owned()),
        ),
    ];
    for (skip, (source, credential)) in expected.into_iter().enumerate() {
        let env: Vec<(String, Secret)> = a
            .env
            .iter()
            .filter(|(k, _)| match k.as_str() {
                "ANTHROPIC_AUTH_TOKEN" => skip < 4,
                "ANTHROPIC_API_KEY" => skip < 5,
                _ => true,
            })
            .cloned()
            .collect();
        let resolved = resolve(&inputs_without_first(&a, skip, &env)).expect("a source is set");
        assert_eq!(resolved.source, source, "row {skip}");
        assert_eq!(resolved.credential, credential, "row {skip}");
    }
}

#[test]
fn credential_empty_values_count_as_not_set() {
    let empty = Secret::from("");
    let env = vec![
        ("ANTHROPIC_AUTH_TOKEN".to_owned(), Secret::from("")),
        ("ANTHROPIC_API_KEY".to_owned(), Secret::from("env-key")),
    ];
    let resolved = resolve(&CredentialInputs {
        bearer_token: Some(&empty),
        api_key: Some(&empty),
        key_helper: Some(""),
        env: &env,
        settings_api_key_helper: Some("helper"),
    })
    .expect("ANTHROPIC_API_KEY is set");
    assert_eq!(resolved.source, CredentialSource::EnvApiKey);

    // The merged environment: a later empty value (from the `env` key) unsets an earlier one.
    let overridden = vec![
        ("ANTHROPIC_API_KEY".to_owned(), Secret::from("host-key")),
        ("ANTHROPIC_API_KEY".to_owned(), Secret::from("")),
    ];
    let resolved = resolve(&CredentialInputs {
        env: &overridden,
        settings_api_key_helper: Some("helper"),
        ..CredentialInputs::default()
    })
    .expect("settings helper");
    assert_eq!(resolved.source, CredentialSource::SettingsApiKeyHelper);
}

#[test]
fn credential_oauth_token_variable_is_not_a_source() {
    let env = vec![("CLAUDE_CODE_OAUTH_TOKEN".to_owned(), Secret::from("oauth"))];
    let result = resolve(&CredentialInputs {
        env: &env,
        ..CredentialInputs::default()
    });
    assert_eq!(result, Err(MissingCredential));
}

#[test]
fn credential_no_source_gives_the_missing_credential_error() {
    assert_eq!(
        resolve(&CredentialInputs::default()),
        Err(MissingCredential)
    );
    assert_eq!(MissingCredential::CODE, "ERR-AUTH-001");
    assert_eq!(
        MissingCredential.to_string(),
        "no credential found; set an API key, a bearer token or a key helper (options), \
         ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY, or apiKeyHelper in settings"
    );
}

#[test]
fn credential_no_public_type_prints_a_secret() {
    let a = all();
    let resolved = resolve(&inputs_without_first(&a, 0, &a.env)).expect("resolved");
    let inputs = inputs_without_first(&a, 0, &a.env);
    for shown in [
        format!("{resolved:?}"),
        format!("{:?}", resolved.credential),
        format!("{inputs:?}"),
        format!("{}", a.bearer),
    ] {
        for secret in [
            "opt-bearer",
            "opt-key",
            "env-bearer",
            "env-key",
            "oauth-ignored",
        ] {
            assert!(!shown.contains(secret), "{shown} shows {secret}");
        }
    }
}

/// C001-T-018 O2 (cnd-0066, cnd-0070; C001-NFR-003): the key a helper gives goes on the session
/// scrubber's list, built before the helper ran, so a later record holding it is redacted, from
/// a dispatcher clone made before the run too.
#[tokio::test]
async fn key_helper_key_goes_on_the_scrubber_list() {
    use std::sync::{Arc, Mutex};

    use oxigent_core::credential::helper::KeyHelper;
    use oxigent_core::diagnostics::Diagnostics;
    use oxigent_core::process::shell::{HostEnv, SessionShell};
    use oxigent_protocol::{Diagnostic, DiagnosticLevel};
    use tokio_util::sync::CancellationToken;

    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = Arc::clone(&seen);
    let diagnostics = Diagnostics::new(
        Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.message.clone())),
        DiagnosticLevel::Trace,
    )
    .with_secrets(vec![Secret::from("sk-ant-option-key")]);
    let session = diagnostics.clone();
    let helper = KeyHelper::new(
        "echo sk-ant-helper-canary-42",
        "option:key_helper",
        Arc::new(SessionShell::new(None, HostEnv::from_process())),
        None,
        std::env::temp_dir(),
        diagnostics,
    );
    let key = helper.run_once(&CancellationToken::new()).await.unwrap();
    assert_eq!(key.expose(), "sk-ant-helper-canary-42");
    session.emit(
        DiagnosticLevel::Debug,
        None,
        "request with sk-ant-helper-canary-42 rejected",
    );
    assert_eq!(*seen.lock().unwrap(), ["request with [redacted] rejected"]);
}
