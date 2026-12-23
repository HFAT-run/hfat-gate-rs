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
