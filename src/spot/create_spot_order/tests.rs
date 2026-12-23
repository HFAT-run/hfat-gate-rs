use hfat_core::http::Method;
use hfat_core::{Error, Price, Quantity};
use rust_decimal::Decimal;

use super::CreateSpotOrder;
use crate::spot::enums::{ActionMode, OrderAccount, OrderStatus, StpAct, TimeInForce, TradeSide};
use crate::spot::types::OrderStopPrices;
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport, channel_id_header};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer.
///
/// The test holds the literal signature of a request with a body and an empty query: the fourth
/// line of the signed text is the SHA-512 of the body, and the query line is empty.
#[tokio::test]
async fn a_signed_order_carries_the_literal_body_and_signature_and_the_answer_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/spot/constructed/create_spot_order.json"),
        &[],
    ));
    let request = CreateSpotOrder::limit(
        "BTC_USDT",
        TradeSide::Buy,
        Quantity::new(Decimal::new(1, 3)).unwrap(),
        Price::new(Decimal::new(60_000, 0)),
    )
    .account(OrderAccount::Spot)
    .time_in_force(TimeInForce::Gtc)
    .text("t-my-order-001")
    .stp_act(StpAct::Cn)
    .iceberg(Quantity::new(Decimal::new(5, 4)).unwrap())
    .auto_borrow(false)
    .auto_repay(false)
    .stop_profit(
        OrderStopPrices::new()
            .trigger_price(Decimal::new(67_000, 0))
            .order_price(Price::new(Decimal::new(67_000, 0))),
    )
    .stop_loss(
        OrderStopPrices::new()
            .trigger_price(Decimal::new(59_000, 0))
            .order_price(Price::new(Decimal::new(58_990, 0))),
    )
    .slippage(Decimal::new(3, 2))
    .action_mode(ActionMode::Full)
    .use_earn(true)
    .trade_quote("USDC")
    .rpi_taker_access(false);

    let answer = signing_client(transport.clone())
        .spot()
        .create_spot_order(request)
        .await
        .unwrap();

    let sent = transport.only_request();
    assert_eq!(channel_id_header(&sent), Some("hfat"));
    assert_signed(
        &sent,
        &Method::POST,
        "https://api.gateio.ws/api/v4/spot/orders",
        r#"{"currency_pair":"BTC_USDT","trade_quote":"USDC","side":"buy","amount":"0.001","price":"60000","type":"limit","account":"spot","time_in_force":"gtc","text":"t-my-order-001","stp_act":"cn","iceberg":"0.0005","auto_borrow":false,"auto_repay":false,"stop_profit":{"trigger_price":"67000","order_price":"67000"},"stop_loss":{"trigger_price":"59000","order_price":"58990"},"slippage":"0.03","action_mode":"FULL","use_earn":true,"rpi_taker_access":false}"#,
        Signature::Literal(
            "0dc3a6c1a6278c11873de38c9007e7345597e54508ca7560fff469d82881af1b545ad423b26bbfcbe66413804aa52f6de2e0292805f54e9883b920499da36b9c",
        ),
    );
    let order = answer.data;
    assert_eq!(order.id, "12345678902");
    assert_eq!(order.text.as_deref(), Some("t-my-order-001"));
    assert_eq!(order.status, Some(OrderStatus::Open));
    assert_eq!(order.left, Some(Decimal::new(1, 3)));
}

#[test]
fn a_market_order_sends_its_side_the_type_market_its_time_in_force_and_no_price() {
    let buy = CreateSpotOrder::market_buy(
        "BTC_USDT",
        Quantity::new(Decimal::new(10, 0)).unwrap(),
        TimeInForce::Ioc,
    );
    let sell = CreateSpotOrder::market_sell(
        "BTC_USDT",
        Quantity::new(Decimal::new(1, 3)).unwrap(),
        TimeInForce::Fok,
    );

    assert_eq!(
        serde_json::to_string(&buy.body).unwrap(),
        r#"{"currency_pair":"BTC_USDT","side":"buy","amount":"10","type":"market","time_in_force":"ioc"}"#
    );
    assert_eq!(
        serde_json::to_string(&sell.body).unwrap(),
        r#"{"currency_pair":"BTC_USDT","side":"sell","amount":"0.001","type":"market","time_in_force":"fok"}"#
    );
}

/// Gate's rule counts at most 28 bytes after the `t-` prefix.
#[tokio::test]
async fn a_text_longer_than_28_bytes_after_its_prefix_is_refused_before_the_send() {
    let order = |text: String| {
        CreateSpotOrder::raw(
            "BTC_USDT",
            TradeSide::Buy,
            Quantity::new(Decimal::new(1, 3)).unwrap(),
        )
        .text(text)
    };
    let transport = MockTransport::replying(Answer::json(r#"{"id":"1"}"#, &[]));
    let client = signing_client(transport.clone());

    client
        .spot()
        .create_spot_order(order(format!("t-{}", "a".repeat(28))))
        .await
        .unwrap();
    let refused = client
        .spot()
        .create_spot_order(order(format!("t-{}", "a".repeat(29))))
        .await
        .unwrap_err();

    assert!(
        matches!(
            refused,
            Error::Limit {
                field: "text",
                limit: 28,
                actual: 29
            }
        ),
        "expected Limit, got {refused:?}"
    );
    assert_eq!(transport.requests().len(), 1, "the refused order was sent");
}
