use hfat_core::http::Method;

use super::CancelAllFuturesPriceTriggeredOrders;
use crate::futures::Settle;
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is Gate's printed example. The field values of the order are asserted in the tests
/// of `get_futures_price_triggered_order` and `list_futures_price_triggered_orders`.
#[tokio::test]
async fn a_signed_cancel_of_all_has_the_expected_query_and_the_list_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/vendor_examples/cancel_all_futures_price_triggered_orders.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .cancel_all_futures_price_triggered_orders(
            CancelAllFuturesPriceTriggeredOrders::new().contract("BTC_USDT"),
        )
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/futures/usdt/price_orders?contract=BTC_USDT",
        "",
        Signature::Masked,
    );
    assert_eq!(answer.data.len(), 1);
    assert_eq!(answer.data[0].id, Some(1_283_293));
}
