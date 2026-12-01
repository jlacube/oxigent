//! Recording permission and trust handlers with scripted answers (C001-T-021).
//!
//! The permission handler implements the public `PermissionHandler` trait of `oxigent`, completed
//! by C001-T-045 (its requests carry the suggestions, the blocked path and the decision reason);
//! its self-test re-runs against that trait. The trust handler implements the public
//! `TrustHandler` trait, wired into the query start by C001-T-035.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use oxigent::{
    BoxFuture, HandlerError, PermissionDecision, PermissionHandler, PermissionRequest, TrustAnswer,
    TrustHandler, TrustRequest,
};

/// A scripted handler answer: a decision or a handler error with this text.
pub type Scripted<T> = Result<T, String>;

#[derive(Debug)]
struct Script<Req, Ans> {
    answers: VecDeque<Scripted<Ans>>,
    fallback: Scripted<Ans>,
    calls: Vec<Req>,
}

impl<Req: Clone, Ans: Clone> Script<Req, Ans> {
    fn answer(&mut self, request: Req) -> Scripted<Ans> {
        self.calls.push(request);
        self.answers
            .pop_front()
            .unwrap_or_else(|| self.fallback.clone())
    }
}

/// A permission handler that answers from a script and records every request.
#[derive(Debug, Clone)]
pub struct RecordingPermissionHandler {
    script: Arc<Mutex<Script<PermissionRequest, PermissionDecision>>>,
}

impl RecordingPermissionHandler {
    /// A handler whose answer, once the script is used up, is `fallback`.
    #[must_use]
    pub fn new(fallback: Scripted<PermissionDecision>) -> Self {
        Self {
            script: Arc::new(Mutex::new(Script {
                answers: VecDeque::new(),
                fallback,
                calls: Vec::new(),
            })),
        }
    }

    /// Appends one scripted answer.
    #[must_use]
    pub fn then(self, answer: Scripted<PermissionDecision>) -> Self {
        self.lock().answers.push_back(answer);
        self
    }

    /// The requests received, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<PermissionRequest> {
        self.lock().calls.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Script<PermissionRequest, PermissionDecision>> {
        self.script.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl PermissionHandler for RecordingPermissionHandler {
    fn decide(
        &self,
        request: PermissionRequest,
    ) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>> {
        let answer = self.lock().answer(request);
        Box::pin(async move { answer.map_err(HandlerError::new) })
    }
}

/// A trust handler that answers from a script and records every request.
#[derive(Debug, Clone)]
pub struct RecordingTrustHandler {
    script: Arc<Mutex<Script<TrustRequest, TrustAnswer>>>,
}

impl RecordingTrustHandler {
    /// A handler whose answer, once the script is used up, is `fallback`.
    #[must_use]
    pub fn new(fallback: Scripted<TrustAnswer>) -> Self {
        Self {
            script: Arc::new(Mutex::new(Script {
                answers: VecDeque::new(),
                fallback,
                calls: Vec::new(),
            })),
        }
    }

    /// Appends one scripted answer.
    #[must_use]
    pub fn then(self, answer: Scripted<TrustAnswer>) -> Self {
        self.lock().answers.push_back(answer);
        self
    }

    /// The requests received, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<TrustRequest> {
        self.lock().calls.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Script<TrustRequest, TrustAnswer>> {
        self.script.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl TrustHandler for RecordingTrustHandler {
    fn decide(
        &self,
        request: TrustRequest,
    ) -> BoxFuture<'static, Result<TrustAnswer, HandlerError>> {
        let answer = self.lock().answer(request);
        Box::pin(async move { answer.map_err(HandlerError::new) })
    }
}

#[cfg(test)]
mod tests {
    use oxigent::SessionId;
    use serde_json::json;

    use super::*;

    #[tokio::test]
    async fn handlers_permission_script_then_fallback_and_call_log() {
        let handler = RecordingPermissionHandler::new(Ok(PermissionDecision::deny("default no")))
            .then(Ok(PermissionDecision::allow()))
            .then(Err("handler crashed".to_owned()));
        let session = SessionId::new_random();
        let request =
            |id: &str| PermissionRequest::new("Bash", json!({"command": "ls"}), id, session);
        assert_eq!(
            handler.decide(request("t1")).await.expect("allow"),
            PermissionDecision::allow()
        );
        assert_eq!(
            handler
                .decide(request("t2"))
                .await
                .expect_err("error")
                .to_string(),
            "handler crashed"
        );
        assert_eq!(
            handler.decide(request("t3")).await.expect("fallback"),
            PermissionDecision::deny("default no")
        );
        let ids: Vec<String> = handler.calls().into_iter().map(|r| r.tool_use_id).collect();
        assert_eq!(ids, ["t1", "t2", "t3"]);
    }

    #[tokio::test]
    async fn handlers_trust_script_then_fallback_and_call_log() {
        let handler = RecordingTrustHandler::new(Ok(TrustAnswer::DoNotTrust))
            .then(Ok(TrustAnswer::TrustOnce));
        let request = TrustRequest::new("/repo", vec!["apiKeyHelper".to_owned()]);
        assert_eq!(
            handler.decide(request.clone()).await.expect("once"),
            TrustAnswer::TrustOnce
        );
        assert_eq!(
            handler.decide(request.clone()).await.expect("fallback"),
            TrustAnswer::DoNotTrust
        );
        assert_eq!(handler.calls(), [request.clone(), request]);
    }
}
