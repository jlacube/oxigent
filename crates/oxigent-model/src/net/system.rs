//! Production connector: the system resolver and TCP (C001-ADR-009 point 2).

use std::io;
use std::net::SocketAddr;

use super::seam::{BoxStream, Connector};
use crate::seam::BoxFuture;

/// `tokio::net::lookup_host` and `tokio::net::TcpStream::connect`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemConnector;

impl Connector for SystemConnector {
    fn resolve<'a>(
        &'a self,
        host: &'a str,
        port: u16,
    ) -> BoxFuture<'a, io::Result<Vec<SocketAddr>>> {
        Box::pin(async move {
            // An IPv6 literal arrives with or without brackets.
            let host = host.trim_start_matches('[').trim_end_matches(']');
            Ok(tokio::net::lookup_host((host, port)).await?.collect())
        })
    }

    fn connect<'a>(
        &'a self,
        _host: &'a str,
        address: SocketAddr,
    ) -> BoxFuture<'a, io::Result<BoxStream>> {
        Box::pin(async move {
            let stream = tokio::net::TcpStream::connect(address).await?;
            Ok(Box::new(stream) as BoxStream)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn net_system_connector_resolves_and_connects() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            socket.write_all(b"hi").await.expect("write");
        });
        let connector = SystemConnector;
        let resolved = connector
            .resolve("127.0.0.1", address.port())
            .await
            .expect("resolve");
        assert_eq!(resolved, vec![address]);
        let mut stream = connector
            .connect("127.0.0.1", address)
            .await
            .expect("connect");
        let mut buf = [0u8; 2];
        stream.read_exact(&mut buf).await.expect("read");
        assert_eq!(&buf, b"hi");
        server.await.expect("server");
    }

    #[tokio::test]
    async fn net_system_connector_resolves_bracketed_ipv6_literals() {
        let resolved = SystemConnector
            .resolve("[::1]", 443)
            .await
            .expect("resolve");
        assert_eq!(
            resolved,
            vec!["[::1]:443".parse::<SocketAddr>().expect("addr")]
        );
    }
}
