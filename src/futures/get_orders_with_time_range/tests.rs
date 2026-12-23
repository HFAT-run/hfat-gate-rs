use std::time::Duration;

use rust_decimal::Decimal;

use super::GetOrdersWithTimeRange;
use crate::futures::Settle;
use crate::futures::enums::{FinishAs, PositionMarginMode, TimeInForce};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. `update_time` and `finish_time`
/// are text, as Gate types them on this route. The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_orders_with_time_range.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_orders_with_time_range(
            GetOrdersWithTimeRange::new()
                .contract("BTC_USDT")
                .from(Duration::from_secs(1_761_000_000))
                .to(Duration::from_millis(1_761_300_000_999))
                .limit(1000)
                .offset(5),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/orders_timerange?contract=BTC_USDT&from=1761000000&to=1761300000&limit=1000&offset=5",
        Signature::Masked,
    );
    let orders = answer.data;
    assert_eq!(orders.len(), 1);
    let order = &orders[0];
    assert_eq!(order.id, Some(21_893_289_839));
    assert_eq!(order.create_time, Some(Decimal::new(176_110_000_025, 2)));
    assert_eq!(order.update_time, Some(Decimal::new(17_611_000_025, 1)));
    assert_eq!(order.finish_time, Some(Decimal::new(17_611_000_025, 1)));
    assert_eq!(order.finish_as, Some(FinishAs::Cancelled));
    assert_eq!(order.size, Some(Decimal::new(-3, 0)));
    assert_eq!(order.tif, Some(TimeInForce::Poc));
    assert_eq!(order.pos_margin_mode, Some(PositionMarginMode::Cross));
    assert_eq!(
        order.order_value,
        Some(Decimal::new(641_122_099_000_000_005, 13))
    );
}
