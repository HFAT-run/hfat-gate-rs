use hfat_core::http::Method;
use rust_decimal::Decimal;

use super::CancelAllSpotOrders;
use crate::spot::enums::{ActionMode, FinishAs, OrderAccount, OrderStatus, TradeSide};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport};

/// The answer is the example that Gate prints for this route, because the crate's tests hold no
/// recorded answer of it.
#[tokio::test]
async fn a_signed_cancel_of_all_orders_has_the_expected_uri_and_the_answer_decodes() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/spot/vendor_examples/cancel_all_spot_orders.json"),
        &[],
    ));

    let answer = signing_client(transport.clone())
        .spot()
        .cancel_all_spot_orders(
            CancelAllSpotOrders::new()
                .currency_pair("BTC_USDT")
                .side("buy")
                .account("unified")
                .trade_quote("USDT")
                .action_mode(ActionMode::Result),
        )
        .await
        .unwrap();

    assert_signed(
        &transport.only_request(),
        &Method::DELETE,
        "https://api.gateio.ws/api/v4/spot/orders?currency_pair=BTC_USDT&side=buy&account=unified&trade_quote=USDT&action_mode=RESULT",
        "",
        Signature::Masked,
    );
    let [cancellation] = answer.data.as_slice() else {
        panic!("expected one result, got {:?}", answer.data);
    };
    assert_eq!(cancellation.id.as_deref(), Some("1852454420"));
    assert_eq!(cancellation.succeeded, Some(true));
    assert_eq!(cancellation.label, None);
    assert_eq!(cancellation.create_time, Some(Decimal::from(1_710_488_334)));
    assert_eq!(cancellation.update_time, Some(Decimal::from(1_710_488_334)));
    assert_eq!(cancellation.create_time_ms, Some(1_710_488_334_073));
    assert_eq!(cancellation.status, Some(OrderStatus::Closed));
    assert_eq!(cancellation.account, Some(OrderAccount::Unified));
    assert_eq!(cancellation.side, Some(TradeSide::Buy));
    assert_eq!(cancellation.fee, Some(Decimal::new(22, 8)));
    assert_eq!(cancellation.avg_deal_price, Some(Decimal::new(634_693, 1)));
    assert_eq!(cancellation.finish_as, Some(FinishAs::Filled));
}
