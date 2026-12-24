//! The client: one value that holds the transport, the clock and the credentials, and builds
//! every request.
//!
//! Each market and section is a view of the client, for example `GateClient::spot`. A view adds the
//! endpoint methods of its section and nothing else. Gate has two host groups. The spot group
//! serves the spot market and the account-wide sections, and the futures group serves the futures
//! market.

use std::fmt;
use std::sync::Arc;
#[cfg(any(
    feature = "hmac",
    all(feature = "ws", any(feature = "spot", feature = "futures"))
))]
use std::time::{SystemTime, UNIX_EPOCH};

use hfat_core::bytes::Bytes;
use hfat_core::http::header::{CONTENT_TYPE, HeaderName};
use hfat_core::http::response::Parts;
use hfat_core::http::{HeaderValue, Request};
use hfat_core::{AuthKind, Clock, Endpoint, SignError, SyncedClock, Transport};
use serde::de::DeserializeOwned;

#[cfg(any(feature = "spot", feature = "futures"))]
use crate::ChannelId;
use crate::error::LabelBody;
use crate::query::Query;
use crate::{ApiError, EndpointId, Error, RateLimits, Response};

#[cfg(feature = "hmac")]
use hfat_core::Credentials;

const DEFAULT_BASE_URL: &str = "https://api.gateio.ws";

struct Shared<T> {
    transport: T,
    clock: Arc<dyn Clock>,
    #[cfg(feature = "hmac")]
    credentials: Option<Credentials>,
    spot_base_url: String,
    #[cfg(feature = "futures")]
    futures_base_url: String,
    #[cfg(any(feature = "spot", feature = "futures"))]
    channel_id: Option<ChannelId>,
}

/// A client for the Gate REST API, version 4.
///
/// `T` is the [`Transport`] that sends the requests. The default, [`hfat_core::ReqwestTransport`],
/// sends each request once through `reqwest`. A program that retries, limits its rate or switches
/// hosts passes its own transport.
///
/// The client calls the signing closure again on every attempt, so a transport that retries
/// sends a request with a fresh timestamp and a fresh signature each time.
///
/// The client sends `X-Gate-Size-Decimal: 1` on every request, and no switch turns it off. Gate
/// states that the header makes futures sizes decimal numbers.
///
/// # Examples
///
/// A client that keeps its clock in step with Gate:
///
/// ```no_run
/// # #[cfg(all(feature = "reqwest", feature = "spot"))]
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// use std::sync::Arc;
///
/// use hfat_gate::GateClient;
/// use hfat_gate::hfat_core::{ReqwestTransport, SyncedClock};
///
/// let clock = Arc::new(SyncedClock::new());
/// let client = GateClient::builder(ReqwestTransport::new()?)
///     .clock(clock.clone())
///     .build();
/// let synced = client.spot().sync_clock(&clock).await?;
/// let offset_in_microseconds: i64 = synced.offset_microseconds;
/// # let _ = offset_in_microseconds;
/// # Ok(())
/// # }
/// ```
#[cfg(any(feature = "reqwest", feature = "reqwest-no-provider"))]
pub struct GateClient<T: Transport<EndpointId> = hfat_core::ReqwestTransport> {
    shared: Shared<T>,
}

/// A client for the Gate REST API, version 4.
///
/// `T` is the [`Transport`] that sends the requests. This build has no default transport, so the
/// program passes one.
#[cfg(not(any(feature = "reqwest", feature = "reqwest-no-provider")))]
pub struct GateClient<T: Transport<EndpointId>> {
    shared: Shared<T>,
}

impl<T: Transport<EndpointId>> GateClient<T> {
    /// A client with the defaults: no credentials, an unsynchronised [`SyncedClock`] and, with
    /// the feature `spot` or `futures`, a Channel ID in the header `X-Gate-Channel-Id` on order
    /// creation (`GateClientBuilder::channel_id`).
    #[must_use]
    pub fn new(transport: T) -> Self {
        Self::builder(transport).build()
    }

