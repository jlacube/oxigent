//! The report server.

// NOTE(team): the team owns the wire format, not this file.
pub struct Server {
    port: u16,
}

impl Server {
    // NOTE(owner): bind to localhost only until TLS is in place.
    pub fn new(port: u16) -> Self {
        Self { port }
    }

    pub fn port(&self) -> u16 {
        // NOTE(owner): keep this cheap; it is called per request.
        self.port
    }
}
