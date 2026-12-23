//! With the feature `deny-unknown-fields`, an answer type must fail on a key that it does not
//! model, in every object of the answer and not only in the outermost one. The live canary relies
//! on that to notice a key that Gate adds.
#![cfg(all(
    any(
        feature = "spot",
        feature = "futures",
        feature = "wallet",
        feature = "unified",
        feature = "margin",
        feature = "account",
        feature = "rebate"
    ),
    feature = "deny-unknown-fields"
))]

mod common;

#[cfg(feature = "spot")]
use common::Fixed;
#[cfg(feature = "spot")]
use hfat_gate::GateClient;
#[cfg(feature = "spot")]
use hfat_gate::hfat_core::Error;
#[cfg(feature = "spot")]
use hfat_gate::spot::{GetOrderBook, GetSpotCandlesticks};

#[test]
fn an_extra_key_in_any_object_of_any_answer_fails_the_decoding() {
    let accepted: Vec<String> = common::extra_keys::outcomes()
        .into_iter()
        .filter(|outcome| outcome.decoded)
        .map(|outcome| outcome.case)
        .collect();

    assert!(
        accepted.is_empty(),
        "these objects accepted a key that they do not model: {accepted:#?}"
    );
}

#[cfg(feature = "spot")]
#[tokio::test]
async fn a_third_value_in_a_level_of_the_order_book_fails_the_decoding() {
    let body = r#"{"current":1,"update":1,"asks":[["4.0","1.0","a value added later"]],"bids":[]}"#;

    let result = GateClient::new(Fixed(body))
        .spot()
        .get_order_book(GetOrderBook::new("BTC_USDT"))
        .await;

    assert!(matches!(result, Err(Error::Decode { .. })), "{result:?}");
}

#[cfg(feature = "spot")]
#[tokio::test]
async fn a_ninth_value_in_a_candlestick_row_fails_the_decoding() {
    let body = r#"[["1793189820","1.5","2","3","1","2","0.5","true","a value added later"]]"#;

    let result = GateClient::new(Fixed(body))
        .spot()
        .get_spot_candlesticks(GetSpotCandlesticks::new("BTC_USDT"))
        .await;

    assert!(matches!(result, Err(Error::Decode { .. })), "{result:?}");
}