    /// Starts a client with settings other than the defaults.
    #[must_use]
    pub fn builder(transport: T) -> GateClientBuilder<T> {
        GateClientBuilder {
            transport,
            clock: Arc::new(SyncedClock::new()),
            #[cfg(feature = "hmac")]
            credentials: None,
            spot_base_url: DEFAULT_BASE_URL.to_owned(),
            #[cfg(feature = "futures")]
            futures_base_url: DEFAULT_BASE_URL.to_owned(),
            #[cfg(any(feature = "spot", feature = "futures"))]
            channel_id: Some(ChannelId::default_for_the_client()),
        }
    }

    /// The clock that the client reads each time it signs.
    #[must_use]
    pub fn clock(&self) -> &Arc<dyn Clock> {
        &self.shared.clock
    }

    /// The base URL that the spot group sends to: the spot market and the wallet, unified,
    /// margin, account and rebate sections.
    #[must_use]
    pub fn spot_base_url(&self) -> &str {
        &self.shared.spot_base_url
    }

    /// The base URL that the futures group sends to.
    #[cfg(feature = "futures")]
    #[must_use]
    pub fn futures_base_url(&self) -> &str {
        &self.shared.futures_base_url
    }

    /// The Gate Channel ID that the client sends in the header `X-Gate-Channel-Id` on order
    /// creation, `None` when the builder turned it off with
    /// [`GateClientBuilder::without_channel_id`].
    #[cfg(any(feature = "spot", feature = "futures"))]
    #[must_use]
    pub fn channel_id(&self) -> Option<&ChannelId> {
        self.shared.channel_id.as_ref()
    }

