use rust_decimal::Decimal;

use super::GetSpotOrder;
use crate::spot::enums::{
    ActionMode, FinishAs, OrderAccount, OrderStatus, OrderType, StpAct, TimeInForce, TradeSide,
};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/spot/constructed/get_spot_order.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .get_spot_order(GetSpotOrder::new("12345678901", "BTC_USDT").account("spot"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/spot/orders/12345678901?currency_pair=BTC_USDT&account=spot",
        Signature::Masked,
    );
    let order = answer.data;
    assert_eq!(order.id, "12345678901");
    assert_eq!(order.text.as_deref(), Some("t-my-order"));
    assert_eq!(order.create_time, Some(Decimal::from(1_761_300_000)));
    assert_eq!(order.update_time, Some(Decimal::from(1_761_300_005)));
    assert_eq!(order.create_time_ms, Some(1_761_300_000_123));
    assert_eq!(order.update_time_ms, Some(1_761_300_005_456));
    assert_eq!(order.status, Some(OrderStatus::Closed));
    assert_eq!(order.currency_pair.as_deref(), Some("BTC_USDT"));
    assert_eq!(order.r#type, Some(OrderType::Limit));
    assert_eq!(order.account, Some(OrderAccount::Spot));
    assert_eq!(order.side, Some(TradeSide::Buy));
    assert_eq!(order.amount, Some(Decimal::new(2, 3)));
    assert_eq!(order.price, Some(Decimal::new(650_005, 1)));
    assert_eq!(order.time_in_force, Some(TimeInForce::Gtc));
    assert_eq!(order.auto_borrow, Some(false));
    assert_eq!(order.filled_total, Some(Decimal::new(130_001, 3)));
    assert_eq!(order.fee, Some(Decimal::new(2, 6)));
    assert_eq!(order.fee_currency.as_deref(), Some("BTC"));
    assert_eq!(order.stp_id, Some(0));
    assert_eq!(order.stp_act, Some(StpAct::NotSet));
    assert_eq!(order.finish_as, Some(FinishAs::Filled));
    assert_eq!(order.action_mode, Some(ActionMode::Full));
    assert_eq!(order.slippage, Some(Decimal::new(3, 2)));
    let stop_profit = order.stop_profit.unwrap();
    assert_eq!(stop_profit.trigger_price, Some(Decimal::new(70_000, 0)));
    assert_eq!(stop_profit.order_price, Some(Decimal::new(69_990, 0)));
    assert_eq!(
        order.stop_loss.unwrap().trigger_price,
        Some(Decimal::new(60_000, 0))
    );
}
