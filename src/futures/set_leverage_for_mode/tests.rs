use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::SetLeverageForMode;
use crate::futures::enums::{DualSide, PositionMarginMode, PositionSide};
use crate::futures::{ContractPosition, Settle};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The parameters travel in the query
/// of a `POST` without a body, so the signature hashes the empty body. The test holds the literal
/// signature of this form, so a signer that misreads the query of a `POST` or the empty body
/// fails here.
#[tokio::test]
async fn a_signed_request_carries_the_literal_query_and_signature_and_the_answer_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/set_leverage_for_mode.json"),
        &[],
    ));
    let request = SetLeverageForMode::new(
        "BTC_USDT",
        Decimal::new(20, 0),
        PositionMarginMode::Isolated,
    )
    .dual_side(DualSide::DualLong);

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .set_leverage_for_mode(request)
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::POST,
        "https://api.gateio.ws/api/v4/futures/usdt/positions/BTC_USDT/set_leverage?leverage=20&margin_mode=isolated&dual_side=dual_long",
        "",
        Signature::Literal(
            "c78683385e1a871c4689bb315557a1ac87b05fa1a0a20a1c05b6f1a3fb1c22aa71a122ed3c943b07725b32092ac17ae0d1777a2203cad9726f5c76a7acc41c92",
        ),
    );
    let position = match answer.data {
        ContractPosition::Single(position) => position,
        other => panic!("an object should decode as one position: {other:?}"),
    };
    assert_eq!(position.contract.as_deref(), Some("BTC_USDT"));
    assert_eq!(position.size, Decimal::new(3, 0));
    assert_eq!(position.leverage, Some(Decimal::new(20, 0)));
    assert_eq!(position.lever, Some(Decimal::new(20, 0)));
    assert_eq!(position.mode, Some(PositionSide::DualLong));
    assert_eq!(position.pos_margin_mode, Some(PositionMarginMode::Isolated));
}

/// A write on an account in hedge mode was answered with an array of the long and the short
/// position (sourced 2026-09-01). The shape comes from that capture, which is not a recorded
/// answer of this crate. The fixture is built from it with invented values, so they are test data.
/// Without the array arm the call fails with `Error::Decode` after Gate has applied the leverage.
#[tokio::test]
async fn the_array_of_a_hedge_mode_account_decodes_as_its_positions_in_order() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/set_leverage_for_mode_dual.json"),
        &[],
    ));
    let request = SetLeverageForMode::new(
        "BTC_USDT",
        Decimal::new(20, 0),
        PositionMarginMode::Isolated,
    );

    let answer = signing_client(transport)
        .futures(Settle::Usdt)
        .set_leverage_for_mode(request)
        .await
        .unwrap();

    let positions = match answer.data {
        ContractPosition::Dual(positions) => positions,
        other => panic!("an array should decode as the positions of hedge mode: {other:?}"),
    };
    assert_eq!(positions.len(), 2);
    assert_eq!(positions[0].mode, Some(PositionSide::DualLong));
    assert_eq!(positions[0].size, Decimal::new(3, 0));
    assert_eq!(positions[1].mode, Some(PositionSide::DualShort));
    assert_eq!(positions[1].size, Decimal::ZERO);
}
