use hfat_core::SyncedClock;

use super::Settle;
use crate::test_support::{Answer, MockTransport};
use crate::{EndpointId, GateClient};

#[tokio::test]
async fn the_futures_view_reads_the_clock_from_the_spot_host() {
    let transport = MockTransport::replying(Answer::json(r#"{"server_time":1761314123123}"#, &[]));
    let client = GateClient::builder(transport.clone())
        .spot_base_url("https://spot.example")
        .futures_base_url("https://futures.example")
        .build();

    client
        .futures(Settle::Usdt)
        .sync_clock(&SyncedClock::new())
        .await
        .unwrap();

    let request = transport.only_request();
    assert_eq!(request.uri(), "https://spot.example/api/v4/spot/time");
    assert_eq!(transport.only_endpoint(), EndpointId::ServerTime);
}
