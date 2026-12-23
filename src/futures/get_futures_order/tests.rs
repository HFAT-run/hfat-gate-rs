use rust_decimal::Decimal;

use super::GetFuturesOrder;
use crate::futures::Settle;
use crate::futures::enums::{
    ActionMode, FinishAs, OrderStatus, PositionMarginMode, StpAct, TimeInForce,
};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The id is above 2^53, so a read
/// through a 64-bit float would change it.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_futures_order.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_futures_order(GetFuturesOrder::new("t-my-order-1"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/orders/t-my-order-1",
        Signature::Masked,
    );
    let order = answer.data;
    assert_eq!(order.id, 36_028_797_018_963_971);
    assert_eq!(order.create_time, Some(Decimal::new(1_761_300_000_123, 3)));
    assert_eq!(order.finish_time, Some(Decimal::new(1_761_300_050_456, 3)));
    assert_eq!(order.finish_as, Some(FinishAs::PriceRateProteced));
    assert_eq!(order.status, Some(OrderStatus::Finished));
    assert_eq!(order.size, Some(Decimal::new(-6, 1)));
    assert_eq!(order.left, Some(Decimal::new(-2, 1)));
    assert_eq!(order.price, Some(Decimal::ZERO));
    assert_eq!(order.tif, Some(TimeInForce::Ioc));
    assert_eq!(order.is_reduce_only, Some(true));
    assert_eq!(order.fill_price, Some(Decimal::new(8_011_365, 6)));
    assert_eq!(order.stp_act, Some(StpAct::NotSet));
    assert_eq!(order.pos_margin_mode, Some(PositionMarginMode::Isolated));
    assert_eq!(order.action_mode, Some(ActionMode::Full));
    assert_eq!(order.tpsl_tp_bbo_type.as_deref(), Some(""));
    assert_eq!(order.order_value, Some(Decimal::new(4_806_819, 6)));
}
