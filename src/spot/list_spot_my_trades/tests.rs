use std::time::Duration;

use hfat_core::WithRaw;
use rust_decimal::Decimal;

use super::ListSpotMyTrades;
use crate::spot::enums::{TradeRole, TradeSide};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/spot/constructed/list_spot_my_trades.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .list_spot_my_trades(
            ListSpotMyTrades::new()
                .currency_pair("BTC_USDT")
                .limit(1000)
                .page(2)
                .order_id("12345678901")
                .account("spot")
                .from(Duration::from_secs(1_761_300_000))
                .to(Duration::from_millis(1_761_310_000_999)),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/spot/my_trades?currency_pair=BTC_USDT&limit=1000&page=2&order_id=12345678901&account=spot&from=1761300000&to=1761310000",
        Signature::Masked,
    );
    let trades = answer.data;
    assert_eq!(trades.len(), 1);
    let trade = &trades[0];
    assert_eq!(trade.id.as_deref(), Some("225357642"));
    assert_eq!(trade.order_id.as_deref(), Some("12345678901"));
    assert_eq!(trade.side, Some(TradeSide::Buy));
    assert_eq!(trade.role, Some(TradeRole::Maker));
    assert_eq!(trade.fee, Some(Decimal::new(2, 6)));
    assert_eq!(trade.fee_currency.as_deref(), Some("BTC"));
    assert_eq!(trade.gt_fee, Some(Decimal::ZERO));
    assert_eq!(trade.deal, Some(Decimal::new(130_001, 3)));
    assert_eq!(
        trade.create_time_ms,
        Some(Decimal::new(1_761_300_000_123_456_000, 6))
    );
}

/// The answer is the constructed fixture of this route, so its values are test data.
///
/// catches: a raw text that is not the slice of the body, such as a text rendered from a parsed
/// value, which has no line breaks and sorted keys. The element of the fixture has both.
#[tokio::test]
async fn the_answer_with_raw_keeps_the_exact_bytes_of_each_trade() {
    const BODY: &str =
        include_str!("../../../tests/fixtures/spot/constructed/list_spot_my_trades.json");
    const ELEMENT: &str = r#"{
    "id": "225357642",
    "create_time": "1761300000",
    "create_time_ms": "1761300000123.456000",
    "currency_pair": "BTC_USDT",
    "side": "buy",
    "role": "maker",
    "amount": "0.002",
    "price": "65000.5",
    "order_id": "12345678901",
    "fee": "0.000002",
    "fee_currency": "BTC",
    "point_fee": "0",
    "gt_fee": "0",
    "amend_text": "-",
    "sequence_id": "588018",
    "text": "t-my-order",
    "deal": "130.001",
    "trade_quote": "USDT"
  }"#;
    let transport = MockTransport::replying(Answer::json(BODY, &[]));

    let answer = signing_client(transport.clone())
        .spot()
        .list_spot_my_trades_with_raw(ListSpotMyTrades::new().currency_pair("BTC_USDT"))
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/spot/my_trades?currency_pair=BTC_USDT",
        Signature::Masked,
    );
    let raws: Vec<&str> = answer.data.iter().map(WithRaw::raw).collect();
    assert_eq!(raws, [ELEMENT]);
    assert!(BODY.contains(ELEMENT));
}
