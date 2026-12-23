use hfat_core::Quantity;
use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::CreateFuturesTrailOrder;
use crate::Error;
use crate::futures::enums::{CreateTrailOrderPriceType, PositionMarginMode, PositionMode};
use crate::futures::{OrderSide, Settle};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the members of a recorded answer, with values that are test data. The
/// order sells, so its `amount` is negative in the body.
#[tokio::test]
async fn a_signed_sell_carries_a_negative_amount_and_every_parameter_in_the_body() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/create_futures_trail_order.json"),
        &[],
    ));
    let request = CreateFuturesTrailOrder::new(
        "BTC_USDT",
        OrderSide::Sell,
        Quantity::new(Decimal::new(2, 0)).unwrap(),
        CreateTrailOrderPriceType::Mark,
    )
    .activation_price(Decimal::new(61_000, 0))
    .is_gte(true)
    .price_offset("0.5%")
    .reduce_only(true)
    .position_related(true)
    .text("t-trail-1")
    .pos_margin_mode(PositionMarginMode::Isolated)
    .position_mode(PositionMode::Single);

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .create_futures_trail_order(request)
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/autoorder/v1/trail/create",
        r#"{"contract":"BTC_USDT","amount":"-2","activation_price":"61000","is_gte":true,"price_type":3,"price_offset":"0.5%","reduce_only":true,"position_related":true,"text":"t-trail-1","pos_margin_mode":"isolated","position_mode":"single"}"#,
        Signature::Masked,
    );
    assert_eq!(answer.data.code, 0);
    assert_eq!(answer.data.data.unwrap().id, Some(1_283_310));
    assert_eq!(answer.data.timestamp, Some(1_761_314_123_000));
}

#[tokio::test]
async fn position_related_without_reduce_only_is_refused_and_nothing_is_sent() {
    let without_reduce_only = || {
        CreateFuturesTrailOrder::new(
            "BTC_USDT",
            OrderSide::Sell,
            Quantity::new(Decimal::new(2, 0)).unwrap(),
            CreateTrailOrderPriceType::Latest,
        )
        .position_related(true)
    };

    for request in [
        without_reduce_only(),
        without_reduce_only().reduce_only(false),
    ] {
        let transport = MockTransport::default();

        let error = signing_client(transport.clone())
            .futures(Settle::Usdt)
            .create_futures_trail_order(request)
            .await
            .unwrap_err();

        assert!(
            matches!(&error, Error::Unsupported { what } if what.contains("position_related")),
            "{error:?}"
        );
        assert!(transport.requests().is_empty());
    }
}
