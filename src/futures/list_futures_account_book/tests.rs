use std::time::Duration;

use rust_decimal::Decimal;

use super::ListFuturesAccountBook;
use crate::futures::Settle;
use crate::futures::enums::AccountBookType;
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is the vendor's own example of the record, from Gate's `OpenAPI` document, and not
/// an answer to this request. Its `time` is a bare number with a fraction. The view is `btc`, so
/// the signed path carries the settlement currency of the view. The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
#[tokio::test]
async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/futures/vendor_examples/list_futures_account_book.json"
        ),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .futures(Settle::Btc)
        .list_futures_account_book(
            ListFuturesAccountBook::new()
                .contract("BTC_USD")
                .limit(1000)
                .offset(20)
                .from(Duration::from_secs(1_761_000_000))
                .to(Duration::from_millis(1_761_300_000_999))
                .r#type("fee"),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/futures/btc/account_book?contract=BTC_USD&limit=1000&offset=20&from=1761000000&to=1761300000&type=fee",
        Signature::Masked,
    );
    let records = answer.data;
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(record.id.as_deref(), Some("1"));
    assert_eq!(record.time, Some(Decimal::new(1_682_294_400_123_456, 6)));
    assert_eq!(record.change, Some(Decimal::new(10_152_188, 12)));
    assert_eq!(record.r#type, Some(AccountBookType::Fee));
    assert_eq!(record.trade_id.as_deref(), Some("1"));
}

/// The record of a signed canary run states that `update_id` was a string or an integer, and not
/// on which rows. A row with each form, and a row with neither, decode through the client.
#[tokio::test]
async fn update_id_reads_as_the_same_text_from_a_string_and_from_an_integer() {
    let transport = MockTransport::replying(Answer::json(
        r#"[
            {"id": "1", "update_id": "9007199254740993"},
            {"id": "2", "update_id": 9007199254740993},
            {"id": "3"}
        ]"#,
        &[],
    ));

    let answer = signing_client(transport)
        .futures(Settle::Usdt)
        .list_futures_account_book(ListFuturesAccountBook::new())
        .await
        .unwrap();

    let update_ids: Vec<_> = answer
        .data
        .iter()
        .map(|record| record.update_id.as_deref())
        .collect();
    assert_eq!(
        update_ids,
        [Some("9007199254740993"), Some("9007199254740993"), None]
    );
}
