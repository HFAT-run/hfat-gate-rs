# hfat-gate

[![CI status](https://github.com/HFAT-run/hfat-gate-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/HFAT-run/hfat-gate-rs/actions/workflows/ci.yml) [![crates.io version](https://img.shields.io/crates/v/hfat-gate)](https://crates.io/crates/hfat-gate) [![docs.rs documentation](https://img.shields.io/docsrs/hfat-gate)](https://docs.rs/hfat-gate) [![dependency status](https://deps.rs/repo/github/HFAT-run/hfat-gate-rs/status.svg)](https://deps.rs/repo/github/HFAT-run/hfat-gate-rs) [![minimum Rust version 1.88](https://img.shields.io/badge/rustc-1.88%2B-blue)](https://github.com/HFAT-run/hfat-gate-rs#minimum-supported-rust-version) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success)](https://github.com/rust-secure-code/safety-dance/) [![licence MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](https://github.com/HFAT-run/hfat-gate-rs#licence)

Rust client for the Gate (Gate.io) REST API v4: typed spot and futures endpoints, Decimal amounts, HMAC-SHA512 signing, and errors that say whether an order may have executed.

`hfat-gate` is unofficial: it is not made, endorsed or approved by [Gate](https://www.gate.com). It covers 69 REST routes: the spot market, the futures market settled in USDT and in BTC, and the wallet, unified account, margin, account and rebate sections. Behind the feature `ws` it also reads the WebSocket of the spot market and of the futures market: 18 spot channels and 23 futures channels, public and private.

## Why this crate

- **A failed call says whether it took effect.** `Error::outcome` returns `NotSent`, `Rejected`, `Unknown` or `SucceededUnreadable`. So after a timeout your program knows that it must look for the order before it sends the order again.
- **Amounts are `Decimal`.** No price, size, fee or balance in the public types is an `f64`.
- **Every error label that Gate documents is a variant of `Label`.** A label that is newer than the crate stays readable as `Label::Unknown(text)`.
- **A retry is signed again.** A transport that retries gets a request with a fresh timestamp and a fresh signature for each attempt.
- **A missing order book message is reported.** A `ContinuityCheck` compares the sequence numbers of the WebSocket messages and says when the book you keep is no longer right.
- **No OpenSSL and no `unsafe`.** TLS is rustls, and the crate declares `#![forbid(unsafe_code)]`.
- **It is checked against Gate.** Every route is compared with Gate's API documentation, the public answers are decoded live, and each feature is tested alone. The section "How it is checked" gives the details. HFAT runs this crate in its own production trading system.

## When to choose it, and when not

Choose it when:

- you read market data, balances, orders or positions of Gate's spot or futures market over REST, or place orders there.
- you read Gate's WebSocket channels and keep the order book, the reconnect and the resubscribe in your own code.
- you must know what happened to an order after a timeout or a broken connection.
- you want to decide yourself how to retry, how to limit the rate and which HTTP client to use. All three belong in the `Transport` that you pass.

Choose something else when:

- you want a finished order book, a connection that reconnects by itself, or order entry over WebSocket. This crate has none of the three.
- you want one API for many exchanges. `ccxt` is the better choice there.
- you call only the spot market and want the JSON text of an answer, to parse it yourself. `gateio-rs` returns the text, and it is faster there, as the section Speed shows.
- you need a route that is not listed under Endpoints, for example a withdrawal, a transfer, the change of an open order, a batch of orders, options or delivery futures.

## Install

```sh
cargo add hfat-gate
cargo add tokio --features macros,rt-multi-thread
```

The examples in this README use `tokio` for the runtime.

TLS comes from one of two features. Both build `ReqwestTransport` on `reqwest` 0.13 with rustls:

- `reqwest` (default) uses the `aws-lc-rs` provider. It compiles C code when you build.
- `reqwest-no-provider` uses no provider, so your program installs one before it calls `ReqwestTransport::new`. That call panics when none is installed, even when your dependency graph compiles in a provider.

```rust
fn install_the_tls_provider() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("a TLS provider is already installed");
}
```

## Quick start

A public endpoint needs no key. This program prints the last price of a pair:

```rust,no_run
use hfat_gate::GateClient;
use hfat_gate::hfat_core::ReqwestTransport;
use hfat_gate::spot::GetSpotTickers;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = GateClient::new(ReqwestTransport::new()?);
    let tickers = client
        .spot()
        .get_spot_tickers(GetSpotTickers::new().currency_pair("BTC_USDT"))
        .await?
        .data;
    for ticker in tickers {
        println!("{}: {}", ticker.currency_pair, ticker.last);
    }
    Ok(())
}
```

A signed request needs credentials built with `Credentials::hmac_sha512`, because Gate signs with HMAC and SHA-512. The client reads its clock each time it signs, and Gate refuses a signed request whose timestamp is more than 60 seconds away from its own clock. So this program keeps a handle to the clock and reads Gate's server time before the first signed call:

```rust,no_run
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
    let synced = client.spot().sync_clock(&clock).await?;
    println!("offset to Gate: {} microseconds", synced.offset_microseconds);

    let accounts = client.spot().list_spot_accounts(ListSpotAccounts::new()).await?;
    for account in accounts.data {
        println!("{}: {}", account.currency, account.available);
    }
    Ok(())
}
```

Call `sync_clock` again from time to time. A clock that has drifted draws the label `REQUEST_EXPIRED`, which is `Label::RequestExpired`.

## Examples

[`examples/`](https://github.com/HFAT-run/hfat-gate-rs/tree/main/examples) holds one complete program for each common task. Each file says at its top what it does. Run one with `cargo run --example <name>`, `futures_limit_order` with `--features futures` too, and `futures_book_stream` with `--features futures,ws,hfat-core/ws-tungstenite` too. A program that signs a request reads the API key from the text file `gate_api_key.txt` and the secret from the text file `gate_api_secret.txt`, both in the current directory.

| Example | What it does | Needs |
|---|---|---|
| `futures_book_stream` | Follows the order book of a USDT futures contract over the WebSocket, prints each change, and connects again after a lost connection or a missing message. | nothing |
| `futures_limit_order` | Places a limit buy of a USDT futures contract 2 percent below the mark price, in the smallest size, and says what is known about it when the call fails. It places a real order with real money and leaves it open. | an HMAC key that trades futures |
| `spot_price` | Reads the last price, the best bid and the best ask of a spot pair. | nothing |
| `spot_balance` | Reads the balances of the spot account. | an HMAC key that reads spot |
| `spot_limit_order` | Places a spot limit order 10 percent below the last price, and says what is known about it when the call fails. It places a real order with real money and leaves it open. | an HMAC key that trades spot |
| `spot_cancel_order` | Cancels one spot order by its id. | an HMAC key that trades spot |
| `spot_order_status` | Finds out what happened to an order after a call that failed without a clear answer. It looks for the `text` of the order among the open orders and the finished ones. | an HMAC key that reads spot |

The checks of this repository compile every example and run none of them.

## WebSocket

The feature `ws` adds the WebSocket of the spot market beside the feature `spot`, and the one of the futures market, `usdt` and `btc`, beside `futures`. It is not a default feature. The layer has two parts:

- **The protocol**, in this crate: `spot::ws::SpotWebSocket` and `futures::ws::FuturesWebSocket` build the handshake and the requests, and read each message into a typed event. They own no socket, so a program with a socket of its own uses them alone.
- **The connection**, in `hfat-core`: `hfat_core::ws::Connection` sends the requests through a socket and returns the events. The feature `ws-tungstenite` of `hfat-core` holds a connector on `tokio-tungstenite` and `rustls`, and you can write your own.

```sh
cargo add hfat-gate --features futures,ws
cargo add hfat-core --features ws-tungstenite
cargo add tokio --features macros,rt-multi-thread,time
```

Gate closes a quiet connection, although it publishes no timeout. On 2026-12-24 both WebSocket hosts closed a connection about 61 seconds after the last message, with no close frame and no ping frame before it. A connection that received pushes stayed open. So a program sends a ping, with `Connection::ping`, when its connection has been quiet for some time under 60 seconds. `Protocol::idle_limit` returns the 60 seconds.

This program follows the order book of `BTC_USDT`, says when a message is missing and then connects again. It needs no key:

```rust,no_run
use std::time::Duration;

use hfat_gate::futures::Settle;
use hfat_gate::futures::ws::{Data, FuturesWebSocket, ObuLevel, Subscription};
use hfat_gate::hfat_core::ws::{
    Connection, Continuity, ContinuityCheck, Event, TungsteniteConnector,
};
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let connector = TungsteniteConnector::new()?;
    let gate = FuturesWebSocket::new(Settle::Usdt);
    loop {
        if let Err(error) = follow(&connector, gate.clone()).await {
            eprintln!("{error}");
        }
        // Nothing connects again by itself. The next connection starts the book over.
        sleep(Duration::from_secs(1)).await;
    }
}

async fn follow(
    connector: &TungsteniteConnector,
    gate: FuturesWebSocket,
) -> Result<(), Box<dyn std::error::Error>> {
    let limit = Duration::from_secs(10);
    let mut connection = timeout(limit, Connection::open(connector, gate)).await??;
    let book = Subscription::obu(["BTC_USDT"], ObuLevel::Level50);
    connection.subscribe(&[book]).await?;

    let mut check = ContinuityCheck::new();
    let mut is_ping_unanswered = false;
    loop {
        // `next` also answers the ping frames of Gate, so call it all the time.
        let Ok(event) = timeout(limit, connection.next()).await else {
            if is_ping_unanswered {
                return Err("no answer to a ping".into());
            }
            // Gate closes a connection that stays quiet.
            connection.ping().await?;
            is_ping_unanswered = true;
            continue;
        };
        is_ping_unanswered = false;
        match event? {
            Event::Data(Data::Obu(push)) => match check.check(push.result.sequence_link()) {
                Continuity::Snapshot => println!("whole book, id {}", push.result.last_update_id),
                Continuity::Chained => println!("change, id {}", push.result.last_update_id),
                other => return Err(format!("the book is lost: {other:?}").into()),
            },
            Event::Refused(refusal) => return Err(format!("refused: {refusal:?}").into()),
            _ => {}
        }
    }
}
```

The example `futures_book_stream` does the same, prints each level and waits longer after each failed attempt.

A private channel needs the API key on the protocol value. Gate has no login for the connection, so the crate signs each private subscription. A futures channel also takes the id of the account, which `Account::get_account_detail` returns (feature `account`), except `position_adl_rank`. Share the `SyncedClock` that `sync_clock` of the REST client keeps, because the signature covers the time of the request. The elements of a list push stand alone, and one that cannot be read is an `Err` at its place:

```rust
use std::sync::Arc;

use hfat_gate::futures::Settle;
use hfat_gate::futures::ws::{Data, Event, FuturesWebSocket, Subscription};
use hfat_gate::hfat_core::{Credentials, SyncedClock};

fn order_channel(
    api_key: String,
    secret: String,
    clock: Arc<SyncedClock>,
    user_id: u64,
) -> (FuturesWebSocket, Subscription) {
    let gate = FuturesWebSocket::new(Settle::Usdt)
        .with_credentials(Credentials::hmac_sha512(api_key, secret))
        .with_clock(clock);
    (gate, Subscription::orders(user_id, "!all"))
}

fn print_orders(event: Event) {
    if let Event::Data(Data::Orders(push)) = event {
        for order in push.result.iter() {
            match order {
                Ok(order) => println!("{order:?}"),
                Err(element) => eprintln!("{element}"),
            }
        }
    }
}
```

| Market | Public channels | Private channels |
|---|---|---|
| spot, 18 | `spot.order_book`, `spot.order_book_update`, `spot.book_ticker`, `spot.obu`, `spot.tickers`, `spot.trades`, `spot.trades_v2`, `spot.candlesticks` | `spot.orders`, `spot.orders_v2`, `spot.usertrades`, `spot.usertrades_v2`, `spot.balances`, `spot.margin_balances`, `spot.funding_balances`, `spot.cross_balances`, `spot.cross_loan`, `spot.priceorders` |
| futures, 23 | `futures.order_book`, `futures.order_book_update`, `futures.book_ticker`, `futures.obu`, `futures.rpi_order_book`, `futures.rpi_obu`, `futures.tickers`, `futures.trades`, `futures.candlesticks`, `futures.public_liquidates`, `futures.contract_info`, `futures.contract_stats`, `futures.adl_warning` | `futures.orders`, `futures.usertrades`, `futures.positions`, `futures.balances`, `futures.liquidates`, `futures.auto_deleverages`, `futures.position_closes`, `futures.reduce_risk_limits`, `futures.position_adl_rank`, `futures.orders_v2` |

The notices `spot.system` and `futures.system` need no subscription and arrive as `Event::Notice`. `Subscription::raw` subscribes to a channel that has no constructor, and its data arrives as `Event::Unknown`.

**What it checks.** Only a field that gives a message its meaning can fail it, such as what the message is about, its place in a sequence, a price or a size. Every other field is a `hfat_core::ws::Field`, which holds `Absent`, `Value` or `Unreadable` on its own. A message that cannot be read at all is `Event::Undecodable`, with the bytes that arrived.

**The order book.** `ContinuityCheck` holds no book. The channels `spot.obu`, `futures.obu` and `futures.rpi_obu` send a whole book first. The changes of `spot.order_book_update` and `futures.order_book_update` start from a book that you read over REST with its id: pass the id to `ContinuityCheck::anchor`, then check the messages, those that arrived before the REST answer included.

**Errors.** A connection fails with `hfat_core::ws::Error`, never with `hfat_gate::Error`. A refused request is `Event::Refused` and the connection stays open.

**What it does not do.**

- It keeps no order book. It gives the changes and the check.
- It does not connect again, subscribe again, send a ping of its own or time out. Your code does that, around `next`, and without a ping Gate closes a quiet connection.
- It places and cancels no order over WebSocket. Orders go over REST.
- The connector of `hfat-core` uses no proxy and offers no compression.
- Gate's `futures.autoorders` has no type.

The library under the connector writes the handshake and every message through the `log` crate at the level `trace`, and a private subscription holds the API key and a signature. A program that collects that level leaves out the target `tungstenite`.

## Comparison with other Rust clients of Gate

Measured on 2026-12-22, on the version in the header of each column. The cells of `hfat-gate` on crates.io, the last release and the downloads state its release day, 2026-12-24. The behaviour of the other crates was read from their source and not run, except for the figures under Speed. The other cells of `hfat-gate` were measured on 0.1.0, and its WebSocket row states 0.2.0. The row on packages counts the crate and every package that it pulls in on Linux, with the default features, and with only the feature `gate` for `ccxt`: `cargo tree -p <crate> --target x86_64-unknown-linux-gnu --prefix none` in a crate that depends on it, with the marker `(*)` removed, then `sort -u | wc -l`. The row on advisories is the result of `cargo deny check advisories` in the same crate. That command also reports RUSTSEC-2026-0620 (`curve25519-dalek`) for `gateio-rs` and `ccxt`. The table leaves it out, because it affects only builds with the AVX-512 backend.

`hfat-gate` loses on downloads. `ccxt` covers more REST routes, and `gateio-rs` pulls in fewer packages and is faster on the spot market.

| | `hfat-gate` 0.1.0 | `gateio-rs` 0.1.0 | `ccxt` 4.5.98, feature `gate` | `wickra-exchange` 0.2.3 |
|---|---|---|---|---|
| On crates.io | yes | yes | yes | yes |
| Last release | 2026-12-24 | 2025-07-25 | 2026-12-17 | 2026-11-27 |
| Downloads, total / 90 days | new | 478 / 6 | 6,140 / 5,722 | 20,051 / 12,789 |
| Gate REST routes | 69, typed: spot 21, futures 39 (`usdt` and `btc`), account-wide 8, server time | spot only, through 32 request builders, untyped | 395 untyped wrappers returning `Value`, plus the unified typed methods | 25 routes of spot and USDT futures, behind one unified trait |
| Prices and quantities in answers | `Decimal` | `String` | `f64` in the typed layer | `Decimal` |
| Futures decimal sizes (`X-Gate-Size-Decimal`) | on every request | no futures | on futures | not found in the source |
| Gate error label | `Label`, 158 variants, plus `Unknown(text)` | lost on the default sync client | text in the message of a `ccxt` error class | text in `Error::Exchange`, except 10 labels mapped to a shared variant without the label |
| Says whether a failed request may have taken effect | yes, `Error::outcome` | no | no | no, `Error::is_retryable` only |
| New signature on each retry | yes | no retry | no retry by default, and `maxRetriesOnFailure` signs each attempt again | no, up to 3 retries of an HTTP 429 or 418 and of a timed-out `GET` resend the signed request |
| Server clock | `sync_clock`, signed offset | an unsigned manual delta | off by default | `Gate::sync_time`, run by the user, signed offset |
| Default timeout / rate limit | 10 s / none | `ureq` defaults / none | 10 s / limiter on | 10 s / none |
| WebSocket | yes, spot and futures, from 0.2.0; no order entry | no | yes, in `ccxt-pro` | yes, spot and USDT futures |
| OpenSSL in `cargo tree`, all targets | no | no by default, yes with `enable-hyper` | no | no |
| Packages in `cargo tree` (Linux) | 121 | 76 | 174 | 159 |
| `cargo deny check advisories` | no advisory | `dotenv` unmaintained (RUSTSEC-2021-0141) | `rsa` RUSTSEC-2023-0071, `crypto-bigint` RUSTSEC-2026-0387, `chrono` unmaintained (RUSTSEC-2026-0543) | no advisory |
| Declared minimum Rust | 1.88 | none | none | 1.87 |
| Section for AI coding assistants | yes | no | no | no |

`ccxt` is the better choice for a program that talks to several exchanges, and `wickra-exchange` is a unified library for several exchanges, which is another category.

### Speed

The time of one call in microseconds, from the call to the value that the caller gets: the median, with the quartiles in brackets.

| Case | `hfat-gate` 0.1.0 | `gateio-rs` 0.1.0 | `ccxt` 4.5.98 |
|---|---|---|---|
| Read all USDT futures tickers (1,036 tickers, 512 KB) | 3,716 (3,039 to 6,475) | no futures | 42,079 (36,819 to 59,325) |
| Read a spot order book (100 levels a side, 4 KB) | 102 (100 to 104) | 46 (44 to 48), and 97 (94 to 100) with a parse into `serde_json::Value` | 302 (291 to 316) |
| Place a spot limit order: build, sign, send, read the answer | 75 (70 to 76) | 67 (64 to 68) | 355 (335 to 411) |
| What the caller gets | structs with `Decimal` and enums | the JSON text | structs with `f64` |

- **Futures tickers:** `hfat-gate` is faster than `ccxt`, by 6 to 13 times from run to run.
- **Spot order book:** `gateio-rs` is the fastest, because it returns the text and decodes nothing. With a parse into an untyped `serde_json::Value` it takes about as long as `hfat-gate` takes to return typed levels. `ccxt` takes about 3 times as long as `hfat-gate`.
- **Limit order:** `gateio-rs` is the fastest. `hfat-gate` takes 4 to 14 percent longer from run to run. `ccxt` takes about 5 times as long as `hfat-gate`.

Measured on 2026-12-22 on an AMD Ryzen 7 5800X with Linux and Rust 1.100, in a release build with fat LTO. An HTTP server on the same machine stands in for the network. It answers with recorded answers of Gate, and with a constructed one for the order. So the figures hold the work of the client and a local connection without TLS, and not the way to Gate. Each client used its default HTTP client over an open connection, one call at a time, and the rate limiter of `ccxt` was off. The table comes from 24 rounds in four runs, and each round ran every client. Four later runs gave the same order, and the ranges from run to run cover all eight. Other builds ran on the machine, so read the order of the clients and not the absolute times. `wickra-exchange` was not measured. The programs and the recorded answers are in [`benchmarks/`](https://github.com/HFAT-run/hfat-gate-rs/tree/main/benchmarks), and `python3 benchmarks/run.py` runs them.

## How it is checked

- **The routes.** A check compares every route with Gate's API documentation: the method, the path, the request parameters and the answer fields. A difference that stays needs a written reason. Another check compares the variants of `Label` with Gate's list of labels, row for row. Both run on the maintainers' side before a change is merged, and are not in this repository.
- **The public answers.** `tests/public_canary.rs` calls every endpoint that needs no key on the live API, and fails on an answer with a key that the crate does not model. You can run it: `cargo test --all-features --test public_canary -- --ignored --nocapture`.
- **The signed answers.** Every signed route has a test with a stored answer. It is a recorded answer, Gate's own printed example, or an answer built from Gate's field tables.
- **The WebSocket.** A check compares the channels of both markets with Gate's documentation, on the maintainers' side. Tests decode recorded public messages and the example messages of Gate's pages, the private ones from the examples only. A live test subscribes to every public channel: `cargo test --all-features --features hfat-core/ws-tungstenite --test public_canary_ws -- --ignored --nocapture`.
- **The signature.** The tests compare the signature with values that a separate HMAC implementation computed, because Gate prints no example of a signature.
- **The features.** The tests run with every feature, with the default ones, and with each section alone.
- **The examples.** On 2026-12-22 `spot_balance`, `spot_limit_order`, `spot_order_status` and `spot_cancel_order` ran once against the live API with a real account, and the balance, the order, its status and its cancellation were correct.

## What you get

- **Every attempt signs again.** A client gives the transport a closure that builds and signs the request. A transport that retries calls the closure again on each attempt, so a retry carries a fresh timestamp and a fresh signature. The default transport sends each request once and never retries.
- **A failed call says whether it took effect.** `Error::outcome` returns `NotSent`, `Rejected`, `Unknown` or `SucceededUnreadable`. Whether to send again stays your decision.
- **Amounts are `Decimal`.** Prices and quantities are `rust_decimal::Decimal`.
- **A new value from the exchange does not break your program.** An enum keeps a token it does not know as text, and an unknown key in an answer is ignored.
- **No OpenSSL.** TLS is rustls. The dependency tree of every feature, on every target, holds neither `openssl-sys` nor `native-tls`.
- **No `unsafe` code.** `hfat-gate` declares `#![forbid(unsafe_code)]`.
- **Keys are cleared from memory.** The API key and the HMAC secret are `secrecy` types, and every key type is cleared when it is dropped. The stack space used for signing is overwritten after each signature, as far as the compiler allows. Keys and secrets below states the limits.
- **No trading policy.** The crates do not retry, limit their rate, switch hosts or rewrite what you built. Those belong in the `Transport` you pass. A request that breaks a length limit that the exchange documents is refused before it is sent, with `Error::Limit`.

## Markets and features

The crate uses Gate's own words. Field names, enum values, error labels and methods keep the names of Gate's documentation, in Rust casing, so a name that you find there is the name in the code. It is written on [`hfat-core`](https://github.com/HFAT-run/hfat-core-rs) and re-exports it as `hfat_gate::hfat_core`. A later version can add an endpoint that the tables below do not list.

Each section of Gate's documentation is a feature, and each builds without the others. `GateClient::new` and `GateClient::builder` make a client, and a section is a view of it.

| Feature | Default | Section | View |
|---|---|---|---|
| `spot` | yes | spot market | `GateClient::spot` |
| `futures` | no | futures market, settled in `usdt` or `btc` | `GateClient::futures` |
| `wallet` | no | wallet | `GateClient::wallet` |
| `unified` | no | unified account | `GateClient::unified` |
| `margin` | no | margin | `GateClient::margin` |
| `account` | no | account | `GateClient::account` |
| `rebate` | no | rebate | `GateClient::rebate` |

Four more groups of features:

- WebSocket: `ws`, not a default. It adds the protocol of each market whose feature is on, as under WebSocket.
- Key type: `hmac` (default). Gate accepts one kind of API key, an HMAC key that signs with SHA-512, so a key made with `Credentials::hmac_sha256` is refused with a `SignError` before anything is sent.
- TLS: `reqwest` (default) and `reqwest-no-provider`, as described under Install.
- `deny-unknown-fields` makes every answer type fail on a key that it does not model, and a WebSocket message on a value that is not of the documented type. It is meant for tests. A program that reads real answers must not enable it, because an answer with a key that the crate does not model would then fail.

```sh
cargo add hfat-gate --features futures,wallet
```

Gate has two host groups. The spot market and the account-wide sections use the first, and the futures market uses the second. The builder changes them with `spot_base_url` and `futures_base_url`. Both default to `https://api.gateio.ws`.

**Decimal sizes.** The client sends the header `X-Gate-Size-Decimal: 1` on every request, to every route of every section, and no setting turns it off. Gate does not require the header. Gate states that it makes the futures market write sizes as decimal numbers, and without it a futures size is a whole number. So a futures size, such as the `size` and `left` of an order, is a `Decimal` in this crate and can hold a fraction of a contract. Gate's documentation states no effect of the header on the spot market.

## Endpoints

The column Key says what a request needs: nothing, the API key header only, or an API key and a signature.

`sync_clock` of every view reads `GET /api/v4/spot/time`, which needs no key.

The three fill reads have a second method that also returns the JSON text of each fill exactly as Gate sent it, for a program that keeps Gate's own record of each fill: `list_spot_my_trades_with_raw`, `get_futures_my_trades_with_raw` and `get_my_trades_with_time_range_with_raw`. Each element is an `hfat_core::WithRaw`, whose `value` is the decoded fill and whose `raw` is the bytes of the fill in the body. The methods without the suffix keep no text.

### Spot, feature `spot`

| Method | Path | Key |
|---|---|---|
| GET | `/api/v4/spot/currency_pairs` | none |
| GET | `/api/v4/spot/currency_pairs/{currency_pair}` | none |
| GET | `/api/v4/spot/order_book` | none |
| GET | `/api/v4/spot/currencies` | none |
| GET | `/api/v4/spot/currencies/{currency}` | none |
| GET | `/api/v4/spot/trades` | none |
| GET | `/api/v4/spot/candlesticks` | none |
| GET | `/api/v4/spot/tickers` | none |
| GET | `/api/v4/spot/accounts` | signed |
| GET | `/api/v4/spot/orders/{order_id}` | signed |
| GET | `/api/v4/spot/open_orders` | signed |
| GET | `/api/v4/spot/orders` | signed |
| GET | `/api/v4/spot/my_trades` | signed |
| POST | `/api/v4/spot/orders` | signed |
| DELETE | `/api/v4/spot/orders/{order_id}` | signed |
| DELETE | `/api/v4/spot/orders` | signed |
| POST | `/api/v4/spot/price_orders` | signed |
| GET | `/api/v4/spot/price_orders` | signed |
| DELETE | `/api/v4/spot/price_orders` | signed |
| GET | `/api/v4/spot/price_orders/{order_id}` | signed |
| DELETE | `/api/v4/spot/price_orders/{order_id}` | signed |

A price-triggered order is a trigger and the order that Gate places when the trigger fires. `CreateSpotPriceTriggeredOrder::new` takes the currency pair, a `CreateSpotPriceTrigger` (the price and the rule `>=` or `<=`) and a `CreateSpotPricePutOrder`, whose constructors `limit`, `market` and `raw` take every parameter that Gate requires on the order to place. The account and the time in force of that order have value sets of their own, `PriceOrderAccount` (`normal`, `margin`, `unified`) and `PriceOrderTimeInForce` (`gtc`, `ioc`). The routes answer `SpotPriceTriggeredOrder`, and creation answers its id. The id of a price-triggered order is a `u64`, and the id of a spot order is text, so the two cannot be mixed up.

### Futures, feature `futures`

The view fills `{settle}` with its settlement currency, `usdt` or `btc`.

| Method | Path | Key |
|---|---|---|
| GET | `/api/v4/futures/{settle}/contracts` | none |
| GET | `/api/v4/futures/{settle}/contracts/{contract}` | none |
| GET | `/api/v4/futures/{settle}/order_book` | none |
| GET | `/api/v4/futures/{settle}/trades` | none |
| GET | `/api/v4/futures/{settle}/tickers` | none |
| GET | `/api/v4/futures/{settle}/candlesticks` | none |
| GET | `/api/v4/futures/{settle}/funding_rate` | none |
| GET | `/api/v4/futures/{settle}/adl_risk_states` | none |
| GET | `/api/v4/futures/{settle}/accounts` | signed |
| GET | `/api/v4/futures/{settle}/positions` | signed |
| GET | `/api/v4/futures/{settle}/positions/{contract}` | signed |
| GET | `/api/v4/futures/{settle}/orders/{order_id}` | signed |
| GET | `/api/v4/futures/{settle}/orders` | signed |
| GET | `/api/v4/futures/{settle}/orders_timerange` | signed |
| GET | `/api/v4/futures/{settle}/my_trades` | signed |
| GET | `/api/v4/futures/{settle}/my_trades_timerange` | signed |
| GET | `/api/v4/futures/{settle}/fee` | signed |
| GET | `/api/v4/futures/{settle}/position_close` | signed |
| GET | `/api/v4/futures/{settle}/account_book` | signed |
| POST | `/api/v4/futures/{settle}/orders` | signed |
| DELETE | `/api/v4/futures/{settle}/orders/{order_id}` | signed |
| DELETE | `/api/v4/futures/{settle}/orders` | signed |
| POST | `/api/v4/futures/{settle}/positions/{contract}/set_leverage` | signed |
| GET | `/api/v4/futures/{settle}/get_leverage/{contract}` | signed |
| POST | `/api/v4/futures/{settle}/set_position_mode` | signed |
| POST | `/api/v4/futures/{settle}/positions/cross_mode` | signed |
| POST | `/api/v4/futures/{settle}/dual_comp/positions/cross_mode` | signed |
| POST | `/api/v4/futures/{settle}/price_orders` | signed |
| GET | `/api/v4/futures/{settle}/price_orders` | signed |
| DELETE | `/api/v4/futures/{settle}/price_orders` | signed |
| GET | `/api/v4/futures/{settle}/price_orders/{order_id}` | signed |
| DELETE | `/api/v4/futures/{settle}/price_orders/{order_id}` | signed |
| POST | `/api/v4/futures/{settle}/autoorder/v1/trail/create` | signed |
| POST | `/api/v4/futures/{settle}/autoorder/v1/trail/stop` | signed |
| GET | `/api/v4/futures/{settle}/autoorder/v1/trail/list` | signed |
| GET | `/api/v4/futures/{settle}/autoorder/v1/trail/detail` | signed |
| POST | `/api/v4/futures/{settle}/autoorder/v1/trail/stop_all` | signed |
| POST | `/api/v4/futures/{settle}/autoorder/v1/trail/update` | signed |
| GET | `/api/v4/futures/{settle}/autoorder/v1/trail/change_log` | signed |

`get_futures_position` returns `ContractPosition`: one position for an account in one-way mode, and the array of the long and the short position for an account in hedge mode, as Gate sends them. `set_leverage_for_mode` returns `ContractPosition` too, because Gate answered a leverage write on an account in hedge mode with an array of the two positions (sourced 2026-09-01).

Gate switches the margin mode of a contract on two routes. `switch_position_margin_mode` serves an account in one-way mode and answers one `Position`. `switch_position_margin_mode_hedge` serves an account in hedge mode and answers an array of positions. The mode token of that body is in capitals (`CrossMode`), and `set_leverage_for_mode` and a position write the mode in lowercase (`PositionMarginMode`). `set_position_holding_mode` answers the futures account. Gate states that all positions of the settlement currency must have no holdings and no pending orders before the mode changes.

`get_futures_order`, `list_futures_orders`, `create_futures_order`, `cancel_futures_order` and `cancel_all_futures_orders` return `FuturesOrder`, and `get_orders_with_time_range` returns `FuturesOrderTimerange`, because Gate answers that route with a model of its own. An order id is a `u64`. `size` and `left` are signed decimals, and the filled size is `|size - left|`. `finish_as` is `None` while the order is open.

Gate's futures order has no side: a positive `size` buys and a negative one sells. `CreateFuturesOrder` takes an `OrderSide` and a `Quantity` of contracts, which cannot be negative, and sends the signed `size`. Its constructors are `limit`, `market` (`price` `0` with `tif` `ioc`) and the full closes `close`, `close_long` and `close_short`, which send `size` `0`.

A futures price-triggered order is a trigger and the order that Gate places when the trigger fires. `CreateFuturesPriceTriggeredOrder::new` takes the contract, a `CreateFuturesPriceTrigger` (the price and the rule, `PriceTriggerRule`, which Gate writes as the integer `1` or `2`) and a `CreateFuturesInitialOrder`. Its constructors are `limit`, `market` and the full closes `close`, `close_long` and `close_short`, as for `CreateFuturesOrder`. They take an `OrderSide` and a `Quantity` and send the signed size in `amount`, which Gate documents for a decimal size, and the full closes send `size` `0`. Only `limit` takes a time in force, because Gate states that a market order supports only `ioc`. The trigger takes `PriceTriggerStrategyType` and `PriceTriggerPriceType` (the latest trade, mark or index price) as integers too. `order_type` takes `CreatePriceOrderType`, which leaves out the two kinds that Gate marks read-only. The routes answer `FuturesPriceTriggeredOrder`, creation included: Gate documents that creation answers only `id` and `id_string`, and it answered the whole order (sourced 2026-10-30), so the fields it leaves out are `None`. The id is a `u64`, also in the path of a get or a cancel.

A futures trail order is an order that Gate places when the price moves back by `price_offset` from its extremum after the activation price. `CreateFuturesTrailOrder::new` takes the contract, an `OrderSide`, a `Quantity` and a `CreateTrailOrderPriceType`, the reference price of the activation, which Gate marks as required. It sends the signed `amount` and `price_type`. Gate states that `position_related` `true` requires `reduce_only` `true`, so the client refuses a request with `position_related(true)` and without `reduce_only(true)` as `Error::Unsupported` and sends nothing. `StopFuturesTrailOrder` names the order by its id or by its `text`. `StopAllFuturesTrailOrders::new()` stops every trail order of the settlement currency, and its setters narrow that to one contract or one position side. `UpdateFuturesTrailOrder::new` takes the id, and each setter changes one value. Gate types `is_gte_str` of the update as a string, so `is_gte_str(bool)` sends `"true"` or `"false"`. `get_futures_trail_order_change_log` lists the creation and the changes of one order. Gate states no unit for `price_offset` and for the `start_at` and `end_at` of `ListFuturesTrailOrders`. `price_offset` is sent as the text you pass, and the times are sent in whole seconds. These routes answer with an envelope, `{"code": ..., "message": ..., "data": ..., "timestamp": ...}`, where `code` `0` is the success, and Gate answers a refusal with HTTP 200 and another `code`. The answer types (`CreateTrailOrderResponse`, `TrailOrderDetailResponse` for detail, stop and update, `TrailOrderListAnswer` for list and stop-all, `TrailOrderChangeLogAnswer`) hold the whole envelope, and the order is a `TrailOrder`. Gate's document shows the answers of stop, list, stop-all, update and change log without the envelope. The recorded answers of stop and list carried it (sourced 2026-10-30), and the client expects it on stop-all, update and change log too, whose answers are not recorded. A bare answer there is `Error::Decode` with `acceptance_stated` `false`.

`get_futures_fees` returns a map from the name of each contract to its `FuturesFee`, as Gate sends it. `list_futures_account_book` returns `FuturesAccountBook` records. Gate's text states no limit on their time range, and Gate refused a `from` older than 180 days and a range wider than 30 days with the label `INVALID_PARAM_VALUE` (sourced 2026-10-07). The client sends such a range and returns the refusal as an error.

### Wallet, feature `wallet`

| Method | Path | Key |
|---|---|---|
| GET | `/api/v4/wallet/fee` | signed |
| GET | `/api/v4/wallet/total_balance` | signed |

### Unified account, feature `unified`

| Method | Path | Key |
|---|---|---|
| GET | `/api/v4/unified/accounts` | signed |
| GET | `/api/v4/unified/unified_mode` | signed |

### Margin, feature `margin`

| Method | Path | Key |
|---|---|---|
| GET | `/api/v4/margin/user/account` | signed |

### Account, feature `account`

| Method | Path | Key |
|---|---|---|
| GET | `/api/v4/account/detail` | signed |
| GET | `/api/v4/account/main_keys` | signed |

`AccountDetail` prints its `ip_whitelist` as `<redacted>` in `Debug`, and the field holds the addresses as Gate sent them. `AccountKeyInfo`, the answer of `main_keys`, prints its `key` and its `ip_whitelist` as `<redacted>` in the same way. Gate documents the answer of `main_keys` as one object and as an array, and its `key` as an object and as a masked string. The crate reads both forms of each.

### Rebate, feature `rebate`

| Method | Path | Key |
|---|---|---|
| GET | `/api/v4/rebate/user/info` | signed |

`get_rebate_user_info` returns `RebateUserInfoAnswer`, because Gate documents the answer both as one object and as an array of objects. The variant follows the shape of the answer, and `items` reads either form.

## Errors and rate limits

Every call returns `Result<Response<T>, Error>`. A refusal from Gate is `Error::Api`, whose `ApiError` is one of Gate's two refusal bodies:

- `ApiError::Label`: the body `{"label": ..., "message": ...}` of API v4. The label is a variant of `Label`, and every label that Gate documents has a variant, named as Gate names it. A label that the enum does not name stays readable as `Label::Unknown(text)`.
- `ApiError::Code`: the envelope of a trail order route with a `code` other than `0`. The code is an `ErrorCode`. Gate gives no code a meaning, so its outcome is unknown, and the hint says to read the order before you send again.

`ApiError::label` returns the label of the first body, and `ApiError::message` the message that Gate sent in either body, when it sent one.

Gate states a refusal in the body of the answer, so the body decides, whatever the HTTP status is. `Error::outcome` follows the label or the code, never the status.

```rust
use hfat_gate::hfat_core::Outcome;
use hfat_gate::{Error, Label};

fn clock_has_drifted(error: &Error) -> bool {
    matches!(error, hfat_gate::hfat_core::Error::Api { error, .. } if error.label() == Some(&Label::RequestExpired))
}

fn safe_to_send_again(error: &Error) -> bool {
    error.outcome() == Outcome::NotSent
}
```

The headers with the rate-limit counters of Gate (`X-Gate-RateLimit-Requests-Remain`, `X-Gate-RateLimit-Limit` and `X-Gate-RateLimit-Reset-Timestamp`) are parsed on a successful answer and on an `Error::Api`. `Response::rate_limits` holds them, and `Error::Api` carries them in its `rate_limits` field. An `Error::Http` keeps the headers of the answer unparsed in its `headers` field, and an `Error::Decode` keeps no headers. The client only reads these numbers. A limiter that slows your calls down is a `Transport` concern.

## Order attribution

Gate runs an API broker programme. A broker that Gate approves can apply for a Channel ID and, in the words of Gate's [broker page](https://www.gate.com/broker), "earn rebates from transactions of existing Gate users". The broker's Channel ID travels in the request header `X-Gate-Channel-Id`, and the order still travels under your own API key. The crate supports this, and a client sends a Channel ID on order creation until you turn it off.

- **The cost to you:** none that Gate states. Gate calls the payment a commission rebate, and its pages name no change to your fee or to your order when the order carries the header.
- **Set your own:** `GateClientBuilder::channel_id` with a `ChannelId`. The crate checks the format itself: 1 to 19 characters, each a lowercase letter `a` to `z` or a digit `0` to `9`. `ChannelId::new` refuses any other text before a client exists, and it never changes the text, so an upper-case letter is refused and not lowered.
- **Turn it off:** `GateClientBuilder::without_channel_id`. The client then sends no `X-Gate-Channel-Id` header on any route. `GateClient::channel_id` returns the Channel ID that a client sends.
- **Which routes:** the two routes that create an order, the spot `POST /api/v4/spot/orders` (`Spot::create_spot_order`) and the futures `POST /api/v4/futures/{settle}/orders` (`Futures::create_futures_order`). No other route carries the header, the price-triggered orders, the trail orders, every cancel and every read included.
- **The signature:** Gate's signed text has no header line, so the header is outside the signature.
- **Reading it back:** no spot answer shows the Channel ID. A futures order answer, from `Futures::create_futures_order` and from the order reads, carries the key `biz_info`, which `FuturesOrder::biz_info` holds as text. Gate documents no meaning for it. A live answer of the futures create on 2026-11-09, for an order sent with a Channel ID, showed `ch:<Channel ID>,` followed by more text in it. Treat that as an observation and not as a contract. No answer says whether an order earned a rebate. Gate reports the rebate to the broker, on the broker's own account.
- **A refusal:** Gate documents no answer to a missing or unknown Channel ID, so the crate has no fallback for one.

```rust,no_run
use hfat_gate::hfat_core::ReqwestTransport;
use hfat_gate::{ChannelId, GateClient};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let with_your_id = GateClient::builder(ReqwestTransport::new()?)
        .channel_id(ChannelId::new("yourchannelid")?)
        .build();
    let without_attribution = GateClient::builder(ReqwestTransport::new()?)
        .without_channel_id()
        .build();
    println!("{:?}", with_your_id.channel_id().map(ChannelId::as_str));
    println!("{:?}", without_attribution.channel_id());
    Ok(())
}
```

## Transport

A client opens no connection. It describes a call and gives a `Transport` a closure that builds and signs the request. `hfat_gate::hfat_core::Transport` is the trait, and `ReqwestTransport` is the implementation that ships.

### Write your own

A transport is where retries, rate limiting and host switching belong. This one sends again once when the first attempt never connected. It calls the closure `build` on each attempt, so the second request carries a new timestamp and a new signature:

```rust
use hfat_gate::hfat_core::bytes::Bytes;
use hfat_gate::hfat_core::http;
use hfat_gate::hfat_core::{BuildRequest, Endpoint, Transport, TransportError};

struct RetryOnConnect<T>(T);

impl<I: Send + Sync, T: Transport<I>> Transport<I> for RetryOnConnect<T> {
    async fn send(
        &self,
        endpoint: &Endpoint<I>,
        build: &BuildRequest<'_>,
    ) -> Result<http::Response<Bytes>, TransportError> {
        match self.0.send(endpoint, build).await {
            Err(TransportError::Connect { .. }) => self.0.send(endpoint, build).await,
            other => other,
        }
    }
}
```

`TransportError::Connect` means that no connection was made, so nothing was sent. `TransportError::AfterSend` means that the request may have left, so the exchange may have executed it.

### The default transport

`ReqwestTransport::new()` uses the defaults of `reqwest`: its connection pool, its proxy settings from the environment and its root certificates. It sets two things differently from a plain `reqwest::Client`:

- **It follows no redirect.** A 3xx answer comes back to you as it is. When `reqwest` follows a 307 or 308, it sends the same request again to the new address without calling the closure that signs it, and a 301 or 302 turns a POST into a GET. When the host changes, `reqwest` removes only a short list of standard credential headers, such as `Authorization` and `Cookie`. A custom API-key header would reach the other host.
- **It sets a timeout of 10 seconds** (`ReqwestTransport::DEFAULT_TIMEOUT`). `reqwest` sets none, so without it a request waits for an answer without a limit. The timeout covers the whole request, from the start of the connection to the end of the answer. A request that times out after it was sent may have taken effect, and `Error::outcome` returns `Unknown` for it. The transport does not retry the request. Retries and rate limiting stay in your own `Transport`.

To set another timeout, or anything else about the HTTP client, build the client yourself and pass it to `ReqwestTransport::from_client`. The client must come from the same `reqwest` version as this crate (0.13). A client from `reqwest::Client::builder()` follows up to ten redirects, so keep the redirect policy off:

```rust
use std::time::Duration;

use hfat_gate::hfat_core::ReqwestTransport;
use reqwest::redirect::Policy;

fn transport_with_a_longer_timeout() -> Result<ReqwestTransport, reqwest::Error> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .redirect(Policy::none())
        .build()?;
    Ok(ReqwestTransport::from_client(client))
}
```

### Root certificates

The crate makes no decision about which certificate authorities to trust. `reqwest` takes its roots from the certificate store of the operating system. A machine without one, for example a minimal container image without CA certificates, has no root to trust. For that case, pass a client that trusts a bundled set of the Mozilla roots, here from the `webpki-root-certs` crate:

```rust
use hfat_gate::hfat_core::ReqwestTransport;

fn transport_with_bundled_roots() -> Result<ReqwestTransport, reqwest::Error> {
    let certificates = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .map(|der| reqwest::Certificate::from_der(der.as_ref()))
        .collect::<Result<Vec<_>, _>>()?;
    let client = reqwest::Client::builder()
        .tls_certs_only(certificates)
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    Ok(ReqwestTransport::from_client(client))
}
```

`tls_certs_only` replaces every other source of trust, so a proxy that adds its own root certificate is not trusted.

## Clock

A signed request carries a timestamp, and the exchange refuses one that is too far from its own clock. Signing reads a `Clock` each time it signs, so a retry carries a new time. `SyncedClock` is the clock that ships. It reads the local clock and adds an offset to the exchange's server time:

- The offset is zero until you call `sync`, so a new `SyncedClock` reads the local clock. A venue client has a method that reads the server time and applies the offset to a `SyncedClock` that you hand it.
- Nothing syncs by itself. Call the method again from time to time, because a local clock drifts.
- `SyncedClock` is `Sync`. Share one through an `Arc`: one handle goes to the client, and a task that keeps the offset current holds another.

If you run your own time synchronisation, implement `Clock`:

```rust
use std::time::{Duration, SystemTime};

use hfat_gate::hfat_core::Clock;

struct AheadOfTheLocalClock(Duration);

impl Clock for AheadOfTheLocalClock {
    fn now(&self) -> SystemTime {
        SystemTime::now() + self.0
    }
}
```

## Keys and secrets

`Credentials` holds the API key and the signing key of one account.

The feature `hmac` builds `Credentials::hmac_sha256` and `Credentials::hmac_sha512`. Gate accepts one kind of API key, an HMAC key that signs with SHA-512, so build the credentials with `Credentials::hmac_sha512`. A key made with `Credentials::hmac_sha256` is refused with a `SignError` before anything is sent. `hfat-gate` has no other key type.

What is protected, and what is not:

- **The API key and the HMAC secret** are `secrecy` types. Neither `Debug`, nor an error text, nor a log line of these crates can print them, and `secrecy` zeroes their memory when they are dropped.
- **The stack.** The signing libraries leave copies of a key on the stack. `Credentials::sign` runs the code that touches the key in functions that are never inlined, and then overwrites part of the stack below them. This works as far as the compiler allows, and nothing guarantees it.
- **The HTTP stack copies the API key.** Every request carries it in a header, and it passes through the transport and the HTTP and TLS libraries. This crate cannot clear their buffers.
- **A key read from an environment variable** stays in the environment of the process until it ends, and on Linux in `/proc/<pid>/environ`. Removing the variable does not erase it. Read the key from a file instead.
- **The limit:** the key is in process memory in plain form for as long as the credentials live. This crate does not encrypt it, lock it into memory or exclude it from core dumps. Nothing here protects against a reader of the live process, such as a debugger, a core dump or a swap file.
- **What was checked:** the clearing above was measured once on Linux x86-64, with a release build, by scanning the memory of the process for a fragment of the key. No test in this repository repeats the scan, and the stack overwrite is not checked on other systems.
- A request prints its API-key header as `Sensitive` in `Debug`.

## For AI coding assistants

Read this section before you write code with `hfat-gate`. Every line is true of the code in this repository.

Do:

- **Call `sync_clock` before the first signed call.** Keep the `SyncedClock` that you gave to the builder, call `sync_clock` of a view such as `client.spot()`, and call it again from time to time. A `SyncedClock` that was never synced reads the local clock, and Gate refuses a timestamp more than 60 seconds from its own clock with the label `REQUEST_EXPIRED`, which is `Label::RequestExpired`.
- **Read `Error::outcome()` before you send a request again.** `NotSent` means the request never left. `Rejected` means that Gate refused it and changed nothing, so change the request before you send it again. After `Unknown` or `SucceededUnreadable` the request can have taken effect at Gate, so read the state back before you send it again. The outcome follows the label or the code in the body, never the HTTP status. It is `Unknown` for a server-error label, for `DUPLICATE_REQUEST`, for `ORDER_EXISTS`, for `EXPIRED_ORDER`, for a label that the enum does not name and for every code of a trail order envelope.
- **Build the credentials with `Credentials::hmac_sha512`.** It is the only key type that Gate accepts.
- **Read the API key and the secret from files**, into buffers that you drop as soon as the client holds the keys, and not from environment variables.
- **Put retries, rate limiting and host switching in your own `Transport`.** The client does none of them. It signs again on every attempt, so a request that a transport sends again carries a fresh timestamp and signature. The signature covers the path, the query and the body exactly as the client wrote them into the request, so a transport that decodes the query and encodes it again, sorts it or rewrites the body makes the signature wrong.
- **Enable the feature of the section first.** Only `spot` is a default. The futures view needs the feature `futures` and a settlement currency: `client.futures(Settle::Usdt)` or `client.futures(Settle::Btc)`.
- **Build a spot order with `CreateSpotOrder::limit`, `CreateSpotOrder::market_buy` or `CreateSpotOrder::market_sell`.** The amount is a `Quantity` and the price a `Price`, so a swapped pair does not compile. Gate counts the amount of a market buy in the quote currency and the amount of a market sell in the base currency. A market order takes its `time_in_force` as an argument.
- **Build a futures order with `CreateFuturesOrder::limit`, `CreateFuturesOrder::market` or one of the full closes `close`, `close_long` and `close_short`.** Gate's futures order has no side, and a negative size sells. The constructors take an `OrderSide` and an unsigned `Quantity` and send the signed size, so never pass a negative number.
- **Set `text` on an order, and query the order by it after an `Unknown` or `SucceededUnreadable` outcome before you send the order again.** The text starts with `t-` and holds at most 28 bytes after it, and a longer text returns `Error::Limit` before anything is sent.
- **Give a point in time as a `Duration` since 1970-01-01 UTC.** The `from` and `to` of a request take a `Duration`, and the client sends whole seconds.
- **Read an order id as the type that its route gives it.** A spot order id is text, and a futures order id and the id of a price-triggered order are a `u64`.
- **Read the `ApiError` of a trail order route by its variant.** Gate answers a refused trail order with HTTP 200 and a `code` other than `0`. The client returns it as `ApiError::Code`, whose outcome is `Unknown`, so read the order before you send again.
- **Keep a fallback arm when you match a `Label`.** A label that this release does not name arrives as `Label::Unknown(text)`.
- **Know that the client sends `X-Gate-Size-Decimal: 1` on every request.** Section "Markets and features" says what it means for a futures size.
- **Call `Connection::next` all the time on a WebSocket, and `Connection::ping` when the connection stays quiet.** A ping frame of Gate is answered only while `next` runs. Gate closed a quiet connection after about 61 seconds (measured 2026-12-24).
- **Keep one `ContinuityCheck` for each order book of each connection.** After a gap or a new connection the book is wrong until a whole one arrives.

Do not:

- **Do not enable `deny-unknown-fields` in a program that reads real answers.** The feature makes an answer fail on a key that the crate does not model, and Gate can add keys. It is for tests.
- **Do not put the API key or the secret in source code, in an environment variable or in a log.**
- **Do not expect the client to retry, limit the rate or fix a request.** It sends each request once and changes nothing that you built.
- **Do not expect the WebSocket connection to reconnect, to subscribe again or to keep a book.** Your code does that.
- **Do not promise order entry over WebSocket, or an endpoint or a channel that the tables under Endpoints and WebSocket do not list.**

## Minimum supported Rust version

Rust 1.88. It is the `rust-version` of `hfat-gate`. Every crate of this family has the same floor, which is above the 1.85 of edition 2024 for two reasons. `hfat-gate` uses let chains, which are stable from 1.88. `ctutils` 0.4.4 and later fix RUSTSEC-2026-0385, a flaw that `digest` 0.11 brings into the signing path, and they need 1.87. The crate enables `missing_docs` and `clippy::pedantic`, and forbids `unsafe_code`.

## Changelog

The changes of each release are in [CHANGELOG.md](https://github.com/HFAT-run/hfat-gate-rs/blob/main/CHANGELOG.md).

## Licence

Licensed under either of [Apache License, Version 2.0](https://github.com/HFAT-run/hfat-gate-rs/blob/main/LICENSE-APACHE) or [MIT license](https://github.com/HFAT-run/hfat-gate-rs/blob/main/LICENSE-MIT), at your option.

## Disclaimer

These crates are unofficial. They are not made, endorsed or sponsored by any exchange, and an exchange name in them is a trademark of its owner, used only to say which exchange a crate talks to.

The software is provided as it is, without warranty of any kind. A crate that places orders places them with real money, and a defect, a change at the exchange or a misuse can lose money. The authors carry no liability for trading losses, lost funds, or orders that were rejected, duplicated or never sent. Start with small amounts, and read the code you depend on.
