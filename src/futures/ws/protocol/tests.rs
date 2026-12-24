use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hfat_core::ws::{Message, MessageError, Protocol};
use hfat_core::{AuthKind, Clock};

use super::FuturesWebSocket;
use crate::futures::Settle;
use crate::futures::ws::{
    CandlestickInterval, Channel, ContractStatsInterval, ObuLevel, OrderBookLimit,
    OrderBookUpdateFrequency, OrderBookUpdateLevel, RpiOrderBookLimit, Subscription,
};

struct At(u64);

impl Clock for At {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(self.0)
    }
}

fn gate_at(seconds: u64) -> FuturesWebSocket {
    FuturesWebSocket::new(Settle::Usdt).with_clock(Arc::new(At(seconds)))
}

fn text(message: &Message) -> &str {
    std::str::from_utf8(message.as_bytes()).unwrap()
}

#[test]
fn the_handshake_names_the_settlement_currency_and_asks_for_decimal_sizes() {
    let handshake = FuturesWebSocket::new(Settle::Btc).handshake().unwrap();

    assert_eq!(handshake.uri(), "wss://fx-ws.gateio.ws/v4/ws/btc");
    assert_eq!(handshake.headers().len(), 1);
    assert_eq!(handshake.headers()["x-gate-size-decimal"], "1");
}

#[test]
fn microsecond_time_adds_its_header_and_keeps_the_decimal_sizes() {
    let handshake = FuturesWebSocket::new(Settle::Usdt)
        .with_base_url("wss://example.com")
        .with_microsecond_time()
        .handshake()
        .unwrap();

    assert_eq!(handshake.uri(), "wss://example.com/v4/ws/usdt");
    assert_eq!(handshake.headers().len(), 2);
    assert_eq!(handshake.headers()["x-gate-size-decimal"], "1");
    assert_eq!(handshake.headers()["timeunit"], "microsecond");
}

/// The texts are the requests that the vendor's page prints, with its time `123456`. Those for
/// `futures.order_book_update` with a level, for `futures.book_ticker`, for the two RPI channels, for
/// `futures.public_liquidates` and for `futures.adl_warning` follow the parameter tables of the page.
#[test]
fn each_subscription_is_written_as_the_vendors_page_prints_it() {
    let subscriptions = [
        Subscription::order_book("BTC_USDT", OrderBookLimit::Limit20),
        Subscription::order_book_update(
            "BTC_USDT",
            OrderBookUpdateFrequency::Milliseconds100,
            None,
        ),
        Subscription::order_book_update(
            "BTC_USDT",
            OrderBookUpdateFrequency::Milliseconds20,
            Some(OrderBookUpdateLevel::Level20),
        ),
        Subscription::book_ticker(["BTC_USDT", "ETH_USDT"]),
        Subscription::obu(["BTC_USDT"], ObuLevel::Level400),
        Subscription::rpi_order_book("BTC_USDT", RpiOrderBookLimit::Limit20),
        Subscription::rpi_obu(["BTC_USDT", "ETH_USDT"], ObuLevel::Level50),
        Subscription::tickers(["BTC_USDT"]),
        Subscription::trades(["BTC_USDT"]),
        Subscription::candlesticks("BTC_USDT", CandlestickInterval::Minutes1),
        Subscription::public_liquidates(["!all"]),
        Subscription::contract_info(["BTC_USDT"]),
        Subscription::contract_stats("BTC_USDT", ContractStatsInterval::Minutes1),
        Subscription::adl_warning(["BTC_USDT", "ETH_USDT"]),
    ];

    let messages = gate_at(123_456).subscribe(&subscriptions).unwrap();

    let texts: Vec<&str> = messages.iter().map(text).collect();
    assert_eq!(
        texts,
        [
            r#"{"time":123456,"channel":"futures.order_book","event":"subscribe","payload":["BTC_USDT","20","0"]}"#,
            r#"{"time":123456,"channel":"futures.order_book_update","event":"subscribe","payload":["BTC_USDT","100ms"]}"#,
            r#"{"time":123456,"channel":"futures.order_book_update","event":"subscribe","payload":["BTC_USDT","20ms","20"]}"#,
            r#"{"time":123456,"channel":"futures.book_ticker","event":"subscribe","payload":["BTC_USDT","ETH_USDT"]}"#,
            r#"{"time":123456,"channel":"futures.obu","event":"subscribe","payload":["ob.BTC_USDT.400"]}"#,
            r#"{"time":123456,"channel":"futures.rpi_order_book","event":"subscribe","payload":["BTC_USDT","20","0"]}"#,
            r#"{"time":123456,"channel":"futures.rpi_obu","event":"subscribe","payload":["rpi_ob.BTC_USDT.50","rpi_ob.ETH_USDT.50"]}"#,
            r#"{"time":123456,"channel":"futures.tickers","event":"subscribe","payload":["BTC_USDT"]}"#,
            r#"{"time":123456,"channel":"futures.trades","event":"subscribe","payload":["BTC_USDT"]}"#,
            r#"{"time":123456,"channel":"futures.candlesticks","event":"subscribe","payload":["1m","BTC_USDT"]}"#,
            r#"{"time":123456,"channel":"futures.public_liquidates","event":"subscribe","payload":["!all"]}"#,
            r#"{"time":123456,"channel":"futures.contract_info","event":"subscribe","payload":["BTC_USDT"]}"#,
            r#"{"time":123456,"channel":"futures.contract_stats","event":"subscribe","payload":["BTC_USDT","1m"]}"#,
            r#"{"time":123456,"channel":"futures.adl_warning","event":"subscribe","payload":["BTC_USDT","ETH_USDT"]}"#,
        ]
    );
}

