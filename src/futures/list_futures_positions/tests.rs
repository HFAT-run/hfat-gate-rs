use rust_decimal::Decimal;

use super::ListFuturesPositions;
use crate::futures::Settle;
use crate::futures::enums::{HedgeStatus, PositionMarginMode, PositionSide};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The second row is the flat row of
/// a contract in cross margin, with the sentinels that Gate sends there.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/list_futures_positions.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .list_futures_positions(
            ListFuturesPositions::new()
                .holding(true)
                .limit(50)
                .offset(10),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/positions?holding=true&limit=50&offset=10",
        Signature::Masked,
    );
    let positions = answer.data;
    assert_eq!(positions.len(), 2);
    let open = &positions[0];
    assert_eq!(open.contract.as_deref(), Some("BTC_USDT"));
    assert_eq!(open.size, Decimal::new(-6, 1));
    assert_eq!(open.leverage, Some(Decimal::new(10, 0)));
    assert_eq!(open.liq_price, Some(Decimal::new(742_105, 1)));
    assert_eq!(open.adl_ranking, Some(3));
    assert_eq!(open.mode, Some(PositionSide::Single));
    assert_eq!(open.pos_margin_mode, Some(PositionMarginMode::Isolated));
    assert_eq!(open.hedge_status, Some(HedgeStatus::PartialHedged));
    assert_eq!(open.open_time, Some(1_761_300_000));
    assert_eq!(open.trade_long_size.as_deref(), Some(""));
    let close_order = open.close_order.as_ref().unwrap();
    assert_eq!(close_order.id, Some(232_323));
    assert_eq!(close_order.price, Some(Decimal::new(68_000, 0)));
    assert_eq!(close_order.is_liq, Some(false));
    let flat = &positions[1];
    assert_eq!(flat.size, Decimal::ZERO);
    assert_eq!(flat.leverage, Some(Decimal::ZERO));
    assert_eq!(flat.cross_leverage_limit, Some(Decimal::new(20, 0)));
    assert_eq!(flat.pos_margin_mode, Some(PositionMarginMode::Cross));
    assert_eq!(flat.liq_price, Some(Decimal::ZERO));
    assert_eq!(flat.adl_ranking, Some(6));
    assert_eq!(flat.open_time, Some(0));
    assert_eq!(flat.close_order, None);
    assert_eq!(flat.hedge_status, None);
}
