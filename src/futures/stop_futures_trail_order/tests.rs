use hfat_core::http::Method;

use super::StopFuturesTrailOrder;
use crate::futures::Settle;
use crate::futures::enums::{OrderStatus, PositionMarginMode, TrailOrderStatusCode};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the members of a recorded answer of a stopped order, with values that
/// are test data.
#[tokio::test]
async fn a_signed_stop_by_id_sends_the_id_and_the_stopped_order_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/stop_futures_trail_order.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .stop_futures_trail_order(StopFuturesTrailOrder::by_id(1_283_310))
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/autoorder/v1/trail/stop",
        r#"{"id":1283310}"#,
        Signature::Masked,
    );
    let order = answer.data.data.unwrap().order.unwrap();
    assert_eq!(order.id, Some(1_283_310));
    assert_eq!(order.status, Some(OrderStatus::Finished));
    assert_eq!(order.status_code, Some(TrailOrderStatusCode::Cancelled));
    assert_eq!(order.finished_at, Some(1_761_314_200));
    assert_eq!(order.pos_margin_mode, Some(PositionMarginMode::Isolated));

    assert_eq!(
        serde_json::to_string(&StopFuturesTrailOrder::by_text("t-trail-1").body).unwrap(),
        r#"{"text":"t-trail-1"}"#
    );
}
