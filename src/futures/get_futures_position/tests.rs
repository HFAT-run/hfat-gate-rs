use rust_decimal::Decimal;

use super::{ContractPosition, GetFuturesPosition};
use crate::futures::Settle;
use crate::futures::enums::{PositionMarginMode, PositionSide};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The contract name is outside
/// ASCII, so the signed path is the percent-encoded one that the request sends. The test holds the
/// literal signature of this form, so a signer that misreads the path, such as one that signs the
/// template with `{settle}` unfilled, fails here.
#[tokio::test]
async fn a_signed_request_carries_the_literal_signature_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_futures_position.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_futures_position(GetFuturesPosition::new("币安人生_USDT"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/positions/%E5%B8%81%E5%AE%89%E4%BA%BA%E7%94%9F_USDT",
        Signature::Literal(
            "b729a7be73547e0d7501884cf21076dfce3e381a3d9fc48fbdeedcc110e5330cc58c86f92b70f4f7aa29ee9db4a888774add8b6ca47b77bd77e5d991b70141e7",
        ),
    );
    let position = match answer.data {
        ContractPosition::Single(position) => position,
        other => panic!("an object should decode as one position: {other:?}"),
    };
    assert_eq!(position.contract.as_deref(), Some("币安人生_USDT"));
    assert_eq!(position.size, Decimal::new(12, 0));
    assert_eq!(position.leverage, Some(Decimal::ZERO));
    assert_eq!(position.cross_leverage_limit, Some(Decimal::new(25, 0)));
    assert_eq!(position.entry_price, Some(Decimal::new(68_000, 0)));
    assert_eq!(position.mark_price, Some(Decimal::new(68_100, 0)));
    assert_eq!(position.pos_margin_mode, Some(PositionMarginMode::Cross));
    assert_eq!(position.liq_price, Some(Decimal::new(410_003, 1)));
}

/// An account in hedge mode answers an array of the long and the short position. The answer is
/// built from the response table of Gate's documentation, so its values are test data.
#[tokio::test]
async fn the_array_of_a_hedge_mode_account_decodes_as_its_positions_in_order() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_futures_position_dual.json"),
        &[],
    ));

    let answer = signing_client(transport)
        .futures(Settle::Usdt)
        .get_futures_position(GetFuturesPosition::new("BTC_USDT"))
        .await
        .unwrap();

    let positions = match answer.data {
        ContractPosition::Dual(positions) => positions,
        other => panic!("an array should decode as the positions of hedge mode: {other:?}"),
    };
    assert_eq!(positions.len(), 2);
    assert_eq!(positions[0].mode, Some(PositionSide::DualLong));
    assert_eq!(positions[0].size, Decimal::new(5, 0));
    assert_eq!(positions[1].mode, Some(PositionSide::DualShort));
    assert_eq!(positions[1].size, Decimal::ZERO);
}
