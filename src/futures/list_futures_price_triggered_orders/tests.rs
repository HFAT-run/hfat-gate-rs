use super::ListFuturesPriceTriggeredOrders;
use crate::futures::Settle;
use crate::futures::enums::{
    OrderStatus, PositionMarginMode, PriceOrderFinishAs, PriceOrderStatus, PriceOrderType,
};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is Gate's printed example, signed with the `btc` view. The field values of the order
/// are asserted in the test of `get_futures_price_triggered_order`, and this test asserts the
/// tokens that only the printed example carries.
#[tokio::test]
async fn a_signed_request_has_the_expected_query_and_the_list_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/vendor_examples/list_futures_price_triggered_orders.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .list_futures_price_triggered_orders(
            ListFuturesPriceTriggeredOrders::new(OrderStatus::Finished)
                .contract("BTC_USD")
                .limit(50)
                .offset(100),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/price_orders?status=finished&contract=BTC_USD&limit=50&offset=100",
        Signature::Masked,
    );
    assert_eq!(answer.data.len(), 1);
    let order = &answer.data[0];
    assert_eq!(order.id, Some(1_283_293));
    assert_eq!(order.status, Some(PriceOrderStatus::Finished));
    assert_eq!(order.finish_as, Some(PriceOrderFinishAs::Cancelled));
    assert_eq!(order.order_type, Some(PriceOrderType::CloseLongOrder));
    assert_eq!(order.pos_margin_mode, Some(PositionMarginMode::Isolated));
}
