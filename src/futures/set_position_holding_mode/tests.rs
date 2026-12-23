use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::SetPositionHoldingMode;
use crate::futures::Settle;
use crate::futures::enums::PositionMode;
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The mode travels in the query of a
/// `POST` without a body.
#[tokio::test]
async fn a_signed_request_has_the_expected_query_and_the_account_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/set_position_holding_mode.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .set_position_holding_mode(SetPositionHoldingMode::new(PositionMode::DualPlus))
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/set_position_mode?position_mode=dual_plus",
        "",
        Signature::Masked,
    );
    let account = answer.data;
    assert_eq!(account.currency.as_deref(), Some("USDT"));
    assert_eq!(account.total, Decimal::new(12_505, 1));
    assert_eq!(account.available, Decimal::new(110_025, 2));
    assert_eq!(account.position_mode, Some(PositionMode::DualPlus));
    assert_eq!(account.in_dual_mode, Some(true));
    assert_eq!(account.enable_dual_plus, Some(true));
}
