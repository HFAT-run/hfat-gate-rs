//! The channels of the futures market.

use hfat_gate::futures::Settle;
use hfat_gate::futures::ws::{
    AdlWarning, BookTicker, CandlestickInterval, Channel, ContractInfo, ContractStatsInterval,
    Data, FuturesVocabulary, FuturesWebSocket, ObuLevel, ObuUpdate, OrderBook, OrderBookLimit,
    OrderBookUpdate, OrderBookUpdateFrequency, OrderBookUpdateLevel, Push, RpiOrderBookLimit,
    Subscription,
};
use hfat_gate::hfat_core::AuthKind;
use serde::de::IgnoredAny;

use super::{Content, Market, Report, Verdict, path_of_failure, recorded, report_of, run};

/// A contract that trades all the time, so that a silent channel is a failure.
const CONTRACT: &str = "BTC_USDT";

/// Every contract, in Gate's word. A liquidation or a risk warning of one contract is rare.
const ALL_CONTRACTS: &str = "!all";

struct Futures;

impl Market for Futures {
    type Channel = Channel;
    type Vocabulary = FuturesVocabulary;
    type Protocol = FuturesWebSocket;

    const RECORD_FILE: &'static str = "futures_public.jsonl";

    /// For an order book channel, its first three messages in a run of this canary, with the levels of a side
    /// after the third left out. For any other channel, recorded messages and the examples of the vendor's
    /// page. Together they carry every key that the crate reads for USDT-settled contracts.
    const RECORDED: &'static str = concat!(
        include_str!("../fixtures/futures/ws/book_pushes_microseconds_usdt__2026-12-23.jsonl"),
        include_str!("../fixtures/futures/ws/market_pushes_usdt__2026-12-23.jsonl"),
        include_str!("../fixtures/futures/ws/market_pushes_vendor_examples__2026-12-08.jsonl"),
    );

    fn protocol() -> FuturesWebSocket {
        FuturesWebSocket::new(Settle::Usdt).with_microsecond_time()
    }

    fn subscriptions() -> Vec<Subscription> {
        vec![
            Subscription::order_book(CONTRACT, OrderBookLimit::Limit20),
            Subscription::order_book_update(
                CONTRACT,
                OrderBookUpdateFrequency::Milliseconds100,
                Some(OrderBookUpdateLevel::Level100),
            ),
            Subscription::book_ticker([CONTRACT]),
            Subscription::obu([CONTRACT], ObuLevel::Level400),
            Subscription::rpi_order_book(CONTRACT, RpiOrderBookLimit::Limit20),
            Subscription::rpi_obu([CONTRACT], ObuLevel::Level400),
            Subscription::tickers([CONTRACT]),
            Subscription::trades([CONTRACT]),
            Subscription::candlesticks(CONTRACT, CandlestickInterval::Minutes1),
            Subscription::public_liquidates([ALL_CONTRACTS]),
            Subscription::contract_info([ALL_CONTRACTS]),
            Subscription::contract_stats(CONTRACT, ContractStatsInterval::Minutes1),
            Subscription::adl_warning([ALL_CONTRACTS]),
        ]
    }

    fn channel(subscription: &Subscription) -> &Channel {
        &subscription.topic().channel
    }

    fn auth(subscription: &Subscription) -> AuthKind {
        subscription.auth()
    }

    /// Whether Gate can send nothing for longer than the canary reads. Gate sends the statistics of a
    /// contract minutes apart, and the other three only when something happens.
    fn can_be_silent(channel: &Channel) -> bool {
        matches!(
            channel,
            Channel::PublicLiquidates
                | Channel::ContractInfo
                | Channel::ContractStats
                | Channel::AdlWarning
        )
    }

    /// - none: data of a channel that the canary does not subscribe to.
    fn content(data: &Data) -> Option<Content> {
        Some(match data {
            Data::OrderBook(push) => {
                Content::new(&Channel::OrderBook, Some(push.result.sequence_link()))
            }
            Data::OrderBookUpdate(push) => {
                Content::new(&Channel::OrderBookUpdate, Some(push.result.sequence_link()))
            }
            Data::BookTicker(_) => Content::new(&Channel::BookTicker, None),
            Data::Obu(push) => Content::new(&Channel::Obu, Some(push.result.sequence_link())),
            Data::RpiOrderBook(push) => {
                Content::new(&Channel::RpiOrderBook, Some(push.result.sequence_link()))
            }
            Data::RpiObu(push) => Content::new(&Channel::RpiObu, Some(push.result.sequence_link())),
            Data::Tickers(push) => Content::list(&Channel::Tickers, &push.result),
            Data::Trades(push) => Content::list(&Channel::Trades, &push.result),
            Data::Candlesticks(push) => Content::list(&Channel::Candlesticks, &push.result),
            Data::PublicLiquidates(push) => Content::list(&Channel::PublicLiquidates, &push.result),
            Data::ContractInfo(_) => Content::new(&Channel::ContractInfo, None),
            Data::ContractStats(push) => Content::list(&Channel::ContractStats, &push.result),
            Data::AdlWarning(_) => Content::new(&Channel::AdlWarning, None),
            _ => return None,
        })
    }

    fn locate(channel: &str, text: &str) -> Option<String> {
        match channel {
            "futures.order_book" | "futures.rpi_order_book" => {
                path_of_failure::<Push<OrderBook>>(text)
            }
            "futures.order_book_update" => path_of_failure::<Push<OrderBookUpdate>>(text),
            "futures.book_ticker" => path_of_failure::<Push<BookTicker>>(text),
            "futures.obu" | "futures.rpi_obu" => path_of_failure::<Push<ObuUpdate>>(text),
            "futures.contract_info" => path_of_failure::<Push<ContractInfo>>(text),
            "futures.adl_warning" => path_of_failure::<Push<AdlWarning>>(text),
            _ => path_of_failure::<Push<IgnoredAny>>(text),
        }
    }
}

