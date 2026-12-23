use rust_decimal::Decimal;

use super::GetMarginUserAccount;
use crate::margin::enums::MarginAccountType;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/margin/constructed/get_margin_user_account.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .margin()
        .get_margin_user_account(GetMarginUserAccount::new().currency_pair("BTC_USDT"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/margin/user/account?currency_pair=BTC_USDT",
        Signature::Masked,
    );
    let account = &answer.data[0];
    assert_eq!(account.account_type, Some(MarginAccountType::Mmr));
    assert_eq!(account.leverage, Some(Decimal::new(10, 0)));
    assert_eq!(account.mmr, Some(Decimal::new(732, 4)));
    let base = account.base.as_ref().unwrap();
    assert_eq!(base.available, Some(Decimal::new(105, 3)));
    assert_eq!(base.interest, Some(Decimal::new(12, 6)));
    let quote = account.quote.as_ref().unwrap();
    assert_eq!(quote.currency.as_deref(), Some("USDT"));
    assert_eq!(quote.available, Some(Decimal::new(152_075, 2)));
}
