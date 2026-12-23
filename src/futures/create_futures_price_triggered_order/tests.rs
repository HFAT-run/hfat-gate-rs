use hfat_core::http::{Method, StatusCode};
use hfat_core::{Price, Quantity};
use rust_decimal::Decimal;

use super::{
    CreateFuturesInitialOrder, CreateFuturesPriceTrigger, CreateFuturesPriceTriggeredOrder,
};
use crate::futures::enums::{
    CreatePriceOrderType, PositionMarginMode, PositionMode, PriceOrderStatus,
    PriceOrderTimeInForce, PriceTriggerPriceType, PriceTriggerRule, PriceTriggerStrategyType,
};
use crate::futures::{OrderSide, Settle};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the members and JSON types of a recorded answer, the whole order with
/// HTTP 200 (sourced 2026-10-30), with values that are test data. The order sells, so its `amount`
/// is negative in the body.
#[tokio::test]
async fn a_signed_sell_carries_a_negative_amount_and_the_whole_order_answer_decodes_with_its_id() {
    let transport = MockTransport::replying(Answer::with_status(
        StatusCode::OK,
        include_str!(
            "../../../tests/fixtures/futures/constructed/create_futures_price_triggered_order.json"
        ),
        &[],
    ));
    let request = CreateFuturesPriceTriggeredOrder::new(
        "BTC_USDT",
        CreateFuturesPriceTrigger::new(
            Decimal::new(60_000, 0),
            PriceTriggerRule::GreaterThanOrEqual,
        )
        .strategy_type(PriceTriggerStrategyType::Price)
        .price_type(PriceTriggerPriceType::Mark)
        .expiration(86_400),
        CreateFuturesInitialOrder::limit(
            OrderSide::Sell,
            Quantity::new(Decimal::new(5, 1)).unwrap(),
            Price::new(Decimal::new(60_100, 0)),
            PriceOrderTimeInForce::Gtc,
        )
        .reduce_only(true)
        .text("api"),
    )
    .order_type(CreatePriceOrderType::PlanCloseLongPosition)
    .pos_margin_mode(PositionMarginMode::Isolated);

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .create_futures_price_triggered_order(request)
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/price_orders",
        r#"{"initial":{"contract":"BTC_USDT","amount":"-0.5","price":"60100","tif":"gtc","text":"api","reduce_only":true},"trigger":{"strategy_type":0,"price_type":1,"price":"60000","rule":1,"expiration":86400},"order_type":"plan-close-long-position","pos_margin_mode":"isolated"}"#,
        Signature::Masked,
    );
    let order = answer.data;
    assert_eq!(order.id, Some(1_432_329));
    assert_eq!(order.id_string.as_deref(), Some("1432329"));
    assert_eq!(order.status, Some(PriceOrderStatus::Open));
    assert_eq!(order.filled_size, Some(Decimal::ZERO));
    assert_eq!(
        order.position_mode,
        Some(PositionMode::Unknown(String::new()))
    );
    let initial = order.initial.unwrap();
    assert_eq!(initial.amount, Some(Decimal::new(-5, 1)));
    assert_eq!(initial.size, Some(Decimal::ZERO));
    assert_eq!(order.stop_trigger.unwrap().rule, Some(0));
}

#[test]
fn a_market_order_and_the_three_full_closes_send_the_bodies_of_gates_rules() {
    let initial = |order: CreateFuturesInitialOrder| serde_json::to_string(&order.body).unwrap();

    assert_eq!(
        initial(CreateFuturesInitialOrder::market(
            OrderSide::Buy,
            Quantity::new(Decimal::new(2, 0)).unwrap(),
        )),
        r#"{"amount":"2","price":"0","tif":"ioc"}"#
    );
    assert_eq!(
        initial(CreateFuturesInitialOrder::close()),
        r#"{"size":0,"price":"0","close":true,"tif":"ioc"}"#
    );
    assert_eq!(
        initial(CreateFuturesInitialOrder::close_long()),
        r#"{"size":0,"price":"0","tif":"ioc","auto_size":"close_long"}"#
    );
    assert_eq!(
        initial(CreateFuturesInitialOrder::close_short()),
        r#"{"size":0,"price":"0","tif":"ioc","auto_size":"close_short"}"#
    );
}
