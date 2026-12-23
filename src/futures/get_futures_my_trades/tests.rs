use hfat_core::WithRaw;
use rust_decimal::Decimal;

use super::GetFuturesMyTrades;
use crate::futures::Settle;
use crate::futures::enums::TradeRole;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. `order_id` is text and
/// `create_time` is a bare number with a fraction, as Gate types them in this table.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/futures/constructed/get_futures_my_trades.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_futures_my_trades(
            GetFuturesMyTrades::new()
                .contract("BTC_USDT")
                .order(36_028_797_018_963_971)
                .limit(1000)
                .offset(5)
                .last_id("225357642"),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/my_trades?contract=BTC_USDT&order=36028797018963971&limit=1000&offset=5&last_id=225357642",
        Signature::Masked,
    );
    let trades = answer.data;
    assert_eq!(trades.len(), 1);
    let trade = &trades[0];
    assert_eq!(trade.id, Some(225_357_642));
    assert_eq!(trade.order_id, Some(36_028_797_018_963_971));
    assert_eq!(trade.size, Some(Decimal::new(-5, 0)));
    assert_eq!(trade.close_size, Some(Decimal::new(-5, 0)));
    assert_eq!(trade.role, Some(TradeRole::Taker));
    assert_eq!(trade.fee, Some(Decimal::new(125, 4)));
    assert_eq!(trade.create_time, Some(Decimal::new(1_761_300_000_123, 3)));
    assert_eq!(trade.trade_value, Some(Decimal::new(3_250_005, 4)));
}

/// The answer is the constructed fixture of this route, so its values are test data. The view is
/// `btc`, so the path carries the settlement currency of the view.
///
/// catches: a raw text that is not the slice of the body, such as a text rendered from a parsed
/// value, which has no line breaks and sorted keys. The element of the fixture has both.
#[tokio::test]
async fn the_answer_with_raw_keeps_the_exact_bytes_of_each_fill() {
    const BODY: &str =
        include_str!("../../../tests/fixtures/futures/constructed/get_futures_my_trades.json");
    const ELEMENT: &str = r#"{
    "id": 225357642,
    "order_id": "36028797018963971",
    "contract": "BTC_USDT",
    "size": "-5",
    "price": "65000.1",
    "fee": "0.0125",
    "role": "taker",
    "create_time": 1761300000.123,
    "close_size": "-5",
    "text": "t-my-order-1",
    "point_fee": "0",
    "biz_info": "-",
    "amend_text": "-",
    "trade_value": "325.0005"
  }"#;
    let transport = MockTransport::replying(Answer::json(BODY, &[]));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .get_futures_my_trades_with_raw(GetFuturesMyTrades::new().contract("BTC_USD"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/my_trades?contract=BTC_USD",
        Signature::Masked,
    );
    let raws: Vec<&str> = answer.data.iter().map(WithRaw::raw).collect();
    assert_eq!(raws, [ELEMENT]);
    assert!(BODY.contains(ELEMENT));
}
