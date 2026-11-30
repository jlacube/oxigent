//! Multi-turn sessions (C001-IF-001 §2, C001-REQ-0111; C001-T-027).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures_core::Stream;
use oxigent_core::session::SessionHandle;
use oxigent_protocol::{Message, MessageId, SessionId};
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

use crate::error::Error;
use crate::input::UserInput;
use crate::options::Options;

struct ClientInner {
    handle: SessionHandle,
    cancel: CancellationToken,
}

/// A multi-turn session handle (C001-REQ-0111). Clones share the session.
///
/// # Examples
///
/// ```no_run
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), oxigent::Error> {
/// use futures_util::StreamExt;
/// use oxigent::{Client, Options};
///
/// let (client, mut stream) = Client::connect(Options::builder().api_key("sk-…").build()?).await?;
/// client.send("First question").await?;
/// while let Some(message) = stream.next().await {
///     if matches!(message?, oxigent::Message::Result(_)) { break; }
/// }
/// client.close().await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    inner: Arc<ClientInner>,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("session_id", &self.session_id())
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Opens the session; the init message is the stream's first item (C001-REQ-0119).
    ///
    /// # Errors
    ///
    /// The start checks of C001-IF-001 §3: missing credential, invalid `ANTHROPIC_BASE_URL`,
    /// unsupported proxy value; `RuntimeUnavailable` outside a tokio runtime.
    pub async fn connect(options: Options) -> Result<(Client, MessageStream), Error> {
        if tokio::runtime::Handle::try_current().is_err() {
            return Err(Error::RuntimeUnavailable);
        }
        let prepared = crate::start::prepare(&options)?;
        let (handle, stream) = oxigent_core::session::start_client(prepared.spec, prepared.client);
        let cancel = CancellationToken::new();
        let client = Client {
            inner: Arc::new(ClientInner {
                handle,
                cancel: cancel.clone(),
            }),
        };
        let stream = MessageStream {
            stream: Some(stream),
            cancelled: Box::pin(cancel.cancelled_owned()),
        };
        Ok((client, stream))
    }

    /// Starts a turn with a user message; returns its message ID, listed in the result
    /// (C001-REQ-0114).
    ///
    /// # Errors
    ///
    /// `InvalidInput` for empty or invalid image data, the message not added (C001-REQ-0153);
    /// `SessionClosed` after close or cancel.
    pub async fn send(&self, input: impl Into<UserInput>) -> Result<MessageId, Error> {
        let input = input.into();
        let content = input.content()?;
        if self.inner.cancel.is_cancelled() {
            return Err(Error::SessionClosed);
        }
        self.inner
            .handle
            .send_with_id(input.id(), content)
            .await
            .map_err(|_| Error::SessionClosed)
    }

    /// Ends the session after the running turn (C001-REQ-0142); completes when the session has
    /// produced its last message. Closing again is no error (C001-REQ-0154).
    ///
    /// # Errors
    ///
    /// None in this version; the signature allows later failures.
    pub async fn close(&self) -> Result<(), Error> {
        self.inner.handle.close().await;
        self.inner.handle.closed().await;
        Ok(())
    }

    /// Cancels the session (C001-REQ-0140): the stream ends with `Err(Error::Cancelled)`.
    pub fn cancel(&self) {
        self.inner.cancel.cancel();
    }

    /// The session ID.
    #[must_use]
    pub fn session_id(&self) -> SessionId {
        self.inner.handle.session_id()
    }
}

/// The single consumer of a `Client` session's messages (C001-REQ-0101).
#[must_use = "messages are delivered only through this stream"]
pub struct MessageStream {
    stream: Option<oxigent_core::session::MessageStream>,
    cancelled: Pin<Box<WaitForCancellationFutureOwned>>,
}

impl std::fmt::Debug for MessageStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageStream")
            .field("open", &self.stream.is_some())
            .finish_non_exhaustive()
    }
}

impl Stream for MessageStream {
    type Item = Result<Message, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        let Some(stream) = this.stream.as_mut() else {
            return Poll::Ready(None);
        };
        if this.cancelled.as_mut().poll(cx).is_ready() {
            this.stream = None;
            return Poll::Ready(Some(Err(Error::Cancelled)));
        }
        match Pin::new(stream).poll_next(cx) {
            Poll::Ready(Some(message)) => Poll::Ready(Some(Ok(message))),
            Poll::Ready(None) => {
                this.stream = None;
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }
}
