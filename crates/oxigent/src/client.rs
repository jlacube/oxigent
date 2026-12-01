//! Multi-turn sessions (C001-IF-001 §2 and §14, C001-REQ-0111, C001-REQ-0137 to C001-REQ-0143,
//! C001-REQ-0154; C001-T-027, C001-T-030).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use futures_core::Stream;
use oxigent_core::permission::mode::{ModeRefusal, ModeState};
use oxigent_core::session::SessionHandle;
use oxigent_protocol::{Message, MessageId, PermissionMode, SessionId};
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

use crate::error::{BypassRefusal, ConfigError, ConfigErrorKind, Error};
use crate::input::UserInput;
use crate::options::Options;

struct ClientInner {
    handle: SessionHandle,
    /// The permission mode in effect, shared with the session's permission gate.
    mode: Arc<ModeState>,
    /// Cancelled by `Client::cancel`: the stream ends with `Err(Error::Cancelled)`.
    cancel: CancellationToken,
}

impl Drop for ClientInner {
    /// Dropping every clone of a `Client` stops the session (C001-REQ-0141).
    fn drop(&mut self) {
        self.handle.cancel();
    }
}

/// A multi-turn session handle (C001-REQ-0111). Clones share the session; dropping every clone
/// stops it.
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
        // Starts that read settings files run on a blocking thread (C001-T-032).
        let prepared = if crate::start::reads_files(&options) {
            let options = options.clone();
            tokio::task::spawn_blocking(move || crate::start::prepare(&options))
                .await
                .map_err(|_| Error::Cancelled)??
        } else {
            crate::start::prepare(&options)?
        };
        let (handle, stream) = oxigent_core::session::start_client(prepared.spec, prepared.client);
        let cancel = CancellationToken::new();
        let client = Client {
            inner: Arc::new(ClientInner {
                handle,
                mode: prepared.mode,
                cancel: cancel.clone(),
            }),
        };
        let stream = MessageStream {
            inner: Draining::new(stream, cancel),
        };
        Ok((client, stream))
    }

    /// Starts a turn with a user message, or adds it to the running turn; returns its message ID,
    /// listed in the result (C001-REQ-0112, C001-REQ-0114).
    ///
    /// # Errors
    ///
    /// `InvalidInput` for empty or invalid image data, the message not added (C001-REQ-0153);
    /// `SessionClosed` after close or cancel (C001-REQ-0143).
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

    /// Interrupts the running turn: its request and tools stop and it ends with a result of
    /// terminal reason `aborted_streaming` or `aborted_tools`; queued messages then start a new
    /// turn. Completes when the interrupted turn has ended; a no-op while idle (C001-REQ-0137,
    /// C001-REQ-0139).
    ///
    /// # Errors
    ///
    /// `SessionClosed` after close or cancel (C001-REQ-0143).
    pub async fn interrupt(&self) -> Result<(), Error> {
        if self.inner.cancel.is_cancelled() {
            return Err(Error::SessionClosed);
        }
        self.inner
            .handle
            .interrupt()
            .await
            .map_err(|_| Error::SessionClosed)
    }

    /// Switches the permission mode for every permission check that starts after this call
    /// completes, and returns the mode now in effect (C001-REQ-0710, C001-REQ-0711). A change
    /// emits a status message carrying the new mode (C001-REQ-0712).
    ///
    /// # Errors
    ///
    /// - `BypassNotAllowed` for `bypassPermissions` when the query started without the opt-in or
    ///   runs as root; the current mode is kept (C001-REQ-0713).
    /// - `Config` for a mode outside the slice (C001-REQ-0701).
    /// - `SessionClosed` after close or cancel.
    pub async fn set_permission_mode(&self, mode: PermissionMode) -> Result<PermissionMode, Error> {
        if self.inner.cancel.is_cancelled() {
            return Err(Error::SessionClosed);
        }
        let (mode, changed) = self.inner.mode.set(mode).map_err(mode_error)?;
        if changed {
            self.inner
                .handle
                .announce_mode(mode.clone())
                .await
                .map_err(|_| Error::SessionClosed)?;
        }
        Ok(mode)
    }

    /// Ends the session: the running turn is interrupted and still yields its result, queued
    /// messages are discarded, and the stream ends after the last message (C001-REQ-0142).
    /// Completes when the session has produced its last message. Closing again, or after cancel,
    /// is no error (C001-REQ-0154).
    ///
    /// # Errors
    ///
    /// None in this version; the signature allows later failures.
    pub async fn close(&self) -> Result<(), Error> {
        self.inner.handle.close().await;
        self.inner.handle.closed().await;
        Ok(())
    }

    /// Cancels the session (C001-REQ-0140): the running request and tools stop, no result
    /// message comes, and the stream ends with `Err(Error::Cancelled)`.
    pub fn cancel(&self) {
        self.inner.cancel.cancel();
        self.inner.handle.cancel();
    }

    /// The session ID.
    #[must_use]
    pub fn session_id(&self) -> SessionId {
        self.inner.handle.session_id()
    }
}

/// A runtime message stream that, once `cancel` fires, forwards what the runtime still produces
/// (such as the `message_stop` that closes a cut stream, C001-REQ-0125) and then ends with one
/// `Err(Error::Cancelled)`.
pub(crate) struct Draining {
    stream: Option<oxigent_core::session::MessageStream>,
    cancelled: Pin<Box<WaitForCancellationFutureOwned>>,
    draining: bool,
}

impl Draining {
    pub(crate) fn new(
        stream: oxigent_core::session::MessageStream,
        cancel: CancellationToken,
    ) -> Self {
        Self {
            stream: Some(stream),
            cancelled: Box::pin(cancel.cancelled_owned()),
            draining: false,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.stream.is_some()
    }

    pub(crate) fn poll_next(
        &mut self,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Message, Error>>> {
        let Some(stream) = self.stream.as_mut() else {
            return Poll::Ready(None);
        };
        if !self.draining && self.cancelled.as_mut().poll(cx).is_ready() {
            self.draining = true;
        }
        match Pin::new(stream).poll_next(cx) {
            Poll::Ready(Some(message)) => Poll::Ready(Some(Ok(message))),
            Poll::Ready(None) => {
                self.stream = None;
                if self.draining {
                    Poll::Ready(Some(Err(Error::Cancelled)))
                } else {
                    Poll::Ready(None)
                }
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

/// The single consumer of a `Client` session's messages (C001-REQ-0101).
#[must_use = "messages are delivered only through this stream"]
pub struct MessageStream {
    inner: Draining,
}

impl std::fmt::Debug for MessageStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MessageStream")
            .field("open", &self.inner.is_open())
            .finish_non_exhaustive()
    }
}

impl Stream for MessageStream {
    type Item = Result<Message, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().inner.poll_next(cx)
    }
}

/// The public error of a refused permission mode.
pub(crate) fn mode_error(refusal: ModeRefusal) -> Error {
    match refusal {
        ModeRefusal::NoOptIn => Error::BypassNotAllowed {
            reason: BypassRefusal::NoOptIn,
        },
        ModeRefusal::RunningAsRoot => Error::BypassNotAllowed {
            reason: BypassRefusal::RunningAsRoot,
        },
        ModeRefusal::Unsupported(mode) => Error::Config(ConfigError::new(
            "permission_mode",
            ConfigErrorKind::UnsupportedPermissionMode { mode },
        )),
    }
}
