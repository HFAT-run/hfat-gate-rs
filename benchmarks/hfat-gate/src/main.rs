//! Times three calls through `hfat-gate`.

use bench_harness::{API_KEY, API_SECRET, LEVELS, Loopback, ORDER_ID, TICKERS, data, measure};
use hfat_gate::GateClient;
use hfat_gate::futures::{GetFuturesTickers, Settle};
use hfat_gate::hfat_core::{Credentials, Price, Quantity, ReqwestTransport};
use hfat_gate::rust_decimal::Decimal;
use hfat_gate::spot::enums::{TimeInForce, TradeSide};
use hfat_gate::spot::{CreateSpotOrder, GetOrderBook};

type Client = GateClient<ReqwestTransport>;

async fn tickers(client: &Client) -> usize {
    let answer = client
        .futures(Settle::Usdt)
        .get_futures_tickers(GetFuturesTickers::new())
        .await
        .expect("the recorded answer decodes");
    std::hint::black_box(answer.data).len()
}

async fn book(client: &Client) -> usize {
    let answer = client
        .spot()
        .get_order_book(GetOrderBook::new("BTC_USDT").limit(100).with_id(true))
        .await
        .expect("the recorded answer decodes");
    std::hint::black_box(answer.data).asks.len()
}

async fn order(client: &Client) -> String {
    let answer = client
        .spot()
        .create_spot_order(
            CreateSpotOrder::limit(
                "BTC_USDT",
                TradeSide::Buy,
                Quantity::new(Decimal::new(1, 3)).expect("0.001 is positive"),
                Price::new(Decimal::new(60000, 0)),
            )
            .time_in_force(TimeInForce::Gtc)
            .text("t-my-order-001"),
        )
        .await
        .expect("the answer decodes");
    std::hint::black_box(answer.data).id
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
    ]);
    let client = GateClient::builder(ReqwestTransport::new().expect("reqwest builds"))
        .credentials(Credentials::hmac_sha512(
            API_KEY.to_owned(),
            API_SECRET.to_owned(),
        ))
        .spot_base_url(&server.base_url)
        .futures_base_url(&server.base_url)
        .build();
    assert_eq!(runtime.block_on(tickers(&client)), TICKERS);
    assert_eq!(runtime.block_on(book(&client)), LEVELS);
    assert_eq!(runtime.block_on(order(&client)), ORDER_ID);
    if server.printed_the_check() {
        return;
    }
    let name = "hfat-gate";
    measure(name, "futures_tickers", || {
        runtime.block_on(tickers(&client));
    });
    measure(name, "spot_order_book", || {
        runtime.block_on(book(&client));
    });
    measure(name, "spot_order", || {
        runtime.block_on(order(&client));
    });
}
