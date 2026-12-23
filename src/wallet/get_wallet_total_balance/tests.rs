use hfat_core::lenient::ExactAmount;
use rust_decimal::Decimal;

use super::GetWalletTotalBalance;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are
/// test data. The signed canary replaces it with a recorded answer.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/wallet/constructed/get_wallet_total_balance.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .wallet()
        .get_wallet_total_balance(GetWalletTotalBalance::new().currency("USDT"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/wallet/total_balance?currency=USDT",
        Signature::Masked,
    );
    let balance = answer.data;
    let total = balance.total.unwrap();
    assert_eq!(
        total.amount,
        Some(ExactAmount::Decimal(Decimal::new(152_075, 2)))
    );
    assert_eq!(total.unrealised_pnl, Some(Decimal::new(-325, 2)));
    let details = balance.details.unwrap();
    assert_eq!(
        details["spot"].amount,
        Some(ExactAmount::Decimal(Decimal::new(12_709_975, 4)))
    );
    assert_eq!(details["margin"].borrowed, Some(Decimal::ZERO));
}

/// The answer is the example that Gate prints for the route in its `OpenAPI` document. Three of
/// its amounts have 39 or 40 significant digits, which no `Decimal` holds without rounding, so
/// they keep Gate's text. The amount of `finance` has 29 and fits a `Decimal` exactly.
#[tokio::test]
async fn an_amount_of_the_vendor_example_beyond_a_decimal_keeps_the_text_of_gate() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/wallet/vendor_examples/get_wallet_total_balance.json"
        ),
        &[],
    ));

    let balance = signing_client(transport)
        .wallet()
        .get_wallet_total_balance(GetWalletTotalBalance::new())
        .await
        .unwrap()
        .data;

    let beyond = |text: &str| Some(ExactAmount::BeyondDecimal(text.to_owned()));
    assert_eq!(
        balance.total.unwrap().amount,
        beyond("633967350312281193.068368815439797304437")
    );
    let details = balance.details.unwrap();
    assert_eq!(
        details["spot"].amount,
        beyond("42264489969935775.5160259954878034182418")
    );
    assert_eq!(
        details["quant"].amount,
        beyond("591702859674467879.6488202650892478553852")
    );
    assert_eq!(
        details["finance"].amount,
        Some(ExactAmount::Decimal(
            "662714381.70310327810191647181".parse().unwrap()
        ))
    );
}
