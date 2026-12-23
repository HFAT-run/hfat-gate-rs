use std::time::Duration;

use rust_decimal::Decimal;

use super::ListFuturesTrailOrders;
use crate::futures::Settle;
use crate::futures::enums::{
    PositionMarginMode, PositionMode, TrailOrderPosition, TrailOrderPriceType,
    TrailOrderReduceOnlyFilter, TrailOrderSortBy,
};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the members of a recorded answer, with values that are test data.
#[tokio::test]
async fn a_signed_request_carries_every_parameter_in_the_query_and_the_orders_decode() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/list_futures_trail_orders.json"),
        &[],
    ));
    let request = ListFuturesTrailOrders::new()
        .contract("ETH_USDT")
        .is_finished(false)
        .start_at(Duration::from_millis(1_761_310_000_900))
        .end_at(Duration::from_secs(1_761_314_123))
        .page_num(2)
        .page_size(50)
        .sort_by(TrailOrderSortBy::EndTime)
        .hide_cancel(true)
        .related_position(TrailOrderPosition::Long)
        .sort_by_trigger(false)
        .reduce_only(TrailOrderReduceOnlyFilter::No)
        .side(TrailOrderPosition::Short);

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .list_futures_trail_orders(request)
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/autoorder/v1/trail/list?contract=ETH_USDT&is_finished=false&start_at=1761310000&end_at=1761314123&page_num=2&page_size=50&sort_by=2&hide_cancel=true&related_position=1&sort_by_trigger=false&reduce_only=2&side=2",
        Signature::Masked,
    );
    let orders = answer.data.data.unwrap().orders.unwrap();
    assert_eq!(orders.len(), 1);
    let order = &orders[0];
    assert_eq!(order.id, Some(1_283_311));
    assert_eq!(order.amount, Some(Decimal::new(3, 0)));
    assert_eq!(order.price_type, Some(TrailOrderPriceType::Latest));
    assert_eq!(order.extremum_price, Some(Decimal::new(38_905, 1)));
    assert_eq!(order.pos_margin_mode, Some(PositionMarginMode::Isolated));
    assert_eq!(order.position_mode, Some(PositionMode::Dual));
}
