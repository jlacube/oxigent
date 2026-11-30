//! rustls client configuration (C001-ADR-001 points 2 and 3, C001-CON-19).
//!
//! Every configuration names its provider explicitly (ring) and verifies certificates through the
//! operating system's trust store (`rustls-platform-verifier`, built with the same provider). No
//! function of this crate installs a process-wide `CryptoProvider`: the host application owns that
//! global state (C001-CON-15). The same configuration serves WebFetch (C001-ADR-009).

use std::fmt;
use std::sync::Arc;

use rustls::ClientConfig;
use rustls::crypto::CryptoProvider;
use rustls::pki_types::CertificateDer;
use rustls_platform_verifier::Verifier;

/// The crypto provider of every oxigent TLS configuration: ring (C001-ADR-001).
#[must_use]
pub fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// A TLS configuration could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsError(String);

impl fmt::Display for TlsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TLS configuration failed: {}", self.0)
    }
}

impl std::error::Error for TlsError {}

/// The client configuration of one session: ring, the platform verifier, ALPN `http/1.1`
/// (requests use HTTP/1.1 in CHG-001, C001-ADR-001 point 1).
///
/// `extra_roots` adds trusted roots on top of the platform store; only the `test-connector`
/// test root uses it (C001-ADR-009 point 6).
///
/// # Errors
///
/// The provider does not support the default protocol versions, or the platform verifier cannot
/// be set up.
///
/// # Examples
///
/// ```
/// let config = oxigent_model::tls::client_config(Vec::new())?;
/// assert_eq!(config.alpn_protocols, vec![b"http/1.1".to_vec()]);
/// # Ok::<(), oxigent_model::tls::TlsError>(())
/// ```
pub fn client_config(
    extra_roots: Vec<CertificateDer<'static>>,
) -> Result<Arc<ClientConfig>, TlsError> {
    let provider = provider();
    let verifier = if extra_roots.is_empty() {
        Verifier::new(provider.clone())
    } else {
        Verifier::new_with_extra_roots(extra_roots, provider.clone())
    }
    .map_err(|e| TlsError(e.to_string()))?;
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| TlsError(e.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(config))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tls_config_names_ring_and_installs_no_process_wide_provider() {
        let config = client_config(Vec::new()).expect("builds");
        assert_eq!(config.alpn_protocols, vec![b"http/1.1".to_vec()]);
        assert!(!config.crypto_provider().cipher_suites.is_empty());
        assert!(
            CryptoProvider::get_default().is_none(),
            "building a configuration must not install a process-wide provider"
        );
    }

    #[test]
    fn tls_config_uses_the_ring_provider() {
        let config = client_config(Vec::new()).expect("builds");
        let ring = rustls::crypto::ring::default_provider();
        let names = |p: &CryptoProvider| -> Vec<String> {
            p.cipher_suites
                .iter()
                .map(|s| format!("{:?}", s.suite()))
                .collect()
        };
        assert_eq!(names(config.crypto_provider()), names(&ring));
    }
}
