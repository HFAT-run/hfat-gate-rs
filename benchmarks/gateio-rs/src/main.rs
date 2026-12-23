//! Times two calls through the default, synchronous client of `gateio-rs`, which covers no futures.

use bench_harness::{API_KEY, API_SECRET, Loopback, data, measure};
use gateio_rs::api::spot::{create_order, get_orderbook};
use gateio_rs::http::Credentials;
use gateio_rs::ureq::GateHttpClient;

fn book(client: &GateHttpClient) -> String {
    client
        .send(get_orderbook("BTC_USDT").limit(100).with_id(true))
        .expect("the server answers")
        .into_body_str()
        .expect("the answer is a success")
}

fn order(client: &GateHttpClient) -> String {
    client
        .send(
            create_order("BTC_USDT", "buy", "0.001")
                .order_type("limit")
                .price("60000")
                .time_in_force("gtc")
                .text("t-my-order-001"),
        )
        .expect("the server answers")
        .into_body_str()
        .expect("the answer is a success")
}

fn main() {
    let server = Loopback::start(vec![
        ("/api/v4/spot/order_book", data("spot_order_book.json")),
        ("/api/v4/spot/orders", data("spot_order.json")),
    ]);
    let client = GateHttpClient::with_url(&server.base_url)
        .credentials(Credentials::new(API_KEY, API_SECRET));
    assert_eq!(book(&client).into_bytes(), data("spot_order_book.json"));
    assert_eq!(order(&client).into_bytes(), data("spot_order.json"));
    if server.printed_the_check() {
        return;
    }
    let name = "gateio-rs";
    measure(name, "spot_order_book", || {
        std::hint::black_box(book(&client));
    });
    measure("gateio-rs + serde_json::Value", "spot_order_book", || {
        let value: serde_json::Value =
            serde_json::from_str(&book(&client)).expect("the answer is JSON");
        std::hint::black_box(value);
    });
    measure(name, "spot_order", || {
        std::hint::black_box(order(&client));
    });
}
