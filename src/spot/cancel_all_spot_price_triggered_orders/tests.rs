use hfat_core::http::Method;

use super::CancelAllSpotPriceTriggeredOrders;
use crate::spot::enums::PriceOrderAccount;
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is Gate's printed example. The field values of the order are asserted in the test of
/// `get_spot_price_triggered_order`.
#[tokio::test]
async fn a_signed_cancel_of_all_has_the_expected_query_and_the_list_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/spot/vendor_examples/cancel_all_spot_price_triggered_orders.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .cancel_all_spot_price_triggered_orders(
            CancelAllSpotPriceTriggeredOrders::new()
                .market("BTC_USDT")
                .account(PriceOrderAccount::Margin),
        )
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/spot/price_orders?market=BTC_USDT&account=margin",
        "",
        Signature::Masked,
    );
    assert_eq!(answer.data.len(), 1);
    assert_eq!(answer.data[0].id, Some(1_283_293));
}
