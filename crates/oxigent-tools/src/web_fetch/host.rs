//! WebFetch URL and host checks (C001-T-062; C001-IF-012 §10 "Order of checks" steps 2 and 3,
//! "Refused address kinds"; C001-REQ-0612, C001-REQ-0613).
//!
//! The URL must be absolute with scheme `http` or `https` and a host the WHATWG host parser
//! accepts (the `url` crate, which also normalises IPv4 written in integer, octal or hexadecimal
//! notation). A domain host is refused when it is `localhost` (any case, trailing dot or not) or
//! has no dot; an IP literal, or a resolved address, when it is of a refused kind: loopback,
//! unspecified, link-local (the cloud metadata endpoint 169.254.169.254 included) or one of the
//! two other cloud metadata addresses, in its IPv4-mapped IPv6 form too.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use url::{Host, Url};

/// The Alibaba Cloud metadata address (in the shared address space 100.64.0.0/10).
const ALIBABA_METADATA: Ipv4Addr = Ipv4Addr::new(100, 100, 100, 200);

/// The AWS IPv6 metadata address (in fc00::/7).
const AWS_METADATA_V6: Ipv6Addr = Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254);

/// Whether `ip` is of a refused kind (C001-REQ-0612).
#[must_use]
pub fn refused(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => refused_v4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => refused_v4(v4),
            None => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
                    || v6 == AWS_METADATA_V6
            }
        },
    }
}

fn refused_v4(ip: Ipv4Addr) -> bool {
    ip.is_loopback() || ip.is_unspecified() || ip.is_link_local() || ip == ALIBABA_METADATA
}

/// A URL that passed steps 2 and 3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The parsed URL.
    pub url: Url,
    /// The host as the connection seam takes it (an IP literal without brackets).
    pub host: String,
    /// The IP literal of the host, when it is one.
    pub ip: Option<IpAddr>,
    /// The port, explicit or the scheme's default.
    pub port: u16,
}

/// Steps 2 and 3: the error text of a refused URL, else the checked URL.
///
/// # Errors
///
/// The `url_rejected` text naming the reason.
pub fn check(text: &str) -> Result<Checked, String> {
    let url = Url::parse(text)
        .map_err(|e| format!("{text} is not an absolute http or https URL ({e})."))?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(format!("{text} is not an http or https URL."));
    }
    let port = url
        .port_or_known_default()
        .ok_or_else(|| format!("{text} has no port."))?;
    let (host, ip) = match url.host() {
        None => return Err(format!("{text} has no host.")),
        Some(Host::Domain(domain)) => {
            let bare = domain.trim_end_matches('.').to_ascii_lowercase();
            if bare == "localhost" {
                return Err(format!("{text} names the local host."));
            }
            if !bare.contains('.') {
                return Err(format!("{text} names a host without a dot."));
            }
            (domain.to_owned(), None)
        }
        Some(Host::Ipv4(v4)) => (v4.to_string(), Some(IpAddr::V4(v4))),
        Some(Host::Ipv6(v6)) => (v6.to_string(), Some(IpAddr::V6(v6))),
    };
    if let Some(ip) = ip
        && refused(ip)
    {
        return Err(format!(
            "{text} names a local, link-local or cloud metadata address."
        ));
    }
    Ok(Checked {
        url,
        host,
        ip,
        port,
    })
}
