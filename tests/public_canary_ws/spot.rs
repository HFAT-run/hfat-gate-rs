//! The channels of the spot market.

use hfat_gate::hfat_core::AuthKind;
use hfat_gate::spot::ws::{
    BookTicker, Candlestick, CandlestickInterval, Channel, Data, ObuLevel, ObuUpdate, OrderBook,
    OrderBookDepth, OrderBookInterval, OrderBookUpdate, OrderBookUpdateFrequency, Push,
    SpotVocabulary, SpotWebSocket, Subscription, Ticker, Trade,
};

use super::{Content, Market, path_of_failure, run};

/// A currency pair that trades all the time, so that a silent channel is a failure.
const CURRENCY_PAIR: &str = "BTC_USDT";

pub(super) struct Spot;

impl Market for Spot {
    type Channel = Channel;
    type Vocabulary = SpotVocabulary;
    type Protocol = SpotWebSocket;

    const RECORD_FILE: &'static str = "spot_public.jsonl";

    /// Messages of a run of this canary, with the levels of a side after the third left out.
    const RECORDED: &'static str = concat!(
        include_str!("../fixtures/spot/ws/book_pushes_microseconds__2026-12-23.jsonl"),
        include_str!("../fixtures/spot/ws/market_pushes_microseconds__2026-12-23.jsonl"),
    );

    fn protocol() -> SpotWebSocket {
        SpotWebSocket::new().with_microsecond_time()
    }

    fn subscriptions() -> Vec<Subscription> {
        vec![
            Subscription::order_book(
                CURRENCY_PAIR,
                OrderBookDepth::Depth20,
                OrderBookInterval::Milliseconds1000,
            ),
            Subscription::order_book_update(
                CURRENCY_PAIR,
                OrderBookUpdateFrequency::Milliseconds100,
            ),
            Subscription::book_ticker([CURRENCY_PAIR]),
            Subscription::obu([CURRENCY_PAIR], ObuLevel::Level400),
            Subscription::tickers([CURRENCY_PAIR]),
            Subscription::trades([CURRENCY_PAIR]),
            Subscription::trades_v2([CURRENCY_PAIR]),
            Subscription::candlesticks(CURRENCY_PAIR, CandlestickInterval::Minutes1),
        ]
    }

    fn channel(subscription: &Subscription) -> &Channel {
        &subscription.topic().channel
    }

    fn auth(subscription: &Subscription) -> AuthKind {
        subscription.auth()
    }

    fn can_be_silent(_channel: &Channel) -> bool {
        false
    }

    fn content(data: &Data) -> Option<Content> {
        let (channel, link) = match data {
            Data::OrderBook(push) => (Channel::OrderBook, Some(push.result.sequence_link())),
            Data::OrderBookUpdate(push) => {
                (Channel::OrderBookUpdate, Some(push.result.sequence_link()))
            }
            Data::BookTicker(_) => (Channel::BookTicker, None),
            Data::Obu(push) => (Channel::Obu, Some(push.result.sequence_link())),
            Data::Tickers(_) => (Channel::Tickers, None),
            Data::Trades(_) => (Channel::Trades, None),
            Data::TradesV2(_) => (Channel::TradesV2, None),
            Data::Candlesticks(_) => (Channel::Candlesticks, None),
            _ => return None,
        };
        Some(Content::new(&channel, link))
    }

    fn locate(channel: &str, text: &str) -> Option<String> {
        match channel {
            "spot.order_book" => path_of_failure::<Push<OrderBook>>(text),
            "spot.order_book_update" => path_of_failure::<Push<OrderBookUpdate>>(text),
            "spot.book_ticker" => path_of_failure::<Push<BookTicker>>(text),
            "spot.obu" => path_of_failure::<Push<ObuUpdate>>(text),
            "spot.tickers" => path_of_failure::<Push<Ticker>>(text),
            "spot.trades" | "spot.trades_v2" => path_of_failure::<Push<Trade>>(text),
            "spot.candlesticks" => path_of_failure::<Push<Candlestick>>(text),
            _ => None,
        }
    }
}

#[tokio::test]
#[ignore = "calls Gate over the network"]
async fn every_public_spot_channel_decodes_strictly_and_misses_no_message() {
    run::<Spot>().await;
}
