//! Workspace trust callback (C001-IF-001 §9).
//!
//! The query start asks the [`TrustHandler`] at most once (C001-T-035): when the `project` or
//! `local` source is selected, a loaded project file holds a sensitive key, no trust decision is
//! set and the trust record does not hold the folder (C001-REQ-0830). It runs on its own task; an
//! error or a panic means not trusted, with warning `trust.handler_failed` (C001-REQ-0832). Only
//! `TrustAndRemember` is written to the trust record (C001-REQ-0826).

use std::path::PathBuf;

use crate::permission::HandlerError;
use crate::tool::BoxFuture;

/// The trust handler (C001-REQ-0829, C001-REQ-0830).
pub trait TrustHandler: Send + Sync + 'static {
    /// Decides whether to trust a folder.
    fn decide(
        &self,
        request: TrustRequest,
    ) -> BoxFuture<'static, Result<TrustAnswer, HandlerError>>;
}

impl<F, Fut> TrustHandler for F
where
    F: Fn(TrustRequest) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<TrustAnswer, HandlerError>> + Send + 'static,
{
    fn decide(
        &self,
        request: TrustRequest,
    ) -> BoxFuture<'static, Result<TrustAnswer, HandlerError>> {
        Box::pin(self(request))
    }
}

/// The folder to trust and the sensitive keys its shared settings file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TrustRequest {
    /// The folder.
    pub directory: PathBuf,
    /// The sensitive settings keys found.
    pub sensitive_keys: Vec<String>,
}

impl TrustRequest {
    /// A request for `directory`.
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>, sensitive_keys: Vec<String>) -> Self {
        Self {
            directory: directory.into(),
            sensitive_keys,
        }
    }
}

/// The trust handler's answer. `TrustAndRemember` adds the folder to the trust record
/// (C001-REQ-0826); `TrustOnce` and `DoNotTrust` decide for this query only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrustAnswer {
    /// Trust for this query.
    TrustOnce,
    /// Trust and record it.
    TrustAndRemember,
    /// Do not trust.
    DoNotTrust,
}