#[test]
fn an_unsubscription_a_request_id_and_a_ping_are_written_as_gate_reads_them() {
    let limit = FuturesWebSocket::new(Settle::Usdt).idle_limit();
    assert_eq!(limit, Some(Duration::from_secs(60)));

    let gate = gate_at(123_456);
    let book = Subscription::obu(["BTC_USDT"], ObuLevel::Level400);

    assert_eq!(
        text(&gate.unsubscribe(std::slice::from_ref(&book)).unwrap()[0]),
        r#"{"time":123456,"channel":"futures.obu","event":"unsubscribe","payload":["ob.BTC_USDT.400"]}"#
    );
    assert_eq!(
        text(&gate.subscribe_with_id(7, &book).unwrap()),
        r#"{"id":7,"time":123456,"channel":"futures.obu","event":"subscribe","payload":["ob.BTC_USDT.400"]}"#
    );
    assert_eq!(
        text(&gate.ping().unwrap()),
        r#"{"time":123456,"channel":"futures.ping"}"#
    );
}

/// The parameters are those of the requests that the vendor's page prints for these channels.
#[test]
fn each_private_subscription_is_signed_and_names_its_parameters_in_the_order_of_the_vendors_page() {
    let user_and_contract: &[&str] = &["20011", "BTC_USDT"];
    let cases = [
        (orders(), Channel::Orders, user_and_contract),
        (
            Subscription::usertrades(20_011, "BTC_USDT"),
            Channel::Usertrades,
            user_and_contract,
        ),
        (
            Subscription::positions(20_011, "BTC_USDT"),
            Channel::Positions,
            user_and_contract,
        ),
        (
            Subscription::balances(20_011),
            Channel::Balances,
            &["20011"],
        ),
        (
            Subscription::liquidates(20_011, "BTC_USDT"),
            Channel::Liquidates,
            user_and_contract,
        ),
        (
            Subscription::auto_deleverages(20_011, "BTC_USDT"),
            Channel::AutoDeleverages,
            user_and_contract,
        ),
        (
            Subscription::position_closes(20_011, "BTC_USDT"),
            Channel::PositionCloses,
            user_and_contract,
        ),
        (
            Subscription::reduce_risk_limits(20_011, "BTC_USDT"),
            Channel::ReduceRiskLimits,
            user_and_contract,
        ),
        (
            Subscription::position_adl_rank("BTC_USDT"),
            Channel::PositionAdlRank,
            &["BTC_USDT"],
        ),
        (
            Subscription::orders_v2(20_011, ["BTC_USDT", "ETH_USDT"]),
            Channel::OrdersV2,
            &["20011", "BTC_USDT", "ETH_USDT"],
        ),
    ];
    for (subscription, channel, payload) in cases {
        assert_eq!(subscription.auth(), AuthKind::Signed, "{channel}");
        assert_eq!(subscription.topic().payload, payload, "{channel}");
        assert_eq!(subscription.topic().channel, channel);
    }
}

fn orders() -> Subscription {
    Subscription::orders(20_011, "BTC_USDT")
}

#[test]
fn a_private_subscription_without_credentials_builds_no_message() {
    let error = gate_at(123_456).subscribe(&[orders()]).unwrap_err();

    assert!(matches!(error, MessageError::Sign(_)), "{error:?}");
}

/// Python `hmac` and `hashlib` computed both signatures over
/// `channel=futures.orders&event=<event>&time=1761314123` with the secret `test-secret`.
#[cfg(feature = "hmac")]
#[test]
fn a_private_request_is_signed_over_its_channel_its_event_and_its_time() {
    let gate = gate_at(1_761_314_123).with_credentials(hfat_core::Credentials::hmac_sha512(
        "test-key",
        "test-secret",
    ));

    assert_eq!(
        text(&gate.subscribe(&[orders()]).unwrap()[0]),
        concat!(
            r#"{"time":1761314123,"channel":"futures.orders","event":"subscribe","#,
            r#""payload":["20011","BTC_USDT"],"auth":{"method":"api_key","KEY":"test-key","SIGN":""#,
            "b402d0bb5edb2a0f56514c1a62892c7b615157724bf15e784ee61c85d94d3448d724716c5cdfa1410bd359ed7a131584dd976d071b4de61b061b57280acaa31c",
            r#""}}"#
        )
    );
    assert_eq!(
        text(&gate.unsubscribe(&[orders()]).unwrap()[0]),
        concat!(
            r#"{"time":1761314123,"channel":"futures.orders","event":"unsubscribe","#,
            r#""payload":["20011","BTC_USDT"],"auth":{"method":"api_key","KEY":"test-key","SIGN":""#,
            "8f2be9c308268b9044bfae90021bfae0293927fc1dd8523ed278b468509aab9acba4c2ea982df49918fecba990d7761ded03362dcfba561f9809fc7a7705e206",
            r#""}}"#
        )
    );
}
