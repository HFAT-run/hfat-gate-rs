use rust_decimal::Decimal;

use crate::futures::Settle;
use crate::futures::enums::{AccountMarginMode, MarginModeName, PositionMode};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The view is `btc`, so the signed
/// path carries the settlement currency of the view.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_futures_account.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .get_futures_account()
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/accounts",
        Signature::Masked,
    );
    let account = answer.data;
    assert_eq!(account.user, Some(10_000_001));
    assert_eq!(account.currency.as_deref(), Some("BTC"));
    assert_eq!(account.total, Decimal::new(8_373, 12));
    assert_eq!(account.available, Decimal::new(251, 4));
    assert_eq!(account.order_margin, Some(Decimal::new(12, 4)));
    assert_eq!(account.unrealised_pnl, Some(Decimal::new(-3, 4)));
    assert_eq!(account.in_dual_mode, Some(false));
    assert_eq!(account.position_mode, Some(PositionMode::DualPlus));
    assert_eq!(account.margin_mode, Some(AccountMarginMode::SingleCurrency));
    assert_eq!(
        account.margin_mode_name,
        Some(MarginModeName::SingleCurrency)
    );
    assert_eq!(account.cross_mmr, Some(Decimal::new(67, 4)));
    assert_eq!(account.position_voucher_total, Some(Decimal::ZERO));
    assert_eq!(account.update_time, Some(Decimal::new(1_787_304_544, 0)));
    assert_eq!(account.update_id, Some(Decimal::new(1_590, 0)));
    let history = account.history.unwrap();
    assert_eq!(history.pnl, Some(Decimal::new(-19_124_807_999_627, 12)));
    assert_eq!(history.cross_settle, Some(Decimal::new(-925_640_152, 8)));
}
