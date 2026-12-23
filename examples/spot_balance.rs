//! Reads the balances of the spot account and prints every currency that is not empty.
//!
//! It reads the API key from the text file `gate_api_key.txt` and the secret from
//! `gate_api_secret.txt`, both in the current directory. The key needs the spot read permission.
//!
//! Run it with `cargo run --example spot_balance`.

use std::sync::Arc;

use hfat_gate::GateClient;
use hfat_gate::hfat_core::{Credentials, ReqwestTransport, SyncedClock};
use hfat_gate::spot::ListSpotAccounts;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    let accounts = spot.list_spot_accounts(ListSpotAccounts::new()).await?.data;
    for account in accounts
        .iter()
        .filter(|account| !(account.available + account.locked).is_zero())
    {
        println!(
            "{}: available {}, locked {}",
            account.currency, account.available, account.locked
        );
    }
    Ok(())
}
