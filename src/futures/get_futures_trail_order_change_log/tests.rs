use rust_decimal::Decimal;

use super::GetFuturesTrailOrderChangeLog;
use crate::futures::Settle;
use crate::futures::enums::TrailOrderPriceType;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from Gate's field table inside the envelope of the list route, with values
/// that are test data: the creation of an order and one change. No answer of this route is
/// recorded.
#[tokio::test]
async fn a_signed_request_carries_the_id_and_the_page_in_the_query_and_the_changes_decode() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/constructed/get_futures_trail_order_change_log.json"
        ),
        &[],
    ));
    let request = GetFuturesTrailOrderChangeLog::new(1_283_310)
        .page_num(2)
        .page_size(50);

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_futures_trail_order_change_log(request)
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/autoorder/v1/trail/change_log?id=1283310&page_num=2&page_size=50",
        Signature::Masked,
    );
    assert_eq!(answer.data.timestamp, Some(1_761_314_400_000));
    let changes = answer.data.data.unwrap().change_log.unwrap();
    assert_eq!(changes.len(), 2);
    let change = &changes[1];
    assert_eq!(change.updated_at, Some(1_761_314_300));
    assert_eq!(change.amount, Some(Decimal::new(-3, 0)));
    assert_eq!(change.is_gte, Some(false));
    assert_eq!(change.activation_price, Some(Decimal::new(62_000, 0)));
    assert_eq!(change.price_type, Some(TrailOrderPriceType::Latest));
    assert_eq!(change.price_offset.as_deref(), Some("1%"));
    assert_eq!(change.is_create, Some(false));
}
