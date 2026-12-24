//! Places a limit buy of the USDT futures contract `BTC_USDT` 2 percent below the mark price, and
//! says what is known about the order when the call fails.
//!
//! It places a real order with real money and leaves it open. A fill opens a long position, or
//! reduces the short position that an account in one-way mode already holds. The leverage and the
//! margin mode of the account apply, and the program changes no setting. The size is the smallest
//! that the contract accepts.
//!
//! It reads the API key from the text file `gate_api_key.txt` and the secret from
//! `gate_api_secret.txt`, both in the current directory. The key needs the futures trade
//! permission.
//!
//! Run it with `cargo run --example futures_limit_order --features futures`.

use std::sync::Arc;
use std::time::SystemTime;

use hfat_gate::GateClient;
use hfat_gate::futures::{CreateFuturesOrder, GetFuturesContract, OrderSide, Settle};
use hfat_gate::hfat_core::{
    Clock, Credentials, Outcome, Price, Quantity, ReqwestTransport, SyncedClock,
};
use hfat_gate::rust_decimal::Decimal;

const CONTRACT: &str = "BTC_USDT";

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
    let futures = client.futures(Settle::Usdt);
    futures.sync_clock(&clock).await?;

    let contract = futures
        .get_futures_contract(GetFuturesContract::new(CONTRACT))
        .await?
        .data;

    let discount = Decimal::new(2, 2).min(contract.order_price_deviate / Decimal::TWO);
    let step = contract.order_price_round;
    let price = (contract.mark_price * (Decimal::ONE - discount) / step).ceil() * step;
    let size = contract.order_size_min;
    println!(
        "{CONTRACT}: mark price {}, one contract holds {} BTC, the order of {size} holds {} BTC",
        contract.mark_price,
        contract.quanto_multiplier,
        size * contract.quanto_multiplier
    );

    let seconds = clock
        .now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_secs();
    let text = format!("t-example-{seconds}");
    let request = CreateFuturesOrder::limit(
        CONTRACT,
        OrderSide::Buy,
        Quantity::new(size)?,
        Price::new(price),
    )
    .text(text.as_str());

    match futures.create_futures_order(request).await {
        Ok(answer) => {
            let order = answer.data;
            println!(
                "placed order {}: buy {size} contracts at {price}, status {:?}, text {text}",
                order.id, order.status
            );
            println!(
                "cancel it on Gate's futures page, or in code with cancel_futures_order and the id {}",
                order.id
            );
            Ok(())
        }
        Err(error) => {
            match error.outcome() {
                Outcome::NotSent => println!("the order was not sent"),
                Outcome::Rejected => println!("Gate refused the order and changed nothing"),
                _ => println!(
                    "the order may exist, so before you send it again look for the text {text} \
                     on Gate's futures page, or call get_futures_order with it in place of the id"
                ),
            }
            Err(error.into())
        }
    }
}
