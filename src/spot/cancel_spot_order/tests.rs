use hfat_core::http::Method;

use super::CancelSpotOrder;
use crate::spot::enums::{ActionMode, FinishAs, OrderStatus};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer.
#[tokio::test]
async fn a_signed_cancel_has_the_expected_uri_and_the_answer_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/spot/constructed/cancel_spot_order.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .cancel_spot_order(
            CancelSpotOrder::new("12345678902", "BTC_USDT")
                .account("spot")
                .action_mode(ActionMode::Ack),
        )
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/spot/orders/12345678902?currency_pair=BTC_USDT&account=spot&action_mode=ACK",
        "",
        Signature::Masked,
    );
    let order = answer.data;
    assert_eq!(order.id, "12345678902");
    assert_eq!(order.status, Some(OrderStatus::Cancelled));
    assert_eq!(order.finish_as, Some(FinishAs::Cancelled));
    assert_eq!(order.update_time_ms, Some(1_761_314_130_789));
}
