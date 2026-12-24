//! [`SpotWebSocket`], which builds every message to Gate and hands every message of Gate to the
//! decoder.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use hfat_core::Clock;
use hfat_core::http::Request;
use hfat_core::ws::{Message, MessageError, Protocol};

#[cfg(feature = "hmac")]
use hfat_core::Credentials;

use super::{Event, SpotVocabulary, Subscription, decode};
use crate::websocket::request::{self, RequestWriter};

const DEFAULT_BASE_URL: &str = "wss://api.gateio.ws";

/// The WebSocket protocol of the spot market.
///
/// Gate serves the public and the private channels at one address, so one connection carries both. A
/// private subscription is signed on its own, and the connection has no login.
///
/// The value holds no connection. A program keeps it and uses a clone for each connection.
///
/// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/>
#[derive(Clone)]
pub struct SpotWebSocket {
    requests: RequestWriter,
    base_url: String,
    microsecond_time: bool,
}

impl SpotWebSocket {
    /// The protocol with an unsynchronised [`SyncedClock`](hfat_core::SyncedClock) and no
    /// credentials.
    #[must_use]
    pub fn new() -> Self {
        Self {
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
    /// default is `wss://api.gateio.ws`.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Asks Gate for times in microseconds beside its other times, in the fields whose name ends with
    /// `_us`.
    ///
    /// The handshake then carries the header `timeUnit: microsecond`. An open connection cannot
    /// change it.
    #[must_use]
    pub fn with_microsecond_time(mut self) -> Self {
        self.microsecond_time = true;
        self
    }

    /// The message that subscribes, with an `id` that Gate repeats in its answer.
    ///
    /// Send it with [`Connection::send`](hfat_core::ws::Connection::send).
    /// [`subscribe`](Protocol::subscribe) sends no `id`, and its answers are told apart by their
    /// [`topic`](crate::websocket::Acknowledgement::topic).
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

impl Default for SpotWebSocket {
    fn default() -> Self {
        Self::new()
    }
}

impl Protocol for SpotWebSocket {
    type Vocabulary = SpotVocabulary;
    type Subscription = Subscription;

    /// The address of the spot market, `/ws/v4/` at the base URL.
    ///
    /// # Errors
    ///
    /// [`MessageError::Sign`]: the base URL does not make a valid address.
    fn handshake(&self) -> Result<Request<()>, MessageError> {
        request::handshake(format!("{}/ws/v4/", self.base_url), self.microsecond_time)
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

    /// The message `spot.ping`, which Gate answers with `spot.pong`.
    ///
    /// Gate's [WebSocket page](https://www.gate.com/docs/developers/apiv4/ws/en/) says that the
    /// server checks a client with protocol ping frames, and that this message is optional and
    /// resets the timeout of the client.
    /// On 2026-12-24 no ping frame arrived before `api.gateio.ws` closed a quiet connection. So send
    /// this message when a connection is quiet, before [`idle_limit`](Self::idle_limit) passes.
    /// A connection on which it went out every 15 seconds was still open after 150 seconds.
    ///
    /// # Errors
    ///
    /// [`MessageError::Sign`]: the clock reads a time before 1970-01-01.
    fn ping(&self) -> Result<Message, MessageError> {
        self.requests.ping("spot.ping")
    }

    /// Sixty seconds. Gate publishes no timeout. On 2026-12-24 `api.gateio.ws` closed a connection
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

/// Prints the base URL, and never the credentials.
impl fmt::Debug for SpotWebSocket {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SpotWebSocket")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
