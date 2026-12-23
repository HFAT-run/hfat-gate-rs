use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::CancelAllFuturesOrders;
use crate::futures::Settle;
use crate::futures::enums::{ActionMode, CancelSide, FinishAs, PositionMarginMode};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is the example that Gate prints for this route, because the crate's tests hold no
/// recorded answer of it.
#[tokio::test]
async fn a_signed_cancel_of_all_orders_has_the_expected_uri_and_the_answer_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/vendor_examples/cancel_all_futures_orders.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .cancel_all_futures_orders(
            CancelAllFuturesOrders::new()
                .contract("BTC_USDT")
                .action_mode(ActionMode::Result)
                .side(CancelSide::Ask)
                .exclude_reduce_only(true)
                .text("my-remark"),
        )
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/futures/usdt/orders?contract=BTC_USDT&action_mode=RESULT&side=ask&exclude_reduce_only=true&text=my-remark",
        "",
        Signature::Masked,
    );
    let [order] = answer.data.as_slice() else {
        panic!("expected one order, got {:?}", answer.data);
    };
    assert_eq!(order.id, 15_675_394);
    assert_eq!(order.finish_as, Some(FinishAs::Cancelled));
    assert_eq!(order.left, Some(Decimal::new(6024, 0)));
    assert_eq!(order.pos_margin_mode, Some(PositionMarginMode::Isolated));
}
