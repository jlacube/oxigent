//! One-shot queries (C001-IF-001 §2, C001-REQ-0101, C001-REQ-0103; C001-T-027).

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures_core::Stream;
use oxigent_protocol::{Message, SessionId, SystemMessage};
use tokio_util::sync::CancellationToken;

use crate::client::Draining;

use crate::error::Error;
use crate::input::UserInput;
use crate::options::Options;

/// A one-shot query: one session, one turn (C001-REQ-0101, C001-REQ-0103). Nothing happens until
/// the returned stream is polled.
///
/// # Examples
///
/// ```no_run
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), oxigent::Error> {
/// use futures_util::StreamExt;
/// use oxigent::{query, Options};
///
/// let mut stream = query("Say hello", Options::builder().api_key("sk-…").build()?);
/// while let Some(message) = stream.next().await {
///     println!("{:?}", message?);
/// }
/// # Ok(())
/// # }
/// ```
pub fn query(prompt: impl Into<UserInput>, options: Options) -> Query {
    let cancel = CancellationToken::new();
    Query {
        state: State::Pending {
            prompt: prompt.into(),
            options,
        },
        cancel,
        session_id: None,
    }
}

enum State {
    Pending {
        prompt: UserInput,
        options: Options,
    },
    /// The start checks and file reads of `prepare`, on a blocking thread (C001-T-032).
    Starting {
        prepared: tokio::task::JoinHandle<Result<crate::start::Prepared, Error>>,
        content: Vec<serde_json::Value>,
        id: oxigent_protocol::MessageId,
    },
    Running(Draining),
    Done,
}

/// The message stream of a one-shot query. Start failures (invalid prompt, missing credential,
/// invalid `ANTHROPIC_BASE_URL`, unsupported proxy value, …) are its first and only item.
#[must_use = "a Query does nothing unless polled"]
pub struct Query {
    state: State,
    cancel: CancellationToken,
    session_id: Option<SessionId>,
}

impl std::fmt::Debug for Query {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Query")
            .field("session_id", &self.session_id)
            .field("cancelled", &self.cancel.is_cancelled())
            .finish_non_exhaustive()
    }
}

impl Query {
    /// Cancels the query (C001-REQ-0140): the running request and tools stop, no result message
    /// comes, and the stream ends with `Err(Error::Cancelled)`.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// A handle that cancels from any task or thread.
    #[must_use]
    pub fn cancel_handle(&self) -> CancelHandle {
        CancelHandle {
            token: self.cancel.clone(),
        }
    }

    /// The session ID, known once the init message was produced.
    #[must_use]
    pub fn session_id(&self) -> Option<SessionId> {
        self.session_id
    }
}

impl Stream for Query {
    type Item = Result<Message, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if matches!(this.state, State::Done) {
            return Poll::Ready(None);
        }
        if let State::Pending { prompt, options } = &this.state {
            if this.cancel.is_cancelled() {
                this.state = State::Done;
                return Poll::Ready(Some(Err(Error::Cancelled)));
            }
            if tokio::runtime::Handle::try_current().is_err() {
                this.state = State::Done;
                return Poll::Ready(Some(Err(Error::RuntimeUnavailable)));
            }
            let content = match prompt.content() {
                Ok(content) => content,
                Err(error) => {
                    this.state = State::Done;
                    return Poll::Ready(Some(Err(error)));
                }
            };
            let id = prompt.id();
            if crate::start::reads_files(options) {
                let options = options.clone();
                this.state = State::Starting {
                    prepared: tokio::task::spawn_blocking(move || crate::start::prepare(&options)),
                    content,
                    id,
                };
            } else {
                // Nothing to read: start inline, as the start checks are quick.
                match crate::start::prepare(options) {
                    Ok(prepared) => {
                        let stream = oxigent_core::session::start_query_with(
                            prepared.spec,
                            prepared.client,
                            content,
                            id,
                            this.cancel.clone(),
                        );
                        this.state = State::Running(Draining::new(stream, this.cancel.clone()));
                    }
                    Err(error) => {
                        this.state = State::Done;
                        return Poll::Ready(Some(Err(error)));
                    }
                }
            }
        }
        if let State::Starting {
            prepared,
            content,
            id,
        } = &mut this.state
        {
            if this.cancel.is_cancelled() {
                prepared.abort();
                this.state = State::Done;
                return Poll::Ready(Some(Err(Error::Cancelled)));
            }
            let joined = match Pin::new(prepared).poll(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(joined) => joined,
            };
            match joined {
                Ok(Ok(prepared)) => {
                    let stream = oxigent_core::session::start_query_with(
                        prepared.spec,
                        prepared.client,
                        std::mem::take(content),
                        *id,
                        this.cancel.clone(),
                    );
                    this.state = State::Running(Draining::new(stream, this.cancel.clone()));
                }
                Ok(Err(error)) => {
                    this.state = State::Done;
                    return Poll::Ready(Some(Err(error)));
                }
                Err(_) => {
                    // The blocking start task was aborted with the runtime.
                    this.state = State::Done;
                    return Poll::Ready(Some(Err(Error::Cancelled)));
                }
            }
        }
        let State::Running(stream) = &mut this.state else {
            return Poll::Ready(None);
        };
        match stream.poll_next(cx) {
            Poll::Ready(Some(Ok(message))) => {
                if let Message::System(SystemMessage::Init(init)) = &message {
                    this.session_id = Some(init.session_id);
                }
                Poll::Ready(Some(Ok(message)))
            }
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(error))),
            Poll::Ready(None) => {
                this.state = State::Done;
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

/// Cancels a query or session from any task or thread.
///
/// # Examples
///
/// ```
/// use oxigent::{query, Options};
///
/// let q = query("x", Options::builder().build().unwrap());
/// let handle = q.cancel_handle();
/// handle.cancel();
/// assert!(handle.is_cancelled());
/// ```
#[derive(Clone, Debug)]
pub struct CancelHandle {
    token: CancellationToken,
}

impl CancelHandle {
    /// Cancels.
    pub fn cancel(&self) {
        self.token.cancel();
    }

    /// Whether it was cancelled.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }
}