    /// Builds and signs one request. The transport calls it once per attempt.
    ///
    /// - public: the query string only.
    /// - signed: the query string and the body, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - order creation: also the header `X-Gate-Channel-Id`, when the client holds a Channel ID.
    ///
    /// `path` is the path of the request with every parameter filled in, and it starts with
    /// `/api/v4/`. The client adds the headers and nothing else, and it adds no query parameter.
    ///
    /// # Errors
    ///
    /// [`SignError`]: the endpoint needs a key the client does not hold, the clock reads a time
    /// that cannot be signed, the key cannot sign, the base URL and the path do not make a valid
    /// request URI, the API key is not a valid header value, or the endpoint needs an
    /// authentication kind that this build of the crate cannot send.
    #[cfg_attr(
        not(feature = "hmac"),
        allow(
            clippy::unused_self,
            reason = "without the feature `hmac` the method signs nothing, so it reads no field of the client"
        )
    )]
    pub(crate) fn build_request(
        &self,
        endpoint: &Endpoint<EndpointId>,
        base_url: &str,
        path: &str,
        query: &Query,
        body: &Bytes,
    ) -> Result<Request<Bytes>, SignError> {
        let query_text = query.encode();
        let uri = if query_text.is_empty() {
            format!("{base_url}{path}")
        } else {
            format!("{base_url}{path}?{query_text}")
        };
        let mut request = Request::builder()
            .method(endpoint.method.clone())
            .uri(uri)
            .body(body.clone())
            .map_err(SignError::new)?;
        let headers = request.headers_mut();
        headers.insert(
            HeaderName::from_static("x-gate-size-decimal"),
            HeaderValue::from_static("1"),
        );
        if !body.is_empty() {
            headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        }
        match endpoint.auth {
            AuthKind::Public => {}
            #[cfg(feature = "hmac")]
            AuthKind::Signed => {
                let credentials = self.credentials()?;
                let timestamp = timestamp_seconds(self.shared.clock.now())?;
                let signature = crate::signing::signature(
                    credentials,
                    endpoint.method.as_str(),
                    path,
                    &query_text,
                    body,
                    timestamp,
                )?;
                let mut key =
                    HeaderValue::from_str(credentials.expose_api_key()).map_err(SignError::new)?;
                key.set_sensitive(true);
                headers.insert(HeaderName::from_static("key"), key);
                headers.insert(
                    HeaderName::from_static("sign"),
                    HeaderValue::from_str(&signature).map_err(SignError::new)?,
                );
                headers.insert(
                    HeaderName::from_static("timestamp"),
                    HeaderValue::from(timestamp),
                );
            }
            other => {
                return Err(SignError::new(format!(
                    "this build of hfat-gate cannot send an endpoint with the authentication \
                     {other:?}"
                )));
            }
        }
        #[cfg(any(feature = "spot", feature = "futures"))]
        crate::channel_id::insert_channel_id_header(
            headers,
            endpoint.id,
            self.shared.channel_id.as_ref(),
        );
        Ok(request)
    }

    #[cfg(feature = "hmac")]
    fn credentials(&self) -> Result<&Credentials, SignError> {
        self.shared.credentials.as_ref().ok_or_else(|| {
            SignError::new(
                "this endpoint needs an API key, and the client was built without credentials",
            )
        })
    }

    /// Sends one request and reads the answer.
    ///
    /// - success: an answer whose body has no `label` and decodes as `R`, on a 2xx status.
    /// - [`Error::Api`] with [`ApiError::Label`]: any answer whose body has a `label`, whatever the
    ///   status.
    /// - [`Error::Decode`]: a 2xx answer without a `label` that does not decode as `R`. It keeps
    ///   the raw body.
    /// - [`Error::Http`]: any other status with a body that is not Gate's error body.
    /// - [`Error::Sign`] and [`Error::Transport`]: the transport returned no answer.
    ///
    /// why: Gate states a success as a 2xx status and a body without `label`, and its statuses do
    /// not identify a refusal, so the body decides first.
    pub(crate) async fn call<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<EndpointId>,
        base_url: &str,
        path: &str,
        query: Query,
        body: Bytes,
    ) -> Result<Response<R>, Error> {
        let (parts, body) = self.send(endpoint, base_url, path, query, body).await?;
        let (parts, body) = refuse_label_or_failure_status(parts, body)?;
        decode(parts, body, true)
    }

    /// Sends one request to a route that answers with the envelope
    /// `{"code": ..., "message": ..., "data": ..., "timestamp": ...}`, and reads the answer. The
    /// trail order routes of the futures section answer this way.
    ///
    /// The envelope states the outcome in `code`, and Gate states that `0` means success. `R`
    /// models the whole body, the envelope keys included.
    ///
    /// - success: a 2xx status and a body without a `label` whose `code` is `0` and that decodes
    ///   as `R`.
    /// - [`Error::Api`] with [`ApiError::Code`]: a 2xx status and a body without a `label` whose
    ///   `code` is another integer. Gate answers a refused trail order with HTTP 200 and such a
    ///   body.
    /// - [`Error::Api`] with [`ApiError::Label`]: any answer whose body has a `label`, whatever the
    ///   status, as in [`GateClient::call`].
    /// - [`Error::Decode`] with `acceptance_stated` true: a 2xx status and a body whose `code` is
    ///   `0` and that does not decode as `R`.
    /// - [`Error::Decode`] with `acceptance_stated` false: a 2xx status and a body without a
    ///   `label` and without an integer `code`, because nothing in it states the outcome.
    /// - [`Error::Http`]: any other status with a body that is not Gate's label body.
    /// - [`Error::Sign`] and [`Error::Transport`]: the transport returned no answer.
    ///
    /// why: the HTTP status of these routes does not separate a success from a refusal, so the
    /// `code` decides. The label body is read first, because the signature check in front of
    /// every route answers with it.
    #[cfg(feature = "futures")]
    pub(crate) async fn call_enveloped<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<EndpointId>,
        base_url: &str,
        path: &str,
        query: Query,
        body: Bytes,
    ) -> Result<Response<R>, Error> {
        /// The two keys of the envelope that state the outcome. Any other key is left to `R`.
        #[derive(serde::Deserialize)]
        struct EnvelopeOutcome {
            code: Option<i64>,
            message: Option<String>,
        }

        let (parts, body) = self.send(endpoint, base_url, path, query, body).await?;
        let (parts, body) = refuse_label_or_failure_status(parts, body)?;
        match serde_json::from_slice::<EnvelopeOutcome>(&body) {
            Ok(EnvelopeOutcome { code: Some(0), .. }) => decode(parts, body, true),
            Ok(EnvelopeOutcome {
                code: Some(code),
                message,
            }) => Err(Error::Api {
                status: parts.status,
                error: ApiError::from_code(crate::ErrorCode::from(code), message),
                rate_limits: Box::new(RateLimits::from_headers(&parts.headers)),
            }),
            Ok(EnvelopeOutcome { code: None, .. }) | Err(_) => Err(Error::Decode {
                status: parts.status,
                acceptance_stated: false,
                body,
                source: "the body carries no integer `code`, which states the outcome on this \
                         route"
                    .into(),
            }),
        }
    }

    /// Sends one request through the transport, which calls the signing closure once per attempt.
    async fn send(
        &self,
        endpoint: &Endpoint<EndpointId>,
        base_url: &str,
        path: &str,
        query: Query,
        body: Bytes,
    ) -> Result<(Parts, Bytes), Error> {
        let build = || self.build_request(endpoint, base_url, path, &query, &body);
        let answer = self.shared.transport.send(endpoint, &build).await?;
        Ok(answer.into_parts())
    }
}

