# hfat-gate examples

Each program below is a whole file of [`examples/`](https://github.com/HFAT-run/hfat-gate-rs/tree/main/examples). Run one with `cargo run --example <name>`. A file that needs features says so at its top.

## Follow a futures order book over the WebSocket

Follows the order book of a USDT futures contract over the WebSocket, prints each change, and connects again after a lost connection or a missing message.

Needs: nothing. File: `examples/futures_book_stream.rs`.

```rust
//! Follows the order book of a USDT futures contract over the WebSocket and prints each change. It
//! needs no API key.
//!
//! It checks that no change is missing. After a lost connection or a gap it connects again and
//! subscribes again, and the book starts over with a whole one. It holds no book: a program that
//! keeps one applies each level where this one prints it.
//!
//! Run it with
//! `cargo run --example futures_book_stream --features futures,ws,hfat-core/ws-tungstenite`, or name
//! another contract after `--`, for example `-- ETH_USDT`. It runs until you stop it.

use std::time::Duration;

use hfat_gate::futures::Settle;
use hfat_gate::futures::ws::{
    Data, FuturesWebSocket, ObuLevel, ObuLevelChange, ObuUpdate, Subscription,
};
use hfat_gate::hfat_core::ws::{
    Connection, Continuity, ContinuityCheck, Event, TungsteniteConnector,
};
use tokio::time::{sleep, timeout};

/// The connector has no timeout of its own.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// After this time without a message the program sends a ping. After the same time again it gives
/// the connection up, because a dead connection can look like a quiet one for a long time.
const QUIET: Duration = Duration::from_secs(10);
const FIRST_WAIT: Duration = Duration::from_secs(1);
const LONGEST_WAIT: Duration = Duration::from_secs(30);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "BTC_USDT".to_owned());
    let connector = TungsteniteConnector::new()?;
    let gate = FuturesWebSocket::new(Settle::Usdt);

    let mut wait = FIRST_WAIT;
    loop {
        let lost = follow(&connector, gate.clone(), &contract, &mut wait).await?;
        eprintln!("{lost}. Connecting again in {} s", wait.as_secs());
        sleep(wait).await;
        wait = (wait * 2).min(LONGEST_WAIT);
    }
}

/// Reads one connection until its book cannot be followed any more.
///
/// It returns why the connection is given up, and an error when Gate refuses the subscription,
/// because a new connection would be refused too.
async fn follow(
    connector: &TungsteniteConnector,
    gate: FuturesWebSocket,
    contract: &str,
    wait: &mut Duration,
) -> Result<String, String> {
    let mut connection = match timeout(CONNECT_TIMEOUT, Connection::open(connector, gate)).await {
        Ok(Ok(connection)) => connection,
        Ok(Err(error)) => return Ok(error.to_string()),
        Err(_) => return Ok("no connection in time".to_owned()),
    };
    let book = Subscription::obu([contract], ObuLevel::Level50);
    if let Err(error) = connection.subscribe(&[book]).await {
        return Ok(error.to_string());
    }

    let mut check = ContinuityCheck::new();
    let mut is_ping_unanswered = false;
    loop {
        let Ok(event) = timeout(QUIET, connection.next()).await else {
            if is_ping_unanswered {
                return Ok("no answer to a ping".to_owned());
            }
            if let Err(error) = connection.ping().await {
                return Ok(error.to_string());
            }
            is_ping_unanswered = true;
            continue;
        };
        is_ping_unanswered = false;

        match event {
            Ok(Event::Data(Data::Obu(push))) => {
                let update = push.result;
                match check.check(update.sequence_link()) {
                    Continuity::Snapshot => {
                        *wait = FIRST_WAIT;
                        print_update("whole book", &update);
                    }
                    Continuity::Chained => print_update("change", &update),
                    other => return Ok(format!("the book cannot be followed: {other:?}")),
                }
            }
            Ok(Event::Refused(refusal)) => {
                return Err(format!(
                    "Gate refused the subscription: {:?}",
                    refusal.message.value()
                ));
            }
            Ok(Event::Subscribed(_)) => println!("subscribed to {contract}"),
            Ok(Event::Pong) => {}
            Ok(other) => println!("{other:?}"),
            Err(error) => return Ok(error.to_string()),
        }
    }
}

/// Prints the levels of one message. In a change, a size of zero removes the price.
fn print_update(kind: &str, update: &ObuUpdate) {
    println!("{kind}, id {}", update.last_update_id);
    print_side("bid", update.b.as_deref());
    print_side("ask", update.a.as_deref());
}

/// Prints one side. A side that Gate left out of a change is as it was.
fn print_side(side: &str, levels: Option<&[ObuLevelChange]>) {
    for level in levels.into_iter().flatten() {
        if level.amount.is_zero() {
            println!("  {side} {} removed", level.price);
        } else {
            println!("  {side} {} size {}", level.price, level.amount);
        }
    }
}
```

## Place a futures limit order

Places a limit buy of a USDT futures contract 2 percent below the mark price, in the smallest size, and says what is known about it when the call fails. It places a real order with real money and leaves it open.

Needs: an HMAC key that trades futures. File: `examples/futures_limit_order.rs`.

```rust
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
```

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
