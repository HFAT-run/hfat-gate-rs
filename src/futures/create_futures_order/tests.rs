use hfat_core::http::Method;
use hfat_core::{Error, Price, Quantity};
use rust_decimal::Decimal;

use super::{CreateFuturesOrder, OrderSide};
use crate::futures::Settle;
use crate::futures::enums::{
    ActionMode, FinishAs, OrderStatus, PositionMarginMode, StpAct, TimeInForce,
};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport, channel_id_header};

/// The answer is the example that Gate prints for this route, because the crate's tests hold no
/// recorded answer of it. The order sells, so its `size` is negative in the body.
#[tokio::test]
async fn a_signed_sell_carries_a_negative_size_in_the_body_and_the_answer_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/vendor_examples/create_futures_order.json"),
        &[],
    ));
    let request = CreateFuturesOrder::limit(
        "BTC_USDT",
        OrderSide::Sell,
        Quantity::new(Decimal::new(5, 1)).unwrap(),
        Price::new(Decimal::new(60_000, 0)),
    )
    .tif(TimeInForce::Gtc)
    .iceberg(Quantity::new(Decimal::new(1, 1)).unwrap())
    .reduce_only(false)
    .text("t-my-order-001")
    .stp_act(StpAct::Cn)
    .pid(12_345)
    .market_order_slip_ratio(Decimal::new(3, 2))
    .pos_margin_mode(PositionMarginMode::Isolated)
    .action_mode(ActionMode::Full)
    .tpsl_tp_trigger_price(Decimal::new(58_000, 0))
    .tpsl_sl_trigger_price(Decimal::new(61_000, 0))
    .tpsl_tp_bbo_type("tp-bbo")
    .tpsl_sl_bbo_type("sl-bbo")
    .rpi_taker_access(false);

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .create_futures_order(request)
        .await
        .unwrap();

    let sent = transport.only_request();
    assert_eq!(channel_id_header(&sent), Some("hfat"));
    assert_signed(
        &sent,
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/orders",
        r#"{"contract":"BTC_USDT","size":"-0.5","price":"60000","tif":"gtc","iceberg":"0.1","reduce_only":false,"text":"t-my-order-001","stp_act":"cn","pid":12345,"market_order_slip_ratio":"0.03","pos_margin_mode":"isolated","action_mode":"FULL","tpsl_tp_trigger_price":"58000","tpsl_sl_trigger_price":"61000","tpsl_tp_bbo_type":"tp-bbo","tpsl_sl_bbo_type":"sl-bbo","rpi_taker_access":false}"#,
        Signature::Masked,
    );
    let order = answer.data;
    assert_eq!(order.id, 15_675_394);
    assert_eq!(order.create_time, Some(Decimal::new(1_546_569_968, 0)));
    assert_eq!(order.size, Some(Decimal::new(6024, 0)));
    assert_eq!(order.status, Some(OrderStatus::Finished));
    assert_eq!(order.finish_as, Some(FinishAs::Cancelled));
    assert_eq!(order.mkfr, Some(Decimal::new(-25, 5)));
    assert_eq!(order.text.as_deref(), Some("t-my-custom-id"));
}

#[test]
fn a_market_order_and_the_three_full_closes_send_the_bodies_of_gates_rules() {
    let market = CreateFuturesOrder::market(
        "BTC_USDT",
        OrderSide::Buy,
        Quantity::new(Decimal::new(2, 0)).unwrap(),
    );

    assert_eq!(
        serde_json::to_string(&market.body).unwrap(),
        r#"{"contract":"BTC_USDT","size":"2","price":"0","tif":"ioc"}"#
    );
    assert_eq!(
        serde_json::to_string(&CreateFuturesOrder::close("BTC_USDT").body).unwrap(),
        r#"{"contract":"BTC_USDT","size":"0","price":"0","tif":"ioc","close":true}"#
    );
    assert_eq!(
        serde_json::to_string(&CreateFuturesOrder::close_long("BTC_USDT").body).unwrap(),
        r#"{"contract":"BTC_USDT","size":"0","price":"0","tif":"ioc","reduce_only":true,"auto_size":"close_long"}"#
    );
    assert_eq!(
        serde_json::to_string(&CreateFuturesOrder::close_short("BTC_USDT").body).unwrap(),
        r#"{"contract":"BTC_USDT","size":"0","price":"0","tif":"ioc","reduce_only":true,"auto_size":"close_short"}"#
    );
}

#[tokio::test]
async fn a_sell_of_a_zero_quantity_sends_size_0_and_not_minus_0() {
    let transport = MockTransport::replying(Answer::json(r#"{"id":1}"#, &[]));

    signing_client(transport.clone())
        .futures(Settle::Usdt)
        .create_futures_order(CreateFuturesOrder::market(
            "BTC_USDT",
            OrderSide::Sell,
            Quantity::new(Decimal::ZERO).unwrap(),
        ))
        .await
        .unwrap();

    assert_eq!(
        std::str::from_utf8(transport.only_request().body()).unwrap(),
        r#"{"contract":"BTC_USDT","size":"0","price":"0","tif":"ioc"}"#
    );
}

/// Gate's rule counts at most 28 bytes after the `t-` prefix.
#[tokio::test]
async fn a_text_longer_than_28_bytes_after_its_prefix_is_refused_before_the_send() {
    let order = |text: String| {
        CreateFuturesOrder::market(
            "BTC_USDT",
            OrderSide::Buy,
            Quantity::new(Decimal::new(1, 0)).unwrap(),
        )
        .text(text)
    };
    let transport = MockTransport::replying(Answer::json(r#"{"id":1}"#, &[]));
    let client = signing_client(transport.clone());

    client
        .futures(Settle::Usdt)
        .create_futures_order(order(format!("t-{}", "a".repeat(28))))
        .await
        .unwrap();
    let refused = client
        .futures(Settle::Usdt)
        .create_futures_order(order(format!("t-{}", "a".repeat(29))))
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
