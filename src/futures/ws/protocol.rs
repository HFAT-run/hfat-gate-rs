//! [`FuturesWebSocket`], which builds every message to Gate and hands every message of Gate to the
//! decoder.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use hfat_core::Clock;
use hfat_core::http::{HeaderName, HeaderValue, Request};
use hfat_core::ws::{Message, MessageError, Protocol};

#[cfg(feature = "hmac")]
use hfat_core::Credentials;

use super::{Event, FuturesVocabulary, Subscription, decode};
use crate::futures::Settle;
use crate::websocket::request::{self, RequestWriter};

const DEFAULT_BASE_URL: &str = "wss://fx-ws.gateio.ws";

/// The WebSocket protocol of the futures market for one settlement currency.
///
/// Gate serves the public and the private channels of a settlement currency at one address, so one
/// connection carries both. A private subscription is signed on its own, and the connection has no
/// login.
///
/// The value holds no connection. A program keeps it and uses a clone for each connection.
///
/// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/>
#[derive(Clone)]
pub struct FuturesWebSocket {
    settle: Settle,
    requests: RequestWriter,
    base_url: String,
    microsecond_time: bool,
}

impl FuturesWebSocket {
    /// The protocol for the contracts of `settle`, with an unsynchronised [`SyncedClock`](hfat_core::SyncedClock) and no
    /// credentials.
    #[must_use]
    pub fn new(settle: Settle) -> Self {
        Self {
            settle,
            requests: RequestWriter::new(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            microsecond_time: false,
        }
    }

    /// Sets the clock that gives each request its `time`. The signature of a private subscription
    /// covers that time.
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.requests.clock = clock;
        self
    }

    /// Sets the API key and the secret. Only a private channel needs them.
    ///
    /// Gate signs with HMAC and SHA-512, so the credentials come from `Credentials::hmac_sha512`.
    #[cfg(feature = "hmac")]
    #[must_use]
    pub fn with_credentials(mut self, credentials: impl Into<Arc<Credentials>>) -> Self {
        self.requests.credentials = Some(credentials.into());
        self
    }

    /// Sets the base URL: a scheme and a host, without a path and without a trailing slash. The
    /// default is `wss://fx-ws.gateio.ws`.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Asks Gate for times in microseconds beside the ones in milliseconds, in the fields whose
    /// name ends with `_us`.
    ///
    /// The handshake then carries the header `timeUnit: microsecond`. An open connection cannot
    /// change it.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#microsecond-timestamps>
    #[must_use]
    pub fn with_microsecond_time(mut self) -> Self {
        self.microsecond_time = true;
        self
    }

    /// The message that subscribes, with an `id` that Gate repeats in its answer.
    ///
    /// Send it with [`Connection::send`](hfat_core::ws::Connection::send).
    /// [`subscribe`](Protocol::subscribe) sends no `id`, and its answers are told apart by their
    /// [`topic`](super::Acknowledgement::topic).
    ///
    /// # Errors
    ///
    /// As for [`subscribe`](Protocol::subscribe).
    pub fn subscribe_with_id(
        &self,
        id: i64,
        subscription: &Subscription,
    ) -> Result<Message, MessageError> {
        self.request("subscribe", Some(id), subscription)
    }

    fn request(
        &self,
        event: &'static str,
        id: Option<i64>,
        subscription: &Subscription,
    ) -> Result<Message, MessageError> {
        let topic = subscription.topic();
        self.requests.subscription(
            event,
            id,
            topic.channel.as_str(),
            &topic.payload,
            subscription.auth(),
        )
    }
}

impl Protocol for FuturesWebSocket {
    type Vocabulary = FuturesVocabulary;
    type Subscription = Subscription;

    /// The address of the settlement currency, with the header `X-Gate-Size-Decimal: 1`.
    ///
    /// No switch turns the header off. Without it Gate writes a size as a whole number, and the
    /// size of a contract that trades in fractions loses its fraction.
    ///
    /// # Errors
    ///
    /// [`MessageError::Sign`]: the base URL does not make a valid address.
    fn handshake(&self) -> Result<Request<()>, MessageError> {
        let settle = self.settle.as_str();
        let address = format!("{}/v4/ws/{settle}", self.base_url);
        let mut request = request::handshake(address, self.microsecond_time)?;
        request.headers_mut().insert(
            HeaderName::from_static("x-gate-size-decimal"),
            HeaderValue::from_static("1"),
        );
        Ok(request)
    }

    /// One message for each subscription.
    ///
    /// # Errors
    ///
    /// [`MessageError::Sign`]: a private subscription without credentials or with a key that is
    /// not an HMAC key with SHA-512, an authentication that this build cannot send, or a clock
    /// that reads a time before 1970-01-01.
    fn subscribe(&self, subscriptions: &[Subscription]) -> Result<Vec<Message>, MessageError> {
        subscriptions
            .iter()
            .map(|subscription| self.request("subscribe", None, subscription))
            .collect()
    }

    /// One message for each subscription, signed like the subscription itself.
    ///
    /// # Errors
    ///
    /// As for [`subscribe`](Self::subscribe).
    fn unsubscribe(&self, subscriptions: &[Subscription]) -> Result<Vec<Message>, MessageError> {
        subscriptions
            .iter()
            .map(|subscription| self.request("unsubscribe", None, subscription))
            .collect()
    }

    /// The message `futures.ping`, which Gate answers with `futures.pong`.
    ///
    /// Gate's [WebSocket page](https://www.gate.com/docs/developers/futures/ws/en/) says that the
    /// server starts a protocol ping and disconnects a client that does not reply, and that this
    /// message tests the connection.
    /// On 2026-12-24 no ping frame arrived before `fx-ws.gateio.ws` closed a quiet connection. So send
    /// this message when a connection is quiet, before [`idle_limit`](Self::idle_limit) passes.
    /// A connection on which it went out every 15 seconds was still open after 150 seconds.
    ///
    /// # Errors
    ///
    /// [`MessageError::Sign`]: the clock reads a time before 1970-01-01.
    fn ping(&self) -> Result<Message, MessageError> {
        self.requests.ping("futures.ping")
    }

    /// Sixty seconds. Gate publishes no timeout. On 2026-12-24 `fx-ws.gateio.ws` closed a connection
    /// on which nothing was sent or received for about 61 seconds, without a close frame and
    /// without a ping frame before it. A connection that received pushes was still open after
    /// 150 seconds, although the program sent nothing after its subscription.
    fn idle_limit(&self) -> Option<Duration> {
        Some(Duration::from_secs(60))
    }

    fn decode(&self, message: &Message) -> Event {
        decode::decode(message)
    }
}

/// Prints the settlement currency and the base URL, and never the credentials.
impl fmt::Debug for FuturesWebSocket {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FuturesWebSocket")
            .field("settle", &self.settle)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
