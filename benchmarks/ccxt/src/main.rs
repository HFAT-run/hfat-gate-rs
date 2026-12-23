//! Times three calls through the unified typed methods of `ccxt`.

use std::sync::Arc;

use bench_harness::{API_KEY, API_SECRET, LEVELS, Loopback, ORDER_ID, TICKERS, data, measure};
use ccxt::{Config, ExchangeRuntime, Gate, Params, Value};

/// The same value with the host of Gate replaced by the local server in every string.
fn redirect(value: &Value, base_url: &str) -> Value {
    match value {
        Value::Dict(entries) => Value::Dict(Arc::new(
            entries
                .iter()
                .map(|(key, entry)| (key.clone(), redirect(entry, base_url)))
                .collect(),
        )),
        Value::Str(text) => Value::from(text.replace("https://api.gateio.ws", base_url)),
        other => other.clone(),
    }
}

/// A client without the limiter, whose waits would hide the time of the library.
fn new_client(base_url: &str) -> Gate {
    let mut gate = Gate::new(
        Config::new()
            .api_key(API_KEY)
            .secret(API_SECRET)
            .enable_rate_limit(false),
    );
    let Value::Dict(urls) = redirect(&Value::Dict(gate.urls.clone()), base_url) else {
        unreachable!("a dictionary stays a dictionary")
    };
    gate.urls = urls;
    gate
}

async fn tickers(gate: &mut Gate) -> usize {
    let answer = gate
        .fetch_tickers(None, Params::new().with_str("type", "swap"))
        .await
        .expect("the recorded answer decodes");
    std::hint::black_box(answer).len()
}

async fn book(gate: &mut Gate) -> usize {
    let answer = gate
        .fetch_order_book("BTC/USDT", Some(100), Params::none())
        .await
        .expect("the recorded answer decodes");
    std::hint::black_box(answer).asks.len()
}

async fn order(gate: &mut Gate) -> Option<String> {
    let answer = gate
        .create_order(
            "BTC/USDT",
            "limit",
            "buy",
            0.001,
            Some(60000.0),
            Params::new()
                .with_str("text", "t-my-order-001")
                .with_str("timeInForce", "GTC"),
        )
        .await
        .expect("the answer decodes");
    std::hint::black_box(answer).id
}

fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the runtime starts");
    let server = Loopback::start(vec![
        ("/api/v4/futures/usdt/tickers", data("futures_tickers.json")),
        ("/api/v4/spot/order_book", data("spot_order_book.json")),
        ("/api/v4/spot/orders", data("spot_order.json")),
        (
            "/api/v4/spot/currency_pairs",
            data("spot_currency_pairs.json"),
        ),
        ("/api/v4/spot/currencies", data("spot_currencies.json")),
        (
            "/api/v4/margin/currency_pairs",
            data("margin_currency_pairs.json"),
        ),
        (
            "/api/v4/futures/usdt/contracts",
            data("futures_usdt_contracts.json"),
        ),
        (
            "/api/v4/futures/btc/contracts",
            data("futures_btc_contracts.json"),
        ),
        (
            "/api/v4/delivery/usdt/contracts",
            data("delivery_usdt_contracts.json"),
        ),
        (
            "/api/v4/options/underlyings",
            data("options_underlyings.json"),
        ),
        ("/api/v4/options/contracts", b"[]".to_vec()),
        ("/api/v4/account/detail", data("account_detail.json")),
    ]);
    let mut gate = new_client(&server.base_url);
    if let Err(error) = runtime.block_on(gate.load_markets(false, ())) {
        panic!("the markets do not load: {error}");
    }
    assert_eq!(runtime.block_on(tickers(&mut gate)), TICKERS);
    assert_eq!(runtime.block_on(book(&mut gate)), LEVELS);
    assert_eq!(
        runtime.block_on(order(&mut gate)).as_deref(),
        Some(ORDER_ID)
    );
    if server.printed_the_check() {
        return;
    }
    let name = "ccxt";
    measure(name, "futures_tickers", || {
        runtime.block_on(tickers(&mut gate));
    });
    measure(name, "spot_order_book", || {
        runtime.block_on(book(&mut gate));
    });
    measure(name, "spot_order", || {
        runtime.block_on(order(&mut gate));
    });
}
