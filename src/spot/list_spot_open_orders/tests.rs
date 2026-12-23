use rust_decimal::Decimal;

use super::ListSpotOpenOrders;
use crate::spot::enums::OrderStatus;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response tables of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/spot/constructed/list_spot_open_orders.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .list_spot_open_orders(ListSpotOpenOrders::new().page(1).limit(100).account("spot"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/spot/open_orders?page=1&limit=100&account=spot",
        Signature::Masked,
    );
    let groups = answer.data;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].currency_pair, "BTC_USDT");
    assert_eq!(groups[0].total, Some(1));
    let order = &groups[0].orders[0];
    assert_eq!(order.id, "12345678904");
    assert_eq!(order.status, Some(OrderStatus::Open));
    assert_eq!(order.left, Some(Decimal::new(3, 3)));
    assert_eq!(order.finish_as, None);
}
