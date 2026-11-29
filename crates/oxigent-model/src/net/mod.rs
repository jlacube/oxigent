//! Shared network foundation (C001-ADR-001, C001-ADR-009): the connection seam, its production
//! connector, the `test-connector` override slot and the redirect rule.

pub mod redirect;
#[doc(hidden)]
pub mod seam;
pub mod system;
#[cfg(feature = "test-connector")]
#[doc(hidden)]
pub mod test_connector;

use std::sync::Arc;

use seam::Connector;

/// The connector every model-layer lookup and WebFetch connection goes through: the installed
/// test connector when the `test-connector` feature is compiled in and one is installed, else the
/// system connector (C001-ADR-009 point 6).
#[must_use]
pub fn connector() -> Arc<dyn Connector> {
    #[cfg(feature = "test-connector")]
    if let Some(installed) = test_connector::installed() {
        return installed;
    }
    Arc::new(system::SystemConnector)
}
