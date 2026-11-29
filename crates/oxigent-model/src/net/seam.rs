//! Connection seam (C001-ADR-009 point 2, C001-IF-012 §10 "Connection seam").
//!
//! Two operations: resolve a host name to socket addresses, and connect to one socket address.
//! The model client resolves through it (C001-ADR-001 point 7); WebFetch resolves and connects
//! through it, proxy connections included. Internal: no semver promise (C001-CON-12).

use std::io;
use std::net::SocketAddr;

use tokio::io::{AsyncRead, AsyncWrite};

use crate::seam::BoxFuture;

/// A connected byte stream.
pub trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}

/// A boxed connected stream.
pub type BoxStream = Box<dyn Stream>;

/// Name resolution and connection set-up.
pub trait Connector: Send + Sync {
    /// The socket addresses of `host` at `port`, in resolver order.
    fn resolve<'a>(
        &'a self,
        host: &'a str,
        port: u16,
    ) -> BoxFuture<'a, io::Result<Vec<SocketAddr>>>;

    /// A TCP connection to `address`; `host` is the name it was resolved from, passed for
    /// recording (C001-TS-0661).
    fn connect<'a>(
        &'a self,
        host: &'a str,
        address: SocketAddr,
    ) -> BoxFuture<'a, io::Result<BoxStream>>;
}
