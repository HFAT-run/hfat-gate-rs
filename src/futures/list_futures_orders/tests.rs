use rust_decimal::Decimal;

use super::ListFuturesOrders;
use crate::futures::Settle;
use crate::futures::enums::{AutoSize, FinishAs, OrderStatus};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The view is `btc`, so the signed
/// path carries the settlement currency of the view. The first order is open and carries neither
/// `finish_as` nor `finish_time`.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/list_futures_orders.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .list_futures_orders(
            ListFuturesOrders::new("open")
                .contract("BTC_USD")
                .limit(50)
                .offset(10)
                .last_id("12345678901"),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/orders?contract=BTC_USD&status=open&limit=50&offset=10&last_id=12345678901",
        Signature::Masked,
    );
    let orders = answer.data;
    assert_eq!(orders.len(), 2);
    let open = &orders[0];
    assert_eq!(open.id, 15_675_394);
    assert_eq!(open.status, Some(OrderStatus::Open));
    assert_eq!(open.finish_as, None);
    assert_eq!(open.finish_time, None);
    assert_eq!(open.price, Some(Decimal::new(650_005, 1)));
    assert_eq!(open.left, Some(Decimal::new(10, 0)));
    let close = &orders[1];
    assert_eq!(close.finish_as, Some(FinishAs::Filled));
    assert_eq!(close.size, Some(Decimal::ZERO));
    assert_eq!(close.is_close, Some(true));
    assert_eq!(close.auto_size, Some(AutoSize::CloseShort));
    assert_eq!(close.user, None);
}
