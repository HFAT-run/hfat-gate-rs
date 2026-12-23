use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::SwitchPositionMarginModeHedge;
use crate::futures::Settle;
use crate::futures::enums::{CrossMode, PositionMarginMode, PositionSide};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. Gate answers an array of the long
/// and the short position.
#[tokio::test]
async fn a_signed_request_carries_the_expected_body_and_the_positions_decode() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/constructed/switch_position_margin_mode_hedge.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .switch_position_margin_mode_hedge(SwitchPositionMarginModeHedge::new(
            "BTC_USDT",
            CrossMode::Cross,
        ))
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/dual_comp/positions/cross_mode",
        r#"{"mode":"CROSS","contract":"BTC_USDT"}"#,
        Signature::Masked,
    );
    let positions = answer.data;
    assert_eq!(positions.len(), 2);
    assert_eq!(positions[0].mode, Some(PositionSide::DualLong));
    assert_eq!(positions[0].size, Decimal::new(5, 0));
    assert_eq!(positions[1].mode, Some(PositionSide::DualShort));
    assert_eq!(positions[1].size, Decimal::new(-2, 0));
    assert_eq!(
        positions[1].pos_margin_mode,
        Some(PositionMarginMode::Cross)
    );
}
