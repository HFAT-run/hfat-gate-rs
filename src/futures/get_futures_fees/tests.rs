use rust_decimal::Decimal;

use super::{FuturesFee, GetFuturesFees};
use crate::futures::Settle;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The view is `btc`, so the signed
/// path carries the settlement currency of the view. The answer is a map keyed by the contract,
/// and its maker rate is negative.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_futures_fees.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .get_futures_fees(GetFuturesFees::new().contract("BTC_USD"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/fee?contract=BTC_USD",
        Signature::Masked,
    );
    let fees = answer.data;
    assert_eq!(fees.len(), 1);
    assert_eq!(
        fees["BTC_USD"],
        FuturesFee {
            taker_fee: Some(Decimal::new(75, 5)),
            maker_fee: Some(Decimal::new(-1, 4)),
            rpi_maker_fee: Some(Decimal::new(-5, 5)),
        }
    );
}
