use hfat_core::Quantity;
use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::UpdateFuturesTrailOrder;
use crate::futures::enums::{CreateTrailOrderPriceType, OrderStatus, TrailOrderPriceType};
use crate::futures::{OrderSide, Settle};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is the envelope of the stop route around the changed order, with values that are
/// test data. No answer of this route is recorded. The change sells, so its `amount` is negative,
/// and `is_gte_str` is the text that Gate's table types.
#[tokio::test]
async fn a_signed_update_sends_every_change_in_the_body_with_is_gte_as_text() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/update_futures_trail_order.json"),
        &[],
    ));
    let request = UpdateFuturesTrailOrder::new(1_283_310)
        .amount(OrderSide::Sell, Quantity::new(Decimal::new(3, 0)).unwrap())
        .activation_price(Decimal::new(62_000, 0))
        .is_gte_str(false)
        .price_type(CreateTrailOrderPriceType::Latest)
        .price_offset("1%");

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .update_futures_trail_order(request)
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/autoorder/v1/trail/update",
        r#"{"id":1283310,"amount":"-3","activation_price":"62000","is_gte_str":"false","price_type":1,"price_offset":"1%"}"#,
        Signature::Masked,
    );
    let order = answer.data.data.unwrap().order.unwrap();
    assert_eq!(order.id, Some(1_283_310));
    assert_eq!(order.amount, Some(Decimal::new(-3, 0)));
    assert_eq!(order.activation_price, Some(Decimal::new(62_000, 0)));
    assert_eq!(order.price_type, Some(TrailOrderPriceType::Latest));
    assert_eq!(order.status, Some(OrderStatus::Open));

    assert_eq!(
        serde_json::to_string(&UpdateFuturesTrailOrder::new(7).is_gte_str(true).body).unwrap(),
        r#"{"id":7,"is_gte_str":"true"}"#
    );
}
