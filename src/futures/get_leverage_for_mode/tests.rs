use rust_decimal::Decimal;

use super::GetLeverageForMode;
use crate::futures::Settle;
use crate::futures::enums::{DualSide, PositionMarginMode};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its value is test
/// data. The signed canary replaces it with a recorded answer. The view is `btc`, so the signed
/// path carries the settlement currency of the view.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_capitalised_key_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_leverage_for_mode.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .get_leverage_for_mode(GetLeverageForMode::new(
            "BTC_USD",
            PositionMarginMode::Cross,
            DualSide::DualShort,
        ))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/get_leverage/BTC_USD?pos_margin_mode=cross&dual_side=dual_short",
        Signature::Masked,
    );
    assert_eq!(answer.data.lever, Some(Decimal::new(15, 0)));
}
