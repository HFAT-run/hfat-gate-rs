//! Finds out what happened to a spot order of `BTC_USDT` after a call that failed without a clear
//! answer, for example a timeout. It only reads, and places nothing.
//!
//! It finds the order by its `text`, the id that you chose before you sent it, because a failed
//! call returned no order id. Gate finds an open order by its `text`, and may not find a finished
//! one, so the program then looks through the finished orders of the last hour.
//!
//! It reads the API key from the text file `gate_api_key.txt` and the secret from
//! `gate_api_secret.txt`, both in the current directory. The key needs the spot read permission.
//!
//! Run it with `cargo run --example spot_order_status -- <text>`. The example `spot_limit_order`
//! prints the text of its order.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use hfat_gate::hfat_core::{Clock, Credentials, Error, ReqwestTransport, SyncedClock};
use hfat_gate::spot::types::Order;
use hfat_gate::spot::{GetSpotOrder, ListSpotOrders};
use hfat_gate::{GateClient, Label};

const PAIR: &str = "BTC_USDT";
const ONE_HOUR: Duration = Duration::from_secs(3600);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = std::env::args()
        .nth(1)
        .ok_or("pass the text of the order: cargo run --example spot_order_status -- <text>")?;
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

    match spot
        .get_spot_order(GetSpotOrder::new(text.as_str(), PAIR))
        .await
    {
        Ok(answer) => {
            report(&answer.data);
            return Ok(());
        }
        Err(Error::Api { error, .. }) if error.label() == Some(&Label::OrderNotFound) => {}
        Err(error) => return Err(error.into()),
    }

    let one_hour_ago = clock
        .now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .saturating_sub(ONE_HOUR);
    for page in 1.. {
        let orders = spot
            .list_spot_orders(
                ListSpotOrders::new(PAIR, "finished")
                    .from(one_hour_ago)
                    .page(page),
            )
            .await?
            .data;
        if orders.is_empty() {
            break;
        }
        if let Some(order) = orders
            .iter()
            .find(|order| order.text.as_deref() == Some(text.as_str()))
        {
            report(order);
            return Ok(());
        }
    }

    println!(
        "Gate shows no order with the text {text}, open or finished in the last hour. A request \
         can still arrive after this read, so read again before you send the order again."
    );
    Ok(())
}

fn report(order: &Order) {
    println!(
        "Gate has the order {}: status {:?}, finished as {:?}, left {:?}. Do not send it again.",
        order.id, order.status, order.finish_as, order.left
    );
}
