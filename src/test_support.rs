//! A transport for the tests of this crate: it answers from a script and records what it was
//! asked to send.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use hfat_core::bytes::Bytes;
use hfat_core::http::{HeaderMap, HeaderName, HeaderValue, Method, Request, Response, StatusCode};
use hfat_core::{AuthKind, BuildRequest, Endpoint, Transport, TransportError};

use crate::EndpointId;

#[cfg(all(
    feature = "hmac",
    any(
        feature = "spot",
        feature = "futures",
        feature = "wallet",
        feature = "unified"
    )
))]
pub(crate) mod signed;

/// One scripted answer.
pub(crate) struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl Answer {
    /// An HTTP 200 answer with a JSON body and the given headers.
    pub(crate) fn json(body: &str, headers: &[(&str, &str)]) -> Self {
        Self::with_status(StatusCode::OK, body, headers)
    }

    /// An answer with any status.
    pub(crate) fn with_status(status: StatusCode, body: &str, headers: &[(&str, &str)]) -> Self {
        let mut map = HeaderMap::new();
        for (name, value) in headers {
            map.append(
                HeaderName::from_bytes(name.as_bytes()).unwrap(),
                HeaderValue::from_str(value).unwrap(),
            );
        }
        Self {
            status,
            headers: map,
            body: Bytes::from(body.to_owned()),
        }
    }
}

#[derive(Default)]
struct Recorded {
    answers: VecDeque<Answer>,
    requests: Vec<Request<Bytes>>,
    endpoints: Vec<EndpointId>,
}

/// Answers each call with the next scripted answer, builds the request exactly once per call and
/// records it. Clones share the script and the record.
#[derive(Clone, Default)]
pub(crate) struct MockTransport {
    recorded: Arc<Mutex<Recorded>>,
}

impl MockTransport {
    /// A transport with one answer.
    pub(crate) fn replying(answer: Answer) -> Self {
        let transport = Self::default();
        transport.recorded.lock().unwrap().answers.push_back(answer);
        transport
    }

    /// The requests that were built so far, oldest first.
    pub(crate) fn requests(&self) -> Vec<Request<Bytes>> {
        self.recorded.lock().unwrap().requests.clone()
    }

    /// The only request that was built.
    pub(crate) fn only_request(&self) -> Request<Bytes> {
        let mut requests = self.requests();
        assert_eq!(requests.len(), 1, "expected exactly one request");
        requests.remove(0)
    }

    /// The endpoint id of the only call.
    pub(crate) fn only_endpoint(&self) -> EndpointId {
        let recorded = self.recorded.lock().unwrap();
        assert_eq!(recorded.endpoints.len(), 1, "expected exactly one call");
        recorded.endpoints[0]
    }
}

impl Transport<EndpointId> for MockTransport {
    #[allow(
        clippy::unused_async_trait_impl,
        reason = "the trait method returns a future, and this scripted transport has no I/O to await"
    )]
    async fn send(
        &self,
        endpoint: &Endpoint<EndpointId>,
        build: &BuildRequest<'_>,
    ) -> Result<Response<Bytes>, TransportError> {
        let request = build()?;
        let mut recorded = self.recorded.lock().unwrap();
        recorded.requests.push(request);
        recorded.endpoints.push(endpoint.id);
        let answer = recorded
            .answers
            .pop_front()
            .expect("the test should script one answer per call");
        let mut response = Response::new(answer.body);
        *response.status_mut() = answer.status;
        *response.headers_mut() = answer.headers;
        Ok(response)
    }
}

/// The value of the header `X-Gate-Channel-Id` of a request, the Gate Channel ID. `None` when the
/// request carries no such header.
#[cfg(all(feature = "hmac", any(feature = "spot", feature = "futures")))]
pub(crate) fn channel_id_header(request: &Request<Bytes>) -> Option<&str> {
    request.headers().get("x-gate-channel-id").map(|value| {
        value.to_str().expect(
            "the channel id header should be ASCII because ChannelId::new accepts a-z and 0-9 only",
        )
    })
}

pub(crate) const PUBLIC_READ: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::ServerTime,
    Method::GET,
    "/api/v4/spot/time",
    AuthKind::Public,
);

#[cfg(feature = "hmac")]
pub(crate) const SIGNED_LIST: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::ServerTime,
    Method::GET,
    "/api/v4/spot/orders",
    AuthKind::Signed,
);
