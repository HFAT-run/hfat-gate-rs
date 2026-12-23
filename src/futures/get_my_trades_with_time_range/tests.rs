use std::time::Duration;

use hfat_core::WithRaw;
use rust_decimal::Decimal;

use super::GetMyTradesWithTimeRange;
use crate::futures::Settle;
use crate::futures::enums::TradeRole;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The view is `btc`, so the signed
/// path carries the settlement currency of the view. `trade_id` and `order_id` are text, as Gate
/// writes them on this route. The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/constructed/get_my_trades_with_time_range.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .get_my_trades_with_time_range(
            GetMyTradesWithTimeRange::new()
                .contract("BTC_USD")
                .from(Duration::from_secs(1_761_000_000))
                .to(Duration::from_millis(1_761_300_000_999))
                .limit(1000)
                .offset(5)
                .role("maker"),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/my_trades_timerange?contract=BTC_USD&from=1761000000&to=1761300000&limit=1000&offset=5&role=maker",
        Signature::Masked,
    );
    let trades = answer.data;
    assert_eq!(trades.len(), 1);
    let trade = &trades[0];
    assert_eq!(trade.trade_id, Some(121_234_231));
    assert_eq!(trade.order_id, Some(21_893_289_839));
    assert_eq!(trade.create_time, Some(Decimal::new(1_761_100_000_123, 3)));
    assert_eq!(trade.close_size, Some(Decimal::ZERO));
    assert_eq!(trade.role, Some(TradeRole::Maker));
    assert_eq!(trade.fee, Some(Decimal::new(-1, 4)));
}

/// The answer is the constructed fixture of this route, so its values are test data. The view is
/// `usdt`, so the path carries the settlement currency of the view.
///
/// catches: a raw text that is not the slice of the body, such as a text rendered from a parsed
/// value, which has no line breaks and sorted keys. The element of the fixture has both.
#[tokio::test]
async fn the_answer_with_raw_keeps_the_exact_bytes_of_each_fill() {
    const BODY: &str = include_str!(
        "../../../tests/fixtures/futures/constructed/get_my_trades_with_time_range.json"
    );
    const ELEMENT: &str = r#"{
    "trade_id": "121234231",
    "create_time": 1761100000.123,
    "contract": "BTC_USD",
    "order_id": "21893289839",
    "size": "3",
    "close_size": "0",
    "price": "70000",
    "role": "maker",
    "text": "t-123456",
    "fee": "-0.0001",
    "point_fee": "0",
    "biz_info": "-",
    "amend_text": "-"
  }"#;
    let transport = MockTransport::replying(Answer::json(BODY, &[]));

    let answer = signing_client(transport.clone())
        .futures(Settle::Usdt)
        .get_my_trades_with_time_range_with_raw(
            GetMyTradesWithTimeRange::new().contract("BTC_USDT"),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/usdt/my_trades_timerange?contract=BTC_USDT",
        Signature::Masked,
    );
    let raws: Vec<&str> = answer.data.iter().map(WithRaw::raw).collect();
    assert_eq!(raws, [ELEMENT]);
    assert!(BODY.contains(ELEMENT));
}
