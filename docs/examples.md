# hfat-gate examples

Each program below is a whole file of [`examples/`](https://github.com/HFAT-run/hfat-gate-rs/tree/main/examples). Run one with `cargo run --example <name>`.

## Read the price of a spot pair

Reads the last price, the best bid and the best ask of a spot pair.

Needs: nothing. File: `examples/spot_price.rs`.

```rust
//! Reads the last price, the best bid and the best ask of a spot pair. It needs no API key.
//!
//! Run it with `cargo run --example spot_price`, or name another pair:
//! `cargo run --example spot_price -- ETH_USDT`.

use hfat_gate::GateClient;
use hfat_gate::hfat_core::ReqwestTransport;
use hfat_gate::spot::GetSpotTickers;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pair = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "BTC_USDT".to_owned());
    let client = GateClient::new(ReqwestTransport::new()?);

    let tickers = client
        .spot()
        .get_spot_tickers(GetSpotTickers::new().currency_pair(pair))
        .await?
        .data;
    let ticker = tickers.first().ok_or("Gate returned no ticker")?;

    println!("{}: last {}", ticker.currency_pair, ticker.last);
    if let (Some(bid), Some(ask)) = (ticker.highest_bid, ticker.lowest_ask) {
        println!("best bid {bid}, best ask {ask}");
    }
    Ok(())
}
```

## Read the balances of the spot account

Reads the balances of the spot account.

Needs: an HMAC key that reads spot. File: `examples/spot_balance.rs`.

```rust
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
```

## Place a spot limit order

Places a spot limit order 10 percent below the last price, and says what is known about it when the call fails. It places a real order with real money and leaves it open.

Needs: an HMAC key that trades spot. File: `examples/spot_limit_order.rs`.

```rust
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
```

## Cancel a spot order

Cancels one spot order by its id.

Needs: an HMAC key that trades spot. File: `examples/spot_cancel_order.rs`.

```rust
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
```

## Find out what happened to a spot order after a failed call

Finds out what happened to an order after a call that failed without a clear answer. It looks for the `text` of the order among the open orders and the finished ones.

Needs: an HMAC key that reads spot. File: `examples/spot_order_status.rs`.

```rust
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
```
