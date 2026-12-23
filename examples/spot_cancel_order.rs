//! Cancels one open spot order of `BTC_USDT` by its order id.
//!
//! It changes a real account. The order id is the one that `spot_limit_order` prints. The `text`
//! that you set on the order works too while the order is open.
//!
//! It reads the API key from the text file `gate_api_key.txt` and the secret from
//! `gate_api_secret.txt`, both in the current directory. The key needs the spot trade permission.
//!
//! Run it with `cargo run --example spot_cancel_order -- <order id>`.

use std::sync::Arc;

use hfat_gate::GateClient;
use hfat_gate::hfat_core::{Credentials, ReqwestTransport, SyncedClock};
use hfat_gate::spot::CancelSpotOrder;

const PAIR: &str = "BTC_USDT";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let order_id = std::env::args()
        .nth(1)
        .ok_or("pass the order id: cargo run --example spot_cancel_order -- <order id>")?;
    let api_key = std::fs::read_to_string("gate_api_key.txt")?;
    let secret = std::fs::read_to_string("gate_api_secret.txt")?;
    let clock = Arc::new(SyncedClock::new());
    let client = GateClient::builder(ReqwestTransport::new()?)
        .clock(clock.clone())
        .credentials(Credentials::hmac_sha512(
            api_key.trim().to_owned(),
            secret.trim().to_owned(),
        ))
        .build();
    let spot = client.spot();
    spot.sync_clock(&clock).await?;

    let order = spot
        .cancel_spot_order(CancelSpotOrder::new(order_id, PAIR))
        .await?
        .data;
    println!(
        "cancelled order {}: status {:?}, left {:?}",
        order.id, order.status, order.left
    );
    Ok(())
}