/// Returns the answer unchanged when its body has no `label` and its status is 2xx.
///
/// - [`Error::Api`] with [`ApiError::Label`]: the body has a `label`, whatever the status.
/// - [`Error::Http`]: any other status that is not 2xx.
fn refuse_label_or_failure_status(parts: Parts, body: Bytes) -> Result<(Parts, Bytes), Error> {
    if let Ok(error) = serde_json::from_slice::<LabelBody>(&body) {
        return Err(Error::Api {
            status: parts.status,
            error: ApiError::from(error),
            rate_limits: Box::new(RateLimits::from_headers(&parts.headers)),
        });
    }
    if !parts.status.is_success() {
        return Err(Error::Http {
            status: parts.status,
            headers: Box::new(parts.headers),
            body,
        });
    }
    Ok((parts, body))
}

/// Decodes a 2xx body as `R`. `acceptance_stated` is the flag of [`Error::Decode`] when it does not
/// decode, and the caller sets it from what the answer states.
fn decode<R: DeserializeOwned>(
    parts: Parts,
    body: Bytes,
    acceptance_stated: bool,
) -> Result<Response<R>, Error> {
    match serde_json::from_slice::<R>(&body) {
        Ok(data) => {
            let rate_limits = RateLimits::from_headers(&parts.headers);
            Ok(Response::new(
                data,
                rate_limits,
                parts.status,
                parts.headers,
            ))
        }
        Err(source) => Err(Error::Decode {
            status: parts.status,
            acceptance_stated,
            body,
            source: source.into(),
        }),
    }
}

/// The time as a count of seconds since 1970-01-01 UTC, the unit of the `Timestamp` header and of
/// the `time` of a WebSocket request.
#[cfg(any(
    feature = "hmac",
    all(feature = "ws", any(feature = "spot", feature = "futures"))
))]
pub(crate) fn timestamp_seconds(time: SystemTime) -> Result<u64, SignError> {
    time.duration_since(UNIX_EPOCH)
        .map(|since_epoch| since_epoch.as_secs())
        .map_err(|_| {
            SignError::new("the clock reads a time before 1970-01-01, so no request can state it")
        })
}

impl<T: Transport<EndpointId>> fmt::Debug for GateClient<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("GateClient").finish_non_exhaustive()
    }
}

