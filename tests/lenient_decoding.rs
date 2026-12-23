//! A key that this release does not model must never fail a call of a program that reads real
//! answers. The strict mode that fails on such a key belongs to the tests of the crate and to the
//! canary, behind the feature `deny-unknown-fields`.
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
    not(feature = "deny-unknown-fields")
))]

mod common;

#[cfg(feature = "spot")]
use common::Fixed;
#[cfg(feature = "spot")]
use hfat_gate::GateClient;
#[cfg(feature = "spot")]
use hfat_gate::spot::{GetOrderBook, GetSpotCandlesticks};

#[test]
fn an_extra_key_in_any_object_of_any_answer_never_fails_the_decoding() {
    let refused: Vec<String> = common::extra_keys::outcomes()
        .into_iter()
        .filter(|outcome| !outcome.decoded)
        .map(|outcome| outcome.case)
        .collect();

    assert!(
        refused.is_empty(),
        "these objects refused a key that they do not model: {refused:#?}"
    );
}

#[cfg(feature = "spot")]
#[tokio::test]
async fn a_third_value_in_a_level_of_the_order_book_never_fails_the_call() {
    let body = r#"{"current":1,"update":1,"asks":[["4.0","1.0","a value added later"]],"bids":[]}"#;

    let book = GateClient::new(Fixed(body))
        .spot()
        .get_order_book(GetOrderBook::new("BTC_USDT"))
        .await
        .unwrap();

    assert_eq!(book.data.asks[0].amount.to_string(), "1.0");
}

#[cfg(feature = "spot")]
#[tokio::test]
async fn a_ninth_value_in_a_candlestick_row_never_fails_the_call() {
    let body = r#"[["1793189820","1.5","2","3","1","2","0.5","true","a value added later"]]"#;

    let rows = GateClient::new(Fixed(body))
        .spot()
        .get_spot_candlesticks(GetSpotCandlesticks::new("BTC_USDT"))
        .await
        .unwrap();

    assert_eq!(rows.data[0].quote_volume.to_string(), "1.5");
}
