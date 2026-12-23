use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::StopAllFuturesTrailOrders;
use crate::futures::Settle;
use crate::futures::enums::{OrderStatus, TrailOrderPosition, TrailOrderStatusCode};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is the envelope of the list route around two stopped orders, with values that are
/// test data. No answer of this route is recorded.
#[tokio::test]
async fn a_signed_stop_all_sends_both_filters_in_the_body_and_the_stopped_orders_decode() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/constructed/stop_all_futures_trail_orders.json"
        ),
        &[],
    ));
    let request = StopAllFuturesTrailOrders::new()
        .contract("BTC_USDT")
        .related_position(TrailOrderPosition::Short);

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .stop_all_futures_trail_orders(request)
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/btc/autoorder/v1/trail/stop_all",
        r#"{"contract":"BTC_USDT","related_position":2}"#,
        Signature::Masked,
    );
    let orders = answer.data.data.unwrap().orders.unwrap();
    assert_eq!(orders.len(), 2);
    assert_eq!(orders[1].id, Some(1_283_312));
    assert_eq!(orders[1].amount, Some(Decimal::new(1, 0)));
    assert_eq!(orders[1].status, Some(OrderStatus::Finished));
    assert_eq!(orders[1].status_code, Some(TrailOrderStatusCode::Cancelled));
}
