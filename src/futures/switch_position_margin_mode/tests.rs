use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::SwitchPositionMarginMode;
use crate::futures::Settle;
use crate::futures::enums::{CrossMode, PositionMarginMode, PositionSide};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The view is `btc`, so the signed
/// path carries the settlement currency of the view, and the mode token is in capitals.
#[tokio::test]
async fn a_signed_request_carries_the_expected_body_and_the_position_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/constructed/switch_position_margin_mode.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .switch_position_margin_mode(SwitchPositionMarginMode::new(
            "BTC_USD",
            CrossMode::Isolated,
        ))
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/btc/positions/cross_mode",
        r#"{"mode":"ISOLATED","contract":"BTC_USD"}"#,
        Signature::Masked,
    );
    let position = answer.data;
    assert_eq!(position.contract.as_deref(), Some("BTC_USD"));
    assert_eq!(position.size, Decimal::new(-9_440, 0));
    assert_eq!(position.mode, Some(PositionSide::Single));
    assert_eq!(position.pos_margin_mode, Some(PositionMarginMode::Isolated));
    assert_eq!(position.lever, Some(Decimal::new(30, 0)));
}
