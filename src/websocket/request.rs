//! The text of a request, which is the same in both markets, and the handshake.

use std::sync::Arc;

use hfat_core::http::{HeaderName, HeaderValue, Request};
use hfat_core::ws::{Message, MessageError};
use hfat_core::{AuthKind, Clock, SignError, SyncedClock};
use serde::Serialize;

#[cfg(feature = "hmac")]
use hfat_core::Credentials;

use crate::client::timestamp_seconds;

/// Writes the requests of one protocol, with its clock and its credentials.
#[derive(Clone)]
pub(crate) struct RequestWriter {
    pub(crate) clock: Arc<dyn Clock>,
    #[cfg(feature = "hmac")]
    pub(crate) credentials: Option<Arc<Credentials>>,
}

impl RequestWriter {
    /// An unsynchronised clock and no credentials.
    pub(crate) fn new() -> Self {
        Self {
            clock: Arc::new(SyncedClock::new()),
            #[cfg(feature = "hmac")]
            credentials: None,
        }
    }

    /// The request that starts or ends a subscription, signed when `auth` asks for it.
    pub(crate) fn subscription(
        &self,
        event: &'static str,
        id: Option<i64>,
        channel: &str,
        payload: &[String],
        auth: AuthKind,
    ) -> Result<Message, MessageError> {
        let time = timestamp_seconds(self.clock.now())?;
        message(&RequestText {
            id,
            time,
            channel,
            event: Some(event),
            payload: Some(payload),
            auth: self.auth(auth, channel, event, time)?,
        })
    }

    /// The request without parameters on `channel`, the ping of the market.
    pub(crate) fn ping(&self, channel: &str) -> Result<Message, MessageError> {
        message(&RequestText {
            id: None,
            time: timestamp_seconds(self.clock.now())?,
            channel,
            event: None,
            payload: None,
            auth: None,
        })
    }

    #[cfg(feature = "hmac")]
    fn auth(
        &self,
        kind: AuthKind,
        channel: &str,
        event: &str,
        time: u64,
    ) -> Result<Option<Auth<'_>>, SignError> {
        match kind {
            AuthKind::Public => Ok(None),
            AuthKind::Signed => {
                let credentials = self.credentials.as_deref().ok_or_else(|| {
                    SignError::new(
                        "this subscription needs an API key, and the WebSocket protocol has no \
                         credentials",
                    )
                })?;
                Ok(Some(Auth {
                    method: "api_key",
                    key: credentials.expose_api_key(),
                    sign: crate::signing::websocket_signature(credentials, channel, event, time)?,
                }))
            }
            other => Err(cannot_send(other)),
        }
    }

    #[cfg(not(feature = "hmac"))]
    #[allow(
        clippy::unused_self,
        reason = "without the feature `hmac` the method signs nothing, so it reads no field"
    )]
    fn auth(
        &self,
        kind: AuthKind,
        _channel: &str,
        _event: &str,
        _time: u64,
    ) -> Result<Option<Auth<'_>>, SignError> {
        match kind {
            AuthKind::Public => Ok(None),
            other => Err(cannot_send(other)),
        }
    }
}

fn cannot_send(kind: AuthKind) -> SignError {
    SignError::new(format!(
        "this build of hfat-gate cannot send a subscription with the authentication {kind:?}"
    ))
}

/// A request, with the keys in the order of the vendor's examples.
#[derive(Serialize)]
struct RequestText<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<i64>,
    time: u64,
    channel: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    event: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    payload: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auth: Option<Auth<'a>>,
}

#[derive(Serialize)]
#[cfg_attr(
    not(feature = "hmac"),
    allow(dead_code, reason = "only a signed request has it")
)]
struct Auth<'a> {
    method: &'static str,
    #[serde(rename = "KEY")]
    key: &'a str,
    #[serde(rename = "SIGN")]
    sign: String,
}

fn message(request: &RequestText<'_>) -> Result<Message, MessageError> {
    let text = serde_json::to_string(request).map_err(SignError::new)?;
    Ok(Message::text(text))
}

/// The handshake at `address`, with the header for microsecond times when `microsecond_time` is set.
pub(crate) fn handshake(
    address: String,
    microsecond_time: bool,
) -> Result<Request<()>, MessageError> {
    let mut request = Request::builder()
        .uri(address)
        .body(())
        .map_err(SignError::new)?;
    if microsecond_time {
        request.headers_mut().insert(
            HeaderName::from_static("timeunit"),
            HeaderValue::from_static("microsecond"),
        );
    }
    Ok(request)
}