#[tokio::test]
#[ignore = "calls Gate over the network"]
async fn every_public_futures_channel_decodes_strictly_and_misses_no_message() {
    run::<Futures>().await;
}

#[test]
fn a_changed_key_fails_its_channel_with_the_path_and_the_side_that_changed() {
    let cases = [
        (
            "futures.obu",
            "\"full\":",
            "\"extra\":1,\"full\":",
            "at result.extra: unknown field `extra`",
        ),
        (
            "futures.order_book",
            "{\"p\":",
            "{\"extra\":1,\"p\":",
            "at result.asks[0].extra: unknown field `extra`",
        ),
        (
            "futures.order_book_update",
            "\"l\":\"",
            "\"l\":\"x",
            "at result.l: x",
        ),
        (
            "futures.trades",
            "{\"id\":",
            "{\"extra\":1,\"id\":",
            "at extra: unknown field `extra`",
        ),
        (
            "futures.contract_info",
            "{\"tier\":1",
            "{\"tier\":\"x\"",
            "at result.risk_limit_tiers[0].tier: x",
        ),
    ];
    for (channel, old, new, expected) in cases {
        let line = recorded::<Futures>(channel)[0];
        let changed = line.replacen(old, new, 1);

        let mut report = report_of::<Futures>([changed.as_str()]);

        let tally = report.tally(channel).unwrap();
        assert_eq!(tally.undecodable, 1);
        let failure = tally.first_failure.clone().unwrap();
        assert!(failure.starts_with(expected), "{failure}");
        assert!(failure.ends_with("so Gate changed"), "{failure}");
    }
}

#[test]
fn a_silent_channel_fails_or_has_no_message_and_never_passes() {
    let mut report = Report::<Futures>::new();
    for tally in &mut report.tallies {
        tally.is_subscribed = true;
    }

    let verdicts: Vec<(&str, Verdict)> = report
        .tallies
        .iter()
        .map(|tally| (tally.channel.as_str(), tally.verdict()))
        .collect();

    let (silent, failed): (Vec<_>, Vec<_>) = verdicts
        .into_iter()
        .partition(|(_, verdict)| *verdict == Verdict::NoMessage);
    assert_eq!(
        silent
            .iter()
            .map(|(channel, _)| *channel)
            .collect::<Vec<_>>(),
        [
            "futures.public_liquidates",
            "futures.contract_info",
            "futures.contract_stats",
            "futures.adl_warning"
        ]
    );
    assert!(
        failed
            .iter()
            .all(|(_, verdict)| *verdict == Verdict::Failed)
    );
}

#[test]
fn a_missing_message_is_one_break_of_its_channel() {
    for channel in ["futures.rpi_obu", "futures.order_book_update"] {
        let mut lines = recorded::<Futures>(channel);
        let mut whole = report_of::<Futures>(lines.clone());
        assert_eq!(whole.tally(channel).unwrap().first_failure, None);

        lines.remove(1);
        let mut report = report_of::<Futures>(lines);

        let tally = report.tally(channel).unwrap();
        assert_eq!(tally.breaks, 1);
        let failure = tally.first_failure.clone().unwrap();
        assert!(failure.starts_with("a message is missing"), "{failure}");
    }
}
