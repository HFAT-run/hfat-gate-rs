use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::CancelFuturesOrder;
use crate::futures::Settle;
use crate::futures::enums::{ActionMode, FinishAs, OrderStatus};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The view is `btc`, so a path signed
/// with the wrong settlement currency fails.
#[tokio::test]
async fn a_signed_cancel_has_the_expected_uri_and_the_answer_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/cancel_futures_order.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .cancel_futures_order(CancelFuturesOrder::new("t-my-order-1").action_mode(ActionMode::Ack))
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/futures/btc/orders/t-my-order-1?action_mode=ACK",
        "",
        Signature::Masked,
    );
    let order = answer.data;
    assert_eq!(order.id, 58_000_000_000_001);
    assert_eq!(order.status, Some(OrderStatus::Finished));
    assert_eq!(order.finish_as, Some(FinishAs::Cancelled));
    assert_eq!(order.left, Some(Decimal::new(3, 0)));
    assert_eq!(order.price, Some(Decimal::new(680_005, 1)));
}
