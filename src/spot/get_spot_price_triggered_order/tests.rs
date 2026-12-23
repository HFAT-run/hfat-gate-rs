use rust_decimal::Decimal;

use super::GetSpotPriceTriggeredOrder;
use crate::spot::enums::{PriceOrderStatus, PriceTriggerRule};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. Gate's printed example carries an empty `status` and only the tokens of one order, so
/// this fixture carries the others. Its `status` is `canceled`, the spelling that Gate answered
/// on this route for a cancelled order, so the test fails when `PriceOrderStatus::Cancelled`
/// stops reading it. The signed canary replaces it with a recorded answer.
#[tokio::test]
async fn a_signed_request_carries_the_id_in_the_path_and_the_order_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/spot/constructed/get_spot_price_triggered_order.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .get_spot_price_triggered_order(GetSpotPriceTriggeredOrder::new(1_283_294))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/spot/price_orders/1283294",
        Signature::Masked,
    );
    let order = answer.data;
    let trigger = order.trigger.unwrap();
    assert_eq!(trigger.rule, Some(PriceTriggerRule::LessThanOrEqual));
    assert_eq!(trigger.price, Some(Decimal::new(58_000, 0)));
    assert_eq!(trigger.expiration, Some(86_400));
    let put = order.put.unwrap();
    assert_eq!(put.price, Some(Decimal::new(57_900, 0)));
    assert_eq!(put.amount, Some(Decimal::new(1, 3)));
    assert_eq!(order.status, Some(PriceOrderStatus::Cancelled));
    assert_eq!(order.user, Some(1234));
    assert_eq!(order.fired_order_id, Some(12_345_678_902));
    assert_eq!(order.ctime, Some(1_761_310_000));
    assert_eq!(order.ftime, Some(1_761_313_000));
}
