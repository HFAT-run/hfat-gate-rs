use std::time::Duration;

use rust_decimal::Decimal;

use super::ListSpotOrders;
use crate::spot::enums::{FinishAs, OrderAccount, OrderType, TradeSide};
use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is built from the response table of Gate's documentation, so its values are test
/// data. The signed canary replaces it with a recorded answer. The start is built in seconds and
/// the end in milliseconds with a remainder, and the query carries both in whole seconds.
///
/// The test holds the literal signature of the query as sent. Gate signs the query unsorted, and
/// the query here is not in sorted order, so a signer that sorts it fails here.
#[tokio::test]
async fn a_signed_request_carries_the_literal_signature_and_the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/spot/constructed/list_spot_orders.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .list_spot_orders(
            ListSpotOrders::new("BTC_USDT", "finished")
                .page(2)
                .limit(1000)
                .account("unified")
                .from(Duration::from_secs(1_761_300_000))
                .to(Duration::from_millis(1_761_310_000_999))
                .side("sell"),
        )
        .await
        .unwrap();

    assert_signed_get(
        &transport.only_request(),
        "https://api.gateio.ws/api/v4/spot/orders?currency_pair=BTC_USDT&status=finished&page=2&limit=1000&account=unified&from=1761300000&to=1761310000&side=sell",
        Signature::Literal(
            "92564aae7306cd120bcc824771a8b9ff1179a1166ad3a938ceae6f7d54588d8a408bbf445f26700f22d6b14200257b474d79e5b986921ea0b53793ec06801c10",
        ),
    );
    let orders = answer.data;
    assert_eq!(orders.len(), 2);

    let market = &orders[0];
    assert_eq!(market.id, "12345678902");
    assert_eq!(market.r#type, Some(OrderType::Market));
    assert_eq!(market.account, Some(OrderAccount::Unified));
    assert_eq!(market.side, Some(TradeSide::Sell));
    assert_eq!(market.price, Some(Decimal::ZERO));
    assert_eq!(market.finish_as, Some(FinishAs::UnifiedCheckFailed));

    assert_eq!(orders[1].finish_as, Some(FinishAs::UnknownReason));
    assert_eq!(orders[1].update_time, None);
}
