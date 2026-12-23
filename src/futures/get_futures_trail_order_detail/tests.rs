use rust_decimal::Decimal;

use super::GetFuturesTrailOrderDetail;
use crate::futures::Settle;
use crate::futures::enums::{
    OrderStatus, PositionMarginMode, PositionMode, TrailOrderPriceType, TrailOrderStatusCode,
};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the members of a recorded answer of an order that waits for its
/// activation, with values that are test data. It holds every member of a [`TrailOrder`] in the
/// JSON types that the recorded answer used.
///
/// [`TrailOrder`]: crate::futures::types::TrailOrder
#[tokio::test]
async fn a_signed_request_carries_the_id_in_the_query_and_the_order_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/constructed/get_futures_trail_order_detail.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .get_futures_trail_order_detail(GetFuturesTrailOrderDetail::new(1_283_310))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/autoorder/v1/trail/detail?id=1283310",
        Signature::Masked,
    );
    assert_eq!(answer.data.code, 0);
    assert_eq!(answer.data.message.as_deref(), Some("ok"));
    assert_eq!(answer.data.timestamp, Some(1_761_314_123_000));
    let order = answer.data.data.unwrap().order.unwrap();
    assert_eq!(order.id, Some(1_283_310));
    assert_eq!(order.user_id, Some(1234));
    assert_eq!(order.amount, Some(Decimal::new(-2, 0)));
    assert_eq!(order.activation_price, Some(Decimal::new(61_000, 0)));
    assert_eq!(order.price_type, Some(TrailOrderPriceType::Mark));
    assert_eq!(order.price_offset.as_deref(), Some("0.5%"));
    assert_eq!(order.created_at, Some(1_761_314_100));
    assert_eq!(order.finished_at, Some(0));
    assert_eq!(order.trigger_price.as_deref(), Some(""));
    assert_eq!(order.original_status, Some(1));
    assert_eq!(order.status, Some(OrderStatus::Open));
    assert_eq!(order.status_code, Some(TrailOrderStatusCode::Pending));
    assert_eq!(order.extremum_price, Some(Decimal::ZERO));
    assert_eq!(order.created_at_precise.as_deref(), Some("1761314100"));
    assert_eq!(
        order.pos_margin_mode,
        Some(PositionMarginMode::Unknown(String::new()))
    );
    assert_eq!(order.position_mode, Some(PositionMode::Single));
}
