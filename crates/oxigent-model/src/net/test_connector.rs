//! Test connector (C001-ADR-009 point 6), compiled only with the non-default feature
//! `test-connector`; release builds never contain it.
//!
//! A process-wide override slot holds a [`RecordingConnector`]: SDK integration tests install one
//! with [`install`]; a test build of the `oxigent` binary reads the JSON table named by
//! `OXIGENT_TEST_CONNECTOR` once. The connector resolves names from a fixed table, maps test
//! addresses to local servers, records every lookup and connection attempt, and refuses every
//! connection that is not mapped.

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use serde::Deserialize;

use super::seam::{BoxStream, Connector};
use crate::seam::BoxFuture;

/// The variable a test build of the binary reads, once, for the path of its JSON table.
pub const ENV_VARIABLE: &str = "OXIGENT_TEST_CONNECTOR";

/// What a recorded attempt was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A name lookup.
    Lookup,
    /// A connection attempt.
    Connect,
}

/// One recorded lookup or connection attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Lookup or connection.
    pub kind: Kind,
    /// The host name passed in.
    pub host: String,
    /// The port asked for.
    pub port: u16,
    /// The addresses a lookup returned, or the address a connection targeted.
    pub addresses: Vec<SocketAddr>,
    /// Whether the table allowed it.
    pub allowed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(default)]
    hosts: HashMap<String, Vec<IpAddr>>,
    #[serde(default)]
    routes: HashMap<SocketAddr, SocketAddr>,
    #[serde(default)]
    root_certificate_pem: Option<String>,
}

/// A connector that resolves from a fixed table, routes test addresses to local servers and
/// records everything.
///
/// # Examples
///
/// ```
/// use oxigent_model::net::test_connector::RecordingConnector;
///
/// let connector = RecordingConnector::from_json(r#"{
///     "hosts": {"docs.example.test": ["192.0.2.10"]},
///     "routes": {"192.0.2.10:443": "127.0.0.1:41443"}
/// }"#)?;
/// assert!(connector.records().is_empty());
/// # Ok::<(), String>(())
/// ```
#[derive(Debug, Default)]
pub struct RecordingConnector {
    hosts: HashMap<String, Vec<IpAddr>>,
    routes: HashMap<SocketAddr, SocketAddr>,
    roots: Vec<CertificateDer<'static>>,
    records: Mutex<Vec<Record>>,
}

impl RecordingConnector {
    /// An empty table: every lookup of a name fails and every connection is refused.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Maps `host` (any letter case) to `addresses`.
    #[must_use]
    pub fn host(mut self, host: &str, addresses: &[IpAddr]) -> Self {
        self.hosts
            .insert(host.to_ascii_lowercase(), addresses.to_vec());
        self
    }

    /// Routes connections to `test_address` to the local server at `server`.
    #[must_use]
    pub fn route(mut self, test_address: SocketAddr, server: SocketAddr) -> Self {
        self.routes.insert(test_address, server);
        self
    }

    /// Adds a trusted test root certificate from PEM text.
    ///
    /// # Errors
    ///
    /// The text holds no PEM certificate.
    pub fn root_certificate_pem(mut self, pem: &str) -> Result<Self, String> {
        let certificate = CertificateDer::from_pem_slice(pem.as_bytes())
            .map_err(|e| format!("test root certificate: {e}"))?;
        self.roots.push(certificate);
        Ok(self)
    }

    /// A connector from the JSON table format of `OXIGENT_TEST_CONNECTOR`: `hosts` (name to
    /// addresses), `routes` (`"address:port"` to `"local address:port"`) and an optional
    /// `root_certificate_pem`.
    ///
    /// # Errors
    ///
    /// Invalid JSON, an unknown field, or an unreadable certificate.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let table: Table =
            serde_json::from_str(text).map_err(|e| format!("test connector table: {e}"))?;
        let mut connector = Self::new();
        for (host, addresses) in &table.hosts {
            connector = connector.host(host, addresses);
        }
        connector.routes = table.routes;
        if let Some(pem) = &table.root_certificate_pem {
            connector = connector.root_certificate_pem(pem)?;
        }
        Ok(connector)
    }

    /// Every lookup and connection attempt so far, in order.
    #[must_use]
    pub fn records(&self) -> Vec<Record> {
        self.lock().clone()
    }

    /// The test root certificates, added to the TLS configuration (C001-ADR-001 point 3).
    #[must_use]
    pub fn root_certificates(&self) -> Vec<CertificateDer<'static>> {
        self.roots.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Record>> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn record(&self, record: Record) {
        self.lock().push(record);
    }
}

impl Connector for RecordingConnector {
    fn resolve<'a>(
        &'a self,
        host: &'a str,
        port: u16,
    ) -> BoxFuture<'a, io::Result<Vec<SocketAddr>>> {
        Box::pin(async move {
            let bare = host.trim_start_matches('[').trim_end_matches(']');
            let addresses: Option<Vec<SocketAddr>> = match bare.parse::<IpAddr>() {
                Ok(ip) => Some(vec![SocketAddr::new(ip, port)]),
                Err(_) => self
                    .hosts
                    .get(&bare.trim_end_matches('.').to_ascii_lowercase())
                    .map(|ips| ips.iter().map(|ip| SocketAddr::new(*ip, port)).collect()),
            };
            self.record(Record {
                kind: Kind::Lookup,
                host: host.to_owned(),
                port,
                addresses: addresses.clone().unwrap_or_default(),
                allowed: addresses.is_some(),
            });
            addresses.ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("test connector: {host} is not in the table"),
                )
            })
        })
    }

    fn connect<'a>(
        &'a self,
        host: &'a str,
        address: SocketAddr,
    ) -> BoxFuture<'a, io::Result<BoxStream>> {
        Box::pin(async move {
            let server = self.routes.get(&address).copied();
            self.record(Record {
                kind: Kind::Connect,
                host: host.to_owned(),
                port: address.port(),
                addresses: vec![address],
                allowed: server.is_some(),
            });
            let Some(server) = server else {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("test connector: connection to {address} ({host}) refused"),
                ));
            };
            let stream = tokio::net::TcpStream::connect(server).await?;
            Ok(Box::new(stream) as BoxStream)
        })
    }
}

fn slot() -> &'static Mutex<Option<Arc<RecordingConnector>>> {
    static SLOT: OnceLock<Mutex<Option<Arc<RecordingConnector>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(from_env()))
}

/// The table named by `OXIGENT_TEST_CONNECTOR`, read once when the slot is first used. A table
/// that cannot be read installs a connector that refuses everything, so a test never reaches the
/// network by mistake.
fn from_env() -> Option<Arc<RecordingConnector>> {
    let path = std::env::var_os(ENV_VARIABLE)?;
    let connector = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|text| RecordingConnector::from_json(&text))
        .unwrap_or_default();
    Some(Arc::new(connector))
}

/// Installs `connector` process-wide; it serves every later lookup and connection.
pub fn install(connector: Arc<RecordingConnector>) {
    *slot().lock().unwrap_or_else(PoisonError::into_inner) = Some(connector);
}

/// Removes the installed connector; the system connector serves again.
pub fn uninstall() {
    *slot().lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// The installed recording connector, if any.
#[must_use]
pub fn installed_recording() -> Option<Arc<RecordingConnector>> {
    slot()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The installed connector as a [`Connector`], if any.
#[must_use]
pub fn installed() -> Option<Arc<dyn Connector>> {
    installed_recording().map(|c| c as Arc<dyn Connector>)
}
