use hfat_core::Outcome;
use hfat_core::bytes::Bytes;
use hfat_core::http::StatusCode;
use serde::de::IgnoredAny;

use super::GateClient;
use crate::query::Query;
use crate::test_support::{Answer, MockTransport, PUBLIC_READ};
use crate::{Error, Label};

const BASE_URL: &str = "https://api.gateio.ws";

async fn call_replying(status: StatusCode, body: &str) -> Result<(), Error> {
    let client = GateClient::new(MockTransport::replying(Answer::with_status(
        status,
        body,
        &[],
    )));
    client
        .call::<IgnoredAny>(
            &PUBLIC_READ,
            BASE_URL,
            PUBLIC_READ.path_template,
            Query::new(),
            Bytes::new(),
        )
        .await
        .map(|_| ())
}

#[tokio::test]
async fn a_body_with_a_label_is_an_api_error_whatever_the_status_and_the_outcome_follows_the_label()
{
    let cases = [
        (
            StatusCode::BAD_REQUEST,
            r#"{"label":"CONTRACT_NOT_FOUND"}"#,
            Label::ContractNotFound,
            None,
            Outcome::Rejected,
        ),
        (
            StatusCode::OK,
            r#"{"label":"REQUEST_EXPIRED","message":"Timestamp is too far"}"#,
            Label::RequestExpired,
            Some("Timestamp is too far"),
            Outcome::Rejected,
        ),
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            r#"{"label":"INTERNAL"}"#,
            Label::Internal,
            None,
            Outcome::Unknown,
        ),
        (
            StatusCode::BAD_REQUEST,
            r#"{"label":"DUPLICATE_REQUEST"}"#,
            Label::DuplicateRequest,
            None,
            Outcome::Unknown,
        ),
        (
            StatusCode::BAD_REQUEST,
            r#"{"label":"A_LABEL_OF_A_LATER_RELEASE"}"#,
            Label::Unknown("A_LABEL_OF_A_LATER_RELEASE".to_owned()),
            None,
            Outcome::Unknown,
        ),
    ];

    for (status, body, label, message, outcome) in cases {
        let error = call_replying(status, body).await.unwrap_err();

        assert!(
            matches!(&error, Error::Api { status: got, error: api, .. }
                if *got == status && api.label() == Some(&label) && api.message() == message),
            "{body}: {error:?}"
        );
        assert_eq!(error.outcome(), outcome, "{body}");
    }
}

