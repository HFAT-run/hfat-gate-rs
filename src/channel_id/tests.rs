use super::ChannelId;

/// The format that this crate checks is 1 to 19 characters of `a-z` and `0-9`, and the client
/// never repairs a text.
#[test]
fn a_channel_id_follows_the_format_of_this_crate_and_is_sent_as_given() {
    for accepted in ["hfat", "0123456789abcdefghi", "a"] {
        assert_eq!(
            ChannelId::new(accepted).map(|channel_id| channel_id.as_str().to_owned()),
            Ok(accepted.to_owned()),
            "{accepted:?} follows the format of this crate"
        );
    }
    for refused in [
        "",
        "0123456789abcdefghij",
        "HFAT",
        "Hfat",
        "broker-1",
        "broker_1",
        " hfat",
        "hfat\n",
        "hf\u{e4}t",
    ] {
        assert_eq!(
            ChannelId::new(refused).map_err(|error| error.text().to_owned()),
            Err(refused.to_owned()),
            "{refused:?} does not follow the format of this crate"
        );
    }
}

#[cfg(all(feature = "spot", feature = "hmac"))]
#[tokio::test]
async fn a_client_sends_the_channel_id_of_its_builder_and_none_when_it_is_turned_off() {
    use hfat_core::Credentials;
    use hfat_core::Quantity;
    use rust_decimal::Decimal;

    use crate::GateClient;
    use crate::spot::CreateSpotOrder;
    use crate::spot::enums::TradeSide;
    use crate::test_support::{Answer, MockTransport, channel_id_header};

    let order = || {
        CreateSpotOrder::raw(
            "BTC_USDT",
            TradeSide::Buy,
            Quantity::new(Decimal::new(1, 3)).unwrap(),
        )
    };
    let with_own_id = MockTransport::replying(Answer::json(r#"{"id":"1"}"#, &[]));
    let turned_off = MockTransport::replying(Answer::json(r#"{"id":"1"}"#, &[]));

    GateClient::builder(with_own_id.clone())
        .credentials(Credentials::hmac_sha512("test-key", "test-secret"))
        .channel_id(ChannelId::new("mybroker7").unwrap())
        .build()
        .spot()
        .create_spot_order(order())
        .await
        .unwrap();
    GateClient::builder(turned_off.clone())
        .credentials(Credentials::hmac_sha512("test-key", "test-secret"))
        .without_channel_id()
        .build()
        .spot()
        .create_spot_order(order())
        .await
        .unwrap();

    assert_eq!(
        channel_id_header(&with_own_id.only_request()),
        Some("mybroker7")
    );
    assert_eq!(channel_id_header(&turned_off.only_request()), None);
}
