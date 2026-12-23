use hfat_core::http::Method;

use super::CancelSpotPriceTriggeredOrder;
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is Gate's printed example. The field values of the order are asserted in the test of
/// `get_spot_price_triggered_order`.
#[tokio::test]
async fn a_signed_cancel_carries_the_id_in_the_path_and_the_order_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/spot/vendor_examples/cancel_spot_price_triggered_order.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .cancel_spot_price_triggered_order(CancelSpotPriceTriggeredOrder::new(1_283_293))
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/spot/price_orders/1283293",
        "",
        Signature::Masked,
    );
    assert_eq!(answer.data.id, Some(1_283_293));
}
