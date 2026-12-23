use hfat_core::http::{Method, StatusCode};
use hfat_core::{Price, Quantity};
use rust_decimal::Decimal;

use super::{CreateSpotPricePutOrder, CreateSpotPriceTrigger, CreateSpotPriceTriggeredOrder};
use crate::spot::enums::{PriceOrderAccount, PriceOrderTimeInForce, PriceTriggerRule, TradeSide};
use crate::test_support::signed::{Signature, assert_signed, signing_client};
use crate::test_support::{Answer, MockTransport, channel_id_header};

fn amount() -> Quantity {
    Quantity::new(Decimal::new(1, 3)).unwrap()
}

/// The answer is Gate's printed example, with the status 201 that Gate documents for the route.
#[tokio::test]
async fn a_signed_price_triggered_order_carries_the_expected_body_and_the_id_decodes() {
    let transport = MockTransport::replying(Answer::with_status(
        StatusCode::CREATED,
        include_str!(
            "../../../tests/fixtures/spot/vendor_examples/create_spot_price_triggered_order.json"
        ),
        &[],
    ));
    let request = CreateSpotPriceTriggeredOrder::new(
        "BTC_USDT",
        CreateSpotPriceTrigger::new(
            Decimal::new(60_000, 0),
            PriceTriggerRule::GreaterThanOrEqual,
        )
        .expiration(86_400),
        CreateSpotPricePutOrder::limit(
            TradeSide::Sell,
            amount(),
            Price::new(Decimal::new(60_100, 0)),
            PriceOrderAccount::Normal,
            PriceOrderTimeInForce::Gtc,
        )
        .auto_borrow(false)
        .auto_repay(false)
        .text("api"),
    );

    let answer = signing_client(transport.clone())
        .spot()
        .create_spot_price_triggered_order(request)
        .await
        .unwrap();

    let sent = transport.only_request();
    assert_eq!(channel_id_header(&sent), None);
    assert_signed(
        &sent,
        &Method::POST,
        "https://api.gateio.ws/api/v4/spot/price_orders",
        r#"{"trigger":{"price":"60000","rule":">=","expiration":86400},"put":{"type":"limit","side":"sell","price":"60100","amount":"0.001","account":"normal","time_in_force":"gtc","auto_borrow":false,"auto_repay":false,"text":"api"},"market":"BTC_USDT"}"#,
        Signature::Masked,
    );
    assert_eq!(answer.data.id, Some(1_432_329));
    assert_eq!(answer.data.id_string, None);
}

#[test]
fn a_market_put_sends_the_type_market_and_a_raw_put_sends_no_type() {
    let put = |order: CreateSpotPricePutOrder| serde_json::to_string(&order.body).unwrap();
    let price = Price::new(Decimal::new(59_000, 0));

    assert_eq!(
        put(CreateSpotPricePutOrder::market(
            TradeSide::Buy,
            amount(),
            price,
            PriceOrderAccount::Unified,
            PriceOrderTimeInForce::Ioc,
        )),
        r#"{"type":"market","side":"buy","price":"59000","amount":"0.001","account":"unified","time_in_force":"ioc"}"#
    );
    assert_eq!(
        put(CreateSpotPricePutOrder::raw(
            TradeSide::Buy,
            amount(),
            price,
            PriceOrderAccount::Margin,
            PriceOrderTimeInForce::Gtc,
        )),
        r#"{"side":"buy","price":"59000","amount":"0.001","account":"margin","time_in_force":"gtc"}"#
    );
}
