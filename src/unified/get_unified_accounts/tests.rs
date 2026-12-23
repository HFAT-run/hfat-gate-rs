use rust_decimal::Decimal;

use super::GetUnifiedAccounts;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};
use crate::unified::enums::UnifiedMode;

/// The answer is built from the response table of Gate's documentation, so its values are
/// test data. The signed canary replaces it with a recorded answer. `refresh_time` is in milliseconds and
/// `balance_version` is a bare number, as Gate wrote them on the wire.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/unified/constructed/get_unified_accounts.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .unified()
        .get_unified_accounts(GetUnifiedAccounts::new().currency("USDT").sub_uid("10002"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/unified/accounts?currency=USDT&sub_uid=10002",
        Signature::Masked,
    );
    let account = answer.data;
    assert_eq!(account.user_id, 10_001);
    assert_eq!(account.refresh_time, Some(1_761_314_123_456));
    assert_eq!(account.mode, Some(UnifiedMode::SingleCurrency));
    assert_eq!(account.total_initial_margin, Some(Decimal::ZERO));
    assert_eq!(
        account.unified_account_total_equity,
        Some(Decimal::new(12_205, 1))
    );
    let usdt = &account.balances["USDT"];
    assert_eq!(usdt.available, Some(Decimal::new(12_005, 1)));
    assert_eq!(usdt.funding_version.as_deref(), Some("0"));
    assert_eq!(usdt.imr, Some(Decimal::new(102, 4)));
    assert_eq!(usdt.available_margin, Some(Decimal::new(1208, 0)));
    assert_eq!(usdt.enabled_collateral, Some(true));
    assert_eq!(usdt.balance_version, Some(Decimal::new(42, 0)));
}

/// The answer is the example that Gate prints for the route, unchanged, and not an answer to this
/// request. It has neither `refresh_time` nor `mode`, and its balances carry only the fields of the
/// multi-currency margin mode.
#[tokio::test]
async fn the_vendor_example_without_refresh_time_and_mode_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/unified/vendor_examples/get_unified_accounts.json"),
        &[],
    ));

    let account = signing_client(transport)
        .unified()
        .get_unified_accounts(GetUnifiedAccounts::new())
        .await
        .unwrap()
        .data;

    assert_eq!(account.refresh_time, None);
    assert_eq!(account.mode, None);
}