#[tokio::test]
async fn the_duplicate_labels_say_to_query_the_order_and_the_rate_and_clock_labels_say_what_to_fix()
{
    let cases = [
        (r#"{"label":"DUPLICATE_REQUEST"}"#, "Query the order"),
        (r#"{"label":"ORDER_EXISTS"}"#, "Query the order"),
        (r#"{"label":"TOO_MANY_REQUESTS"}"#, "X-Gate-RateLimit"),
        (r#"{"label":"REQUEST_EXPIRED"}"#, "sync_clock"),
    ];

    for (body, phrase) in cases {
        let error = call_replying(StatusCode::BAD_REQUEST, body)
            .await
            .unwrap_err();

        assert!(
            error.hint().is_some_and(|hint| hint.contains(phrase)),
            "{body}: {:?}",
            error.hint()
        );
    }
}

#[tokio::test]
async fn a_failure_status_with_a_body_that_is_not_the_error_body_of_gate_is_an_http_error() {
    let error = call_replying(StatusCode::BAD_GATEWAY, "<html>bad gateway</html>")
        .await
        .unwrap_err();

    assert!(
        matches!(&error, Error::Http { status, .. } if *status == StatusCode::BAD_GATEWAY),
        "{error:?}"
    );
    assert_eq!(error.outcome(), Outcome::Unknown);
}

#[tokio::test]
async fn a_success_status_with_a_body_that_does_not_decode_states_acceptance() {
    let error = call_replying(StatusCode::OK, "not json").await.unwrap_err();

    assert!(
        matches!(
            &error,
            Error::Decode {
                acceptance_stated: true,
                ..
            }
        ),
        "{error:?}"
    );
    assert_eq!(error.outcome(), Outcome::SucceededUnreadable);
}

#[cfg(feature = "futures")]
mod enveloped {
    use serde::de::DeserializeOwned;

    use super::*;
    use crate::{ApiError, ErrorCode};

    async fn call_enveloped_replying<R: DeserializeOwned>(
        status: StatusCode,
        body: &str,
    ) -> Result<(), Error> {
        let client = GateClient::new(MockTransport::replying(Answer::with_status(
            status,
            body,
            &[],
        )));
        client
            .call_enveloped::<R>(
                &PUBLIC_READ,
                BASE_URL,
                PUBLIC_READ.path_template,
                Query::new(),
                Bytes::new(),
            )
            .await
            .map(|_| ())
    }

    #[tokio::test]
    async fn the_code_of_the_envelope_decides_and_a_label_body_is_read_first() {
        let refused = call_enveloped_replying::<IgnoredAny>(
            StatusCode::OK,
            r#"{"code":-1,"message":"Failed to terminate","timestamp":1761314123000}"#,
        )
        .await
        .unwrap_err();
        let expected =
            ApiError::from_code(ErrorCode::Code1, Some("Failed to terminate".to_owned()));
        assert!(
            matches!(&refused, Error::Api { status, error, .. }
                if *status == StatusCode::OK && *error == expected),
            "{refused:?}"
        );
        assert_eq!(refused.outcome(), Outcome::Unknown);
        assert!(
            refused
                .hint()
                .is_some_and(|hint| hint.contains("list_futures_trail_orders")),
            "{:?}",
            refused.hint()
        );

        let signature_refusal = call_enveloped_replying::<IgnoredAny>(
            StatusCode::UNAUTHORIZED,
            r#"{"label":"INVALID_SIGNATURE","message":"Signature mismatch"}"#,
        )
        .await
        .unwrap_err();
        assert!(
            matches!(&signature_refusal, Error::Api { error, .. }
                if error.label() == Some(&Label::InvalidSignature)),
            "{signature_refusal:?}"
        );

        let undecodable = [
            (r#"{"code":0,"data":{}}"#, true),
            (r#"{"message":"no code","data":{}}"#, false),
            (r#"[{"code":0}]"#, false),
        ];
        for (body, acceptance) in undecodable {
            let error = call_enveloped_replying::<u8>(StatusCode::OK, body)
                .await
                .unwrap_err();

            assert!(
                matches!(&error, Error::Decode { acceptance_stated, .. }
                    if *acceptance_stated == acceptance),
                "{body}: {error:?}"
            );
        }

        call_enveloped_replying::<IgnoredAny>(StatusCode::OK, r#"{"code":0,"data":{}}"#)
            .await
            .unwrap();
    }
}

#[cfg(feature = "hmac")]
mod signing {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use hfat_core::http::Request;
    use hfat_core::{Clock, Credentials, Endpoint, Transport};

    use super::*;
    use crate::EndpointId;
    use crate::test_support::SIGNED_LIST;

    /// The time of the signing examples, in seconds.
    const SIGNING_TIME: u64 = 1_761_314_123;

    /// A clock that reads `seconds` and adds `step` after each read.
    struct SecondsClock {
        seconds: AtomicU64,
        step: u64,
    }

    impl Clock for SecondsClock {
        fn now(&self) -> SystemTime {
            let seconds = self.seconds.fetch_add(self.step, Ordering::Relaxed);
            UNIX_EPOCH + Duration::from_secs(seconds)
        }
    }

    fn signing_client(credentials: Credentials) -> GateClient<MockTransport> {
        GateClient::builder(MockTransport::default())
            .credentials(credentials)
            .clock(Arc::new(SecondsClock {
                seconds: AtomicU64::new(SIGNING_TIME),
                step: 0,
            }))
            .build()
    }

    fn test_credentials() -> Credentials {
        Credentials::hmac_sha512("test-key", "test-secret")
    }

    #[test]
    fn a_signed_get_carries_the_key_as_sensitive_the_timestamp_and_the_decimal_size_header() {
        let mut query = Query::new();
        query.push("currency_pair", "BTC_USDT");
        query.push("status", "open");
        query.push("limit", 50);

        let request = signing_client(test_credentials())
            .build_request(
                &SIGNED_LIST,
                BASE_URL,
                SIGNED_LIST.path_template,
                &query,
                &Bytes::new(),
            )
            .unwrap();

        assert_eq!(
            request.uri(),
            "https://api.gateio.ws/api/v4/spot/orders?currency_pair=BTC_USDT&status=open&limit=50"
        );
        assert_eq!(request.headers()["key"], "test-key");
        assert!(request.headers()["key"].is_sensitive());
        assert_eq!(request.headers()["timestamp"], "1761314123");
        assert_eq!(request.headers()["x-gate-size-decimal"], "1");
        assert!(!request.headers().contains_key("content-type"));
    }

    #[test]
    fn a_public_request_carries_neither_a_key_nor_a_signature() {
        let request = signing_client(test_credentials())
            .build_request(
                &PUBLIC_READ,
                BASE_URL,
                PUBLIC_READ.path_template,
                &Query::new(),
                &Bytes::new(),
            )
            .unwrap();

        assert_eq!(request.headers()["x-gate-size-decimal"], "1");
        for name in ["key", "sign", "timestamp"] {
            assert!(!request.headers().contains_key(name), "{name}");
        }
    }

    #[test]
    fn a_key_that_is_not_hmac_sha512_is_refused_before_it_signs() {
        let client = signing_client(Credentials::hmac_sha256("test-key", "test-secret"));

        let error = client
            .build_request(
                &SIGNED_LIST,
                BASE_URL,
                SIGNED_LIST.path_template,
                &Query::new(),
                &Bytes::new(),
            )
            .unwrap_err();

        assert!(error.to_string().contains("SHA-512"), "{error}");
    }

    #[tokio::test]
    async fn a_signed_call_without_credentials_sends_nothing() {
        let transport = MockTransport::default();
        let client = GateClient::new(transport.clone());

        let error = client
            .call::<IgnoredAny>(
                &SIGNED_LIST,
                BASE_URL,
                SIGNED_LIST.path_template,
                Query::new(),
                Bytes::new(),
            )
            .await
            .expect_err("a signed call without credentials should fail");

        assert!(matches!(error, Error::Sign(_)), "{error:?}");
        assert_eq!(error.outcome(), Outcome::NotSent);
        assert!(transport.requests().is_empty());
    }

    /// A transport that retries: it calls the signing closure twice for one call, the way a
    /// middleware does, and records every request it built.
    struct RetryingTransport {
        built: Mutex<Vec<Request<Bytes>>>,
    }

    impl Transport<EndpointId> for RetryingTransport {
        #[allow(
            clippy::unused_async_trait_impl,
            reason = "the trait method returns a future, and this scripted transport has no I/O to await"
        )]
        async fn send(
            &self,
            _endpoint: &Endpoint<EndpointId>,
            build: &hfat_core::BuildRequest<'_>,
        ) -> Result<hfat_core::http::Response<Bytes>, hfat_core::TransportError> {
            for _ in 0..2 {
                let request = build()?;
                self.built.lock().unwrap().push(request);
            }
            Ok(hfat_core::http::Response::new(Bytes::from_static(b"{}")))
        }
    }

    #[tokio::test]
    async fn a_call_signs_again_on_every_attempt_so_a_retry_carries_a_fresh_timestamp_and_signature()
     {
        let client = GateClient::builder(RetryingTransport {
            built: Mutex::new(Vec::new()),
        })
        .credentials(test_credentials())
        .clock(Arc::new(SecondsClock {
            seconds: AtomicU64::new(1_000),
            step: 1,
        }))
        .build();

        client
            .call::<IgnoredAny>(
                &SIGNED_LIST,
                BASE_URL,
                SIGNED_LIST.path_template,
                Query::new(),
                Bytes::new(),
            )
            .await
            .unwrap();

        let built = client.shared.transport.built.lock().unwrap();
        let timestamps: Vec<&str> = built
            .iter()
            .map(|request| request.headers()["timestamp"].to_str().unwrap())
            .collect();
        assert_eq!(timestamps, ["1000", "1001"]);
        assert_ne!(built[0].headers()["sign"], built[1].headers()["sign"]);
    }
}