/// Collects the settings of a [`GateClient`]. Start it with [`GateClient::builder`].
pub struct GateClientBuilder<T> {
    transport: T,
    clock: Arc<dyn Clock>,
    #[cfg(feature = "hmac")]
    credentials: Option<Credentials>,
    spot_base_url: String,
    #[cfg(feature = "futures")]
    futures_base_url: String,
    #[cfg(any(feature = "spot", feature = "futures"))]
    channel_id: Option<ChannelId>,
}

impl<T: Transport<EndpointId>> GateClientBuilder<T> {
    /// Sets the clock that the client reads each time it signs.
    ///
    /// The default is a [`SyncedClock`] that has not been synchronised, which reads the local
    /// clock. To correct the local clock by the offset to Gate, keep a handle to the clock and
    /// call the `sync_clock` method of a market view from time to time.
    #[must_use]
    pub fn clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Sets the API key and the secret. Only a signed endpoint needs them.
    ///
    /// Gate signs with HMAC and SHA-512, so the credentials come from `Credentials::hmac_sha512`.
    #[cfg(feature = "hmac")]
    #[must_use]
    pub fn credentials(mut self, credentials: Credentials) -> Self {
        self.credentials = Some(credentials);
        self
    }

    /// Sets the base URL of the spot group, which serves the spot market and the wallet, unified,
    /// margin, account and rebate sections.
    ///
    /// The value is a scheme and a host, such as `https://api.gateio.ws`, without a path and
    /// without a trailing slash. Every endpoint path carries its `/api/v4` prefix, so a path in
    /// the base URL would be sent twice. The default is `https://api.gateio.ws`.
    #[must_use]
    pub fn spot_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.spot_base_url = base_url.into();
        self
    }

    /// Sets the base URL of the futures group.
    ///
    /// The value is a scheme and a host, without a path and without a trailing slash, as for
    /// `spot_base_url`. The default is `https://api.gateio.ws`. Gate also serves the futures
    /// routes on `https://fx-api.gateio.ws`.
    #[cfg(feature = "futures")]
    #[must_use]
    pub fn futures_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.futures_base_url = base_url.into();
        self
    }

    /// Sets the Gate Channel ID that the client sends in the request header `X-Gate-Channel-Id`.
    ///
    /// Gate's broker page states that a broker with a Channel ID can "earn rebates from
    /// transactions of existing Gate users". The order still travels under your own API key.
    /// [`without_channel_id`](Self::without_channel_id) turns the header off.
    ///
    /// - routes: the two routes that create an order, `Spot::create_spot_order`
    ///   (`POST /api/v4/spot/orders`) and `Futures::create_futures_order`
    ///   (`POST /api/v4/futures/{settle}/orders`). No other route carries it, the price-triggered
    ///   orders, the trail orders and every cancel included.
    /// - signature: Gate's signed text has no header line, so the header is outside the signature.
    /// - refusal: Gate documents no answer to a missing or unknown Channel ID.
    ///
    /// Vendor page: <https://www.gate.com/broker>
    #[cfg(any(feature = "spot", feature = "futures"))]
    #[must_use]
    pub fn channel_id(mut self, channel_id: ChannelId) -> Self {
        self.channel_id = Some(channel_id);
        self
    }

    /// Turns the header `X-Gate-Channel-Id` off, so the client sends no Channel ID on any route.
    /// [`channel_id`](Self::channel_id) states where the header goes when it is on.
    #[cfg(any(feature = "spot", feature = "futures"))]
    #[must_use]
    pub fn without_channel_id(mut self) -> Self {
        self.channel_id = None;
        self
    }

    /// Builds the client.
    #[must_use]
    pub fn build(self) -> GateClient<T> {
        GateClient {
            shared: Shared {
                transport: self.transport,
                clock: self.clock,
                #[cfg(feature = "hmac")]
                credentials: self.credentials,
                spot_base_url: self.spot_base_url,
                #[cfg(feature = "futures")]
                futures_base_url: self.futures_base_url,
                #[cfg(any(feature = "spot", feature = "futures"))]
                channel_id: self.channel_id,
            },
        }
    }
}

#[cfg(test)]
mod tests;
