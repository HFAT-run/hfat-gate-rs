//! Places a spot limit buy of `BTC_USDT` 10 percent below the last price, and says what is known
//! about the order when the call fails.
//!
//! It places a real order with real money and leaves it open. The amount is the smallest that the
//! pair accepts, so the order holds a few USDT while it is open. Cancel it with the example
//! `spot_cancel_order`.
//!
//! It reads the API key from the text file `gate_api_key.txt` and the secret from
//! `gate_api_secret.txt`, both in the current directory. The key needs the spot trade permission.
//!
//! Run it with `cargo run --example spot_limit_order`.

use std::sync::Arc;
use std::time::SystemTime;

use hfat_gate::GateClient;
use hfat_gate::hfat_core::{
    Clock, Credentials, Outcome, Price, Quantity, ReqwestTransport, SyncedClock,
};
use hfat_gate::rust_decimal::{Decimal, RoundingStrategy};
use hfat_gate::spot::enums::TradeSide;
use hfat_gate::spot::{CreateSpotOrder, GetCurrencyPair, GetSpotTickers};

const PAIR: &str = "BTC_USDT";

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

    let pair = spot
        .get_currency_pair(GetCurrencyPair::new(PAIR))
        .await?
        .data;
    let tickers = spot
        .get_spot_tickers(GetSpotTickers::new().currency_pair(PAIR))
        .await?
        .data;
    let last = tickers.first().ok_or("Gate returned no ticker")?.last;

    let price = (last * Decimal::new(9, 1))
        .round_dp_with_strategy(pair.precision, RoundingStrategy::ToZero);
    let amount = (pair.min_quote_amount / price)
        .round_dp_with_strategy(pair.amount_precision, RoundingStrategy::AwayFromZero)
        .max(pair.min_base_amount);

    let seconds = clock
        .now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_secs();
    let text = format!("t-example-{seconds}");
    let request = CreateSpotOrder::limit(
        PAIR,
        TradeSide::Buy,
        Quantity::new(amount)?,
        Price::new(price),
    )
    .text(text.as_str());

    match spot.create_spot_order(request).await {
        Ok(answer) => {
            let order = answer.data;
            println!(
                "placed order {}: buy {amount} at {price}, status {:?}, text {text}",
                order.id, order.status
            );
            println!(
                "cancel it with: cargo run --example spot_cancel_order -- {}",
                order.id
            );
            Ok(())
        }
        Err(error) => {
            match error.outcome() {
                Outcome::NotSent => println!("the order was not sent"),
                Outcome::Rejected => println!("Gate refused the order and changed nothing"),
                _ => println!(
                    "the order may exist, so before you send it again run: \
                     cargo run --example spot_order_status -- {text}"
                ),
            }
            Err(error.into())
        }
    }
}
