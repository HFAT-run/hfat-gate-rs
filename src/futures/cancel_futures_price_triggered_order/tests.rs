use hfat_core::http::Method;

use super::CancelFuturesPriceTriggeredOrder;
use crate::futures::Settle;
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is Gate's printed example, signed with the `btc` view. The field values of the order
/// are asserted in the tests of `get_futures_price_triggered_order` and
/// `list_futures_price_triggered_orders`.
#[tokio::test]
async fn a_signed_cancel_carries_the_id_in_the_path_and_the_order_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/vendor_examples/cancel_futures_price_triggered_order.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .cancel_futures_price_triggered_order(CancelFuturesPriceTriggeredOrder::new(1_283_293))
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/futures/btc/price_orders/1283293",
        "",
        Signature::Masked,
    );
    assert_eq!(answer.data.id, Some(1_283_293));
}
