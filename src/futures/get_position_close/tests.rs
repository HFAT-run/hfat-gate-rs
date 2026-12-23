use std::time::Duration;

use rust_decimal::Decimal;

use super::GetPositionClose;
use crate::futures::Settle;
use crate::futures::enums::PositionCloseSide;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. `time` is a bare number with a
/// fraction and `first_open_time` a bare whole number, as Gate types them, and the parts of the
/// profit and loss are signed. The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_position_close.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_position_close(
            GetPositionClose::new()
                .contract("BTC_USDT")
                .limit(50)
                .offset(10)
                .from(Duration::from_secs(1_761_000_000))
                .to(Duration::from_millis(1_761_300_000_999))
                .side("long")
                .pnl("profit"),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/position_close?contract=BTC_USDT&limit=50&offset=10&from=1761000000&to=1761300000&side=long&pnl=profit",
        Signature::Masked,
    );
    let closes = answer.data;
    assert_eq!(closes.len(), 1);
    let close = &closes[0];
    assert_eq!(close.time, Some(Decimal::new(17_612_000_005, 1)));
    assert_eq!(close.side, Some(PositionCloseSide::Long));
    assert_eq!(close.pnl, Some(Decimal::new(125, 1)));
    assert_eq!(close.pnl_fund, Some(Decimal::new(-2, 1)));
    assert_eq!(close.first_open_time, Some(1_761_100_000));
    assert_eq!(close.short_price, Some(Decimal::new(70_131, 0)));
    assert_eq!(close.leverage, Some(Decimal::new(10, 0)));
    assert_eq!(close.lever, Some(Decimal::new(12, 0)));
    assert_eq!(close.time_us, Some(Decimal::new(1_761_200_000_123_456, 0)));
}
