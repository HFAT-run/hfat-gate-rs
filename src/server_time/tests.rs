use std::time::{SystemTime, UNIX_EPOCH};

use hfat_core::SyncedClock;

use crate::test_support::{Answer, MockTransport};
use crate::{EndpointId, GateClient};

#[tokio::test]
async fn the_server_time_is_milliseconds_so_a_clock_one_hour_ahead_gets_an_offset_of_one_hour() {
    let now = u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap();
    let transport = MockTransport::replying(Answer::json(
        &format!(r#"{{"server_time":{}}}"#, now + 3_600_000),
        &[],
    ));
    let client = GateClient::new(transport.clone());

    let synced = client
        .sync_clock_from_spot_time(&SyncedClock::new())
        .await
        .unwrap();

    let one_hour = 3_600_000_000_i64;
    assert!(
        (synced.offset_microseconds - one_hour).abs() < 5_000_000,
        "{}",
        synced.offset_microseconds
    );
    assert_eq!(transport.only_endpoint(), EndpointId::ServerTime);
    assert_eq!(
        transport.only_request().uri(),
        "https://api.gateio.ws/api/v4/spot/time"
    );
}
