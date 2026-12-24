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
