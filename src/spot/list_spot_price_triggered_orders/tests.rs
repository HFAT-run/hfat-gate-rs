use super::ListSpotPriceTriggeredOrders;
use crate::spot::enums::{PriceOrderAccount, PriceOrderListStatus};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is Gate's printed example. The field values of the order are asserted in the test of
/// `get_spot_price_triggered_order`.
#[tokio::test]
async fn a_signed_request_has_the_expected_query_and_the_list_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/spot/vendor_examples/list_spot_price_triggered_orders.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .list_spot_price_triggered_orders(
            ListSpotPriceTriggeredOrders::new(PriceOrderListStatus::Finished)
                .market("BTC_USDT")
                .account(PriceOrderAccount::Unified)
                .limit(50)
                .offset(100),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/spot/price_orders?status=finished&market=BTC_USDT&account=unified&limit=50&offset=100",
        Signature::Masked,
    );
    assert_eq!(answer.data.len(), 1);
    assert_eq!(answer.data[0].id, Some(1_283_293));
}
