//! A client that signs with a fixed key at a fixed time, and the check of a signed request
//! against a signature that a separate implementation computed.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hfat_core::bytes::Bytes;
use hfat_core::http::{Method, Request};
use hfat_core::{Clock, Credentials};

use super::MockTransport;
use crate::GateClient;

/// The time of every signed request of the endpoint tests.
///
/// - unit: seconds since 1970-01-01 UTC.
const SIGNING_TIME: u64 = 1_761_314_123;

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(SIGNING_TIME)
    }
}

/// A client with the key `test-key` and the secret `test-secret`, whose clock reads
/// `SIGNING_TIME`.
pub(crate) fn signing_client(transport: MockTransport) -> GateClient<MockTransport> {
    GateClient::builder(transport)
        .credentials(Credentials::hmac_sha512("test-key", "test-secret"))
        .clock(Arc::new(FixedClock))
        .build()
}

/// What a signed-request check asserts about the `Sign` header.
///
/// - why: the shared signer builds the same five-line text for every endpoint of one form, where
///   a form is how it reads the path, the query and the body. One literal per form therefore
///   catches every break of the signer, and a literal in any other endpoint test fails only
///   together with the tests of its form.
/// - forms: the query as sent and unsorted (`list_spot_orders`), a body (`create_spot_order`), a
///   filled path with a percent-encoded path parameter (`get_futures_position`), and a `POST` with
///   its parameters in the query and an empty body (`set_leverage_for_mode`).
#[derive(Clone, Copy)]
pub(crate) enum Signature<'a> {
    /// A literal that Python `hmac` and `hashlib` computed over Gate's five-line text. The signer
    /// under test never produces it.
    Literal(&'a str),
    /// The header is present and not empty. Its value is left to the tests that hold a literal.
    Masked,
}

/// Asserts that `request` is a signed `GET` of `uri` without a body, the whole query included,
/// signed at `SIGNING_TIME`, with the `Sign` header that `signature` states.
pub(crate) fn assert_signed_get(request: &Request<Bytes>, uri: &str, signature: Signature<'_>) {
    assert_signed(request, &Method::GET, uri, "", signature);
}

/// Asserts that `request` is a signed `method` of `uri` with the body text `body`, empty for no
/// body, signed at `SIGNING_TIME`, with the `Sign` header that `signature` states. A request with
/// a body carries `Content-Type: application/json`.
///
/// A literal signature is over Gate's five-line text, whose fourth line is the SHA-512 of `body`.
pub(crate) fn assert_signed(
    request: &Request<Bytes>,
    method: &Method,
    uri: &str,
    body: &str,
    signature: Signature<'_>,
) {
    assert_eq!(request.method(), method);
    assert_eq!(request.uri(), uri);
    assert_eq!(std::str::from_utf8(request.body()).unwrap(), body);
    assert_eq!(
        request
            .headers()
            .get("content-type")
            .map(|value| value.to_str().unwrap()),
        (!body.is_empty()).then_some("application/json")
    );
    assert_eq!(request.headers()["key"], "test-key");
    assert_eq!(request.headers()["timestamp"], "1761314123");
    match signature {
        Signature::Literal(literal) => assert_eq!(request.headers()["sign"], literal),
        Signature::Masked => assert!(!request.headers()["sign"].is_empty()),
    }
}
