use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hfat_core::ws::{Message, Protocol};
use hfat_core::{AuthKind, Clock};

use super::SpotWebSocket;
use crate::spot::ws::{
    CandlestickInterval, Channel, ObuLevel, OrderBookDepth, OrderBookInterval,
    OrderBookUpdateFrequency, Subscription,
};

struct At(u64);

impl Clock for At {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(self.0)
    }
}

fn gate_at(seconds: u64) -> SpotWebSocket {
    SpotWebSocket::new().with_clock(Arc::new(At(seconds)))
}

fn text(message: &Message) -> &str {
    std::str::from_utf8(message.as_bytes()).unwrap()
}

#[test]
fn the_handshake_names_the_spot_market_and_adds_only_the_header_that_was_asked_for() {
    let handshake = SpotWebSocket::new().handshake().unwrap();

    assert_eq!(handshake.uri(), "wss://api.gateio.ws/ws/v4/");
    assert_eq!(handshake.headers().len(), 0);

    let handshake = SpotWebSocket::new()
        .with_base_url("wss://example.com")
        .with_microsecond_time()
        .handshake()
        .unwrap();

    assert_eq!(handshake.uri(), "wss://example.com/ws/v4/");
    assert_eq!(handshake.headers().len(), 1);
    assert_eq!(handshake.headers()["timeunit"], "microsecond");
}

/// The texts are the requests that Gate documents for each channel.
#[test]
fn each_subscription_is_written_as_gate_documents_it() {
    let subscriptions = [
        Subscription::order_book(
            "BTC_USDT",
            OrderBookDepth::Depth5,
            OrderBookInterval::Milliseconds100,
        ),
        Subscription::order_book_update("BTC_USDT", OrderBookUpdateFrequency::Milliseconds100),
        Subscription::book_ticker(["BTC_USDT"]),
        Subscription::obu(["BTC_USDT"], ObuLevel::Level400),
        Subscription::tickers(["BTC_USDT"]),
        Subscription::trades(["BTC_USDT"]),
        Subscription::trades_v2(["BTC_USDT"]),
        Subscription::candlesticks("BTC_USDT", CandlestickInterval::Minutes1),
    ];

    let messages = gate_at(1_761_314_123).subscribe(&subscriptions).unwrap();

    let texts: Vec<&str> = messages.iter().map(text).collect();
    assert_eq!(
        texts,
        [
            r#"{"time":1761314123,"channel":"spot.order_book","event":"subscribe","payload":["BTC_USDT","5","100ms"]}"#,
            r#"{"time":1761314123,"channel":"spot.order_book_update","event":"subscribe","payload":["BTC_USDT","100ms"]}"#,
            r#"{"time":1761314123,"channel":"spot.book_ticker","event":"subscribe","payload":["BTC_USDT"]}"#,
            r#"{"time":1761314123,"channel":"spot.obu","event":"subscribe","payload":["ob.BTC_USDT.400"]}"#,
            r#"{"time":1761314123,"channel":"spot.tickers","event":"subscribe","payload":["BTC_USDT"]}"#,
            r#"{"time":1761314123,"channel":"spot.trades","event":"subscribe","payload":["BTC_USDT"]}"#,
            r#"{"time":1761314123,"channel":"spot.trades_v2","event":"subscribe","payload":["BTC_USDT"]}"#,
            r#"{"time":1761314123,"channel":"spot.candlesticks","event":"subscribe","payload":["1m","BTC_USDT"]}"#,
        ]
    );
}

#[test]
fn an_unsubscription_a_request_id_and_a_ping_are_written_as_gate_reads_them() {
    let limit = SpotWebSocket::new().idle_limit();
    assert_eq!(limit, Some(Duration::from_secs(60)));

    let gate = gate_at(1_761_314_123);
    let book = Subscription::obu(["BTC_USDT"], ObuLevel::Level50);

    assert_eq!(
        text(&gate.unsubscribe(std::slice::from_ref(&book)).unwrap()[0]),
        r#"{"time":1761314123,"channel":"spot.obu","event":"unsubscribe","payload":["ob.BTC_USDT.50"]}"#
    );
    assert_eq!(
        text(&gate.subscribe_with_id(7, &book).unwrap()),
        r#"{"id":7,"time":1761314123,"channel":"spot.obu","event":"subscribe","payload":["ob.BTC_USDT.50"]}"#
    );
    assert_eq!(
        text(&gate.ping().unwrap()),
        r#"{"time":1761314123,"channel":"spot.ping"}"#
    );
}

/// The parameters are those of the requests that the vendor's page prints for these channels.
#[test]
fn each_private_subscription_is_signed_and_names_the_parameters_of_the_vendors_page() {
    let pairs = ["BTC_USDT", "ETH_USDT"];
    let cases: [(Subscription, Channel, &[&str]); 10] = [
        (Subscription::orders(pairs), Channel::Orders, &pairs),
        (Subscription::usertrades(pairs), Channel::Usertrades, &pairs),
        (Subscription::orders_v2(pairs), Channel::OrdersV2, &pairs),
        (
            Subscription::usertrades_v2(pairs),
            Channel::UsertradesV2,
            &pairs,
        ),
        (Subscription::balances(), Channel::Balances, &[]),
        (
            Subscription::margin_balances(),
            Channel::MarginBalances,
            &[],
        ),
        (
            Subscription::funding_balances(),
            Channel::FundingBalances,
            &[],
        ),
        (Subscription::cross_balances(), Channel::CrossBalances, &[]),
        (Subscription::cross_loan(), Channel::CrossLoan, &[]),
        (
            Subscription::priceorders(pairs),
            Channel::Priceorders,
            &pairs,
        ),
    ];
    for (subscription, channel, payload) in cases {
        assert_eq!(subscription.auth(), AuthKind::Signed, "{channel}");
        assert_eq!(subscription.topic().payload, payload, "{channel}");
        assert_eq!(subscription.topic().channel, channel);
    }
}

/// Python `hmac` and `hashlib` computed the signature over
/// `channel=spot.orders&event=subscribe&time=1761314123` with the secret `test-secret`.
#[cfg(feature = "hmac")]
#[test]
fn a_private_subscription_is_signed_with_the_credentials_of_the_protocol() {
    use hfat_core::Credentials;

    let orders = Subscription::raw(
        Channel::from("spot.orders"),
        vec!["BTC_USDT".to_owned()],
        AuthKind::Signed,
    );
    let gate = gate_at(1_761_314_123)
        .with_credentials(Credentials::hmac_sha512("test-key", "test-secret"));

    assert_eq!(
        text(&gate.subscribe(&[orders]).unwrap()[0]),
        concat!(
            r#"{"time":1761314123,"channel":"spot.orders","event":"subscribe","#,
            r#""payload":["BTC_USDT"],"auth":{"method":"api_key","KEY":"test-key","SIGN":""#,
            "77712a45f7210e5dc432baaee9de7e55fd4ac3693e699788bc391fa2644b8955ca927288875efb8b5238575661593ebaf41c159d19c03d5e594e26d467a7900b",
            r#""}}"#
        )
    );
}
