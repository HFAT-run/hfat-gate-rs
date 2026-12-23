use rust_decimal::Decimal;

use super::GetFuturesPriceTriggeredOrder;
use crate::futures::Settle;
use crate::futures::enums::{
    AutoSize, PositionMarginMode, PriceOrderFinishAs, PriceOrderStatus, PriceOrderTimeInForce,
    PriceOrderType, PriceTriggerPriceType, PriceTriggerRule, PriceTriggerStrategyType,
};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. Gate's printed example carries only some of the fields and the tokens of one order, so
/// this fixture carries the others, with an id above 2^53. The signed canary replaces it with a
/// recorded answer.
#[tokio::test]
async fn a_signed_request_carries_the_id_in_the_path_and_the_order_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/constructed/get_futures_price_triggered_order.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_futures_price_triggered_order(GetFuturesPriceTriggeredOrder::new(
            9_007_199_254_740_993,
        ))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/price_orders/9007199254740993",
        Signature::Masked,
    );
    let order = answer.data;
    let initial = order.initial.unwrap();
    assert_eq!(initial.size, Some(Decimal::new(-2, 0)));
    assert_eq!(initial.amount, Some(Decimal::new(-25, 1)));
    assert_eq!(initial.price, Some(Decimal::new(31_505, 1)));
    assert_eq!(initial.tif, Some(PriceOrderTimeInForce::Ioc));
    assert_eq!(initial.auto_size, Some(AutoSize::CloseLong));
    assert_eq!(initial.reduce_only, Some(true));
    assert_eq!(initial.is_reduce_only, Some(true));
    assert_eq!(initial.close, Some(false));
    assert_eq!(initial.is_close, Some(false));
    let trigger = order.trigger.unwrap();
    assert_eq!(
        trigger.strategy_type,
        Some(PriceTriggerStrategyType::PriceSpread)
    );
    assert_eq!(trigger.price_type, Some(PriceTriggerPriceType::Mark));
    assert_eq!(trigger.price, Some(Decimal::new(3100, 0)));
    assert_eq!(trigger.rule, Some(PriceTriggerRule::LessThanOrEqual));
    assert_eq!(trigger.expiration, Some(3600));
    assert_eq!(order.id, Some(9_007_199_254_740_993));
    assert_eq!(order.user, Some(5678));
    assert_eq!(order.create_time, Some(Decimal::new(1_761_310_000_123, 3)));
    assert_eq!(order.finish_time, Some(Decimal::new(17_613_130_005, 1)));
    assert_eq!(order.trade_id, Some(12_345_678_902));
    assert_eq!(order.me_order_id, Some(98_765));
    assert_eq!(order.status, Some(PriceOrderStatus::Finished));
    assert_eq!(order.finish_as, Some(PriceOrderFinishAs::Succeeded));
    assert_eq!(
        order.order_type,
        Some(PriceOrderType::PlanCloseLongPosition)
    );
    assert_eq!(order.pos_margin_mode, Some(PositionMarginMode::Cross));
}
