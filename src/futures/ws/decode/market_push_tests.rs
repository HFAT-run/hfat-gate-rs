//! The data of the channels that carry no order book, from recorded messages and from the vendor's
//! examples.

use hfat_core::ws::{Batch, Field, Undecodable, UndecodableElement};
use rust_decimal::Decimal;

use super::push_tests::{data, event, with};
use super::{Data, Event};
use crate::futures::enums::AdlRiskState;
use crate::futures::ws::{Push, TickerEventType, TickerPriceType};

/// A value as the files `*.expected.txt` write it, with `-` for a value that Gate did not send.
trait Show {
    fn show(&self) -> String;
}

macro_rules! show_as_text {
    ($($type:ty),*) => {
        $(impl Show for $type {
            fn show(&self) -> String {
                self.to_string()
            }
        })*
    };
}

show_as_text!(
    u64,
    bool,
    String,
    TickerPriceType,
    TickerEventType,
    AdlRiskState
);

impl Show for Decimal {
    fn show(&self) -> String {
        self.normalize().to_string()
    }
}

impl<T: Show> Show for Field<T> {
    fn show(&self) -> String {
        assert!(!self.is_unreadable());
        self.value().map_or_else(|| "-".to_owned(), Show::show)
    }
}

macro_rules! fields {
    ($indent:literal, $value:expr, $($field:ident)*) => {
        format!(
            "{}{}",
            $indent,
            [$(format!("{}={}", stringify!($field), $value.$field.show())),*].join(" ")
        )
    };
}

fn head<T>(push: &Push<T>) -> String {
    format!(
        "{} {} {} time_us={}",
        push.channel,
        push.event.value().unwrap(),
        push.time_ms.value().unwrap(),
        push.time_us.show()
    )
}

fn list<T>(push: Push<Batch<T>>, line: impl Fn(T) -> String) -> Vec<String> {
    let head = head(&push);
    let elements = push
        .result
        .into_iter()
        .map(|element| line(element.unwrap()));
    std::iter::once(head).chain(elements).collect()
}

/// The lines of a push in the files `*.expected.txt`.
fn lines(data: Data) -> Vec<String> {
    match data {
        Data::Tickers(push) => list(push, |ticker| {
            fields!("  ", ticker, contract last mark_price index_price funding_rate
                funding_rate_indicative funding_interval funding_offset funding_next_apply
                total_size volume_24h volume_24h_base volume_24h_quote volume_24h_settle
                volume_24h_btc volume_24h_usd volume_24_btc volume_24_usd low_24h high_24h
                change_percentage change_price change_from price_type quanto_base_rate event_type
                t t_us)
        }),
        Data::Trades(push) => list(push, |trade| {
            fields!("  ", trade, contract id size price is_internal create_time create_time_ms
                create_time_us)
        }),
        Data::Candlesticks(push) => list(
            push,
            |candlestick| fields!("  ", candlestick, n t o c h l v a w t_us),
        ),
        Data::PublicLiquidates(push) => list(
            push,
            |order| fields!("  ", order, contract price size time time_us),
        ),
        Data::ContractStats(push) => list(push, |stats| {
            fields!("  ", stats, contract time time_us mark_price lsr_taker lsr_account
                long_liq_size long_liq_amount long_liq_usd short_liq_size short_liq_amount
                short_liq_usd open_interest open_interest_usd top_lsr_account top_lsr_size)
        }),
        Data::ContractInfo(push) => {
            let info = &push.result;
            let mut lines = vec![
                head(&push),
                fields!("  ", info, contract quanto_multiplier order_price_round mark_price_round),
            ];
            lines.extend(info.risk_limit_tiers.iter().flatten().map(|tier| {
                fields!("    ", tier, tier risk_limit initial_rate maintenance_rate leverage_max
                    contract deduction)
            }));
            lines
        }
        Data::AdlWarning(push) => vec![
            head(&push),
            fields!("  ", push.result, contract state settle update_time),
        ],
        other => panic!("{other:?} is of an order book channel"),
    }
}

/// Messages of live connections with microsecond time (sourced 2026-12-23), two older tickers
/// (sourced 2026-08-11), and every example of the vendor's page. A Python script read the same
/// messages and wrote the expected lines.
#[test]
fn every_recorded_push_and_every_vendor_example_decodes_to_what_a_separate_reader_found() {
    macro_rules! capture {
        ($name:literal) => {
            (
                include_str!(concat!(
                    "../../../../tests/fixtures/futures/ws/",
                    $name,
                    ".jsonl"
                )),
                include_str!(concat!(
                    "../../../../tests/fixtures/futures/ws/",
                    $name,
                    ".expected.txt"
                )),
            )
        };
    }
    let captures = [
        capture!("market_pushes_usdt__2026-12-23"),
        capture!("market_pushes_btc__2026-12-23"),
        capture!("market_pushes_btc__2026-08-11"),
        capture!("market_pushes_vendor_examples__2026-12-08"),
    ];
    for (messages, expected) in captures {
        let found: Vec<String> = messages
            .lines()
            .flat_map(|text| lines(data(text)))
            .collect();
        assert_eq!(found, expected.lines().collect::<Vec<_>>());
    }
}

/// Constructed: the element `X` of each push is the one that a case changes, and `Y` stays.
const TICKERS: &str = r#"{"channel":"futures.tickers","event":"update","result":[{"contract":"X","last":"1.5","mark_price":"1.6","price_type":"last"},{"contract":"Y","last":"2"}]}"#;
const TRADES: &str = r#"{"channel":"futures.trades","event":"update","result":[{"contract":"X","id":7,"size":"-3","price":"1.5","create_time":9},{"contract":"Y","id":8,"size":"1","price":"2"}]}"#;
const CANDLESTICKS: &str = r#"{"channel":"futures.candlesticks","event":"update","result":[{"n":"1m_X","t":60,"o":"1.1","c":"1.2","h":"1.3","l":"1.0","v":"5","w":true},{"n":"1m_Y","t":120,"o":"1","c":"1","h":"1","l":"1"}]}"#;
const LIQUIDATES: &str = r#"{"channel":"futures.public_liquidates","event":"update","result":[{"contract":"X","price":"1.5","size":"-3","time":9},{"contract":"Y","price":"2","size":"1"}]}"#;
const STATS: &str = r#"{"channel":"futures.contract_stats","event":"update","result":[{"contract":"X","time":60,"lsr_taker":0.5},{"contract":"Y","time":60}]}"#;
const INFO: &str = r#"{"channel":"futures.contract_info","event":"all","result":{"contract":"X","quanto_multiplier":"0.1","risk_limit_tiers":[{"tier":1,"risk_limit":"5"}]}}"#;
const WARNING: &str = r#"{"channel":"futures.adl_warning","event":"all","result":{"contract":"X","settle":"usdt","state":"warning","update_time":9}}"#;

fn failures<T>(batch: Batch<T>) -> Vec<Option<UndecodableElement>> {
    batch.into_iter().map(Result::err).collect()
}

/// The failure of each element of a batch.
fn element_failures(data: Data) -> Vec<Option<UndecodableElement>> {
    match data {
        Data::Tickers(push) => failures(push.result),
        Data::Trades(push) => failures(push.result),
        Data::Candlesticks(push) => failures(push.result),
        Data::PublicLiquidates(push) => failures(push.result),
        Data::ContractStats(push) => failures(push.result),
        other => panic!("{other:?} is no batch"),
    }
}

#[test]
fn a_wrong_identity_price_or_size_fails_its_element_and_no_other() {
    let cases = [
        (TICKERS, r#""contract":"X","#, ""),
        (TICKERS, r#""last":"1.5""#, r#""last":"""#),
        (TRADES, r#""contract":"X""#, r#""contract":7"#),
        (TRADES, r#""id":7"#, r#""id":"x""#),
        (TRADES, r#""size":"-3""#, r#""size":"""#),
        (TRADES, r#""price":"1.5","#, ""),
        (CANDLESTICKS, r#""n":"1m_X","#, ""),
        (CANDLESTICKS, r#""t":60"#, r#""t":null"#),
        (CANDLESTICKS, r#""o":"1.1""#, r#""o":"""#),
        (CANDLESTICKS, r#""c":"1.2""#, r#""c":"x""#),
        (CANDLESTICKS, r#""h":"1.3","#, ""),
        (CANDLESTICKS, r#""l":"1.0","#, ""),
        (LIQUIDATES, r#""contract":"X","#, ""),
        (LIQUIDATES, r#""price":"1.5""#, r#""price":null"#),
        (LIQUIDATES, r#""size":"-3","#, ""),
        (STATS, r#""contract":"X","#, ""),
        (STATS, r#""contract":"X","time":60"#, r#""contract":"X""#),
    ];
    for (message, part, replacement) in cases {
        let text = with(message, part, replacement);
        let failures = element_failures(data(&text));
        let [Some(failure), None] = failures.as_slice() else {
            panic!("{failures:?} from {text}");
        };
        let raw = std::str::from_utf8(&failure.raw).unwrap();
        assert!(raw.starts_with('{') && text.contains(raw), "{raw}");
    }
}

#[test]
fn a_push_that_says_nothing_without_its_wrong_part_fails_as_a_whole() {
    let cases = [
        (INFO, r#""contract":"X","#, ""),
        (WARNING, r#""contract":"X","#, ""),
        (WARNING, r#""state":"warning","#, ""),
        (STATS, r#""result":["#, r#""result":7,"rest":["#),
    ];
    for (message, part, replacement) in cases {
        let text = with(message, part, replacement);
        let event = event(&text);
        assert!(
            matches!(
                &event,
                Event::Undecodable(Undecodable {
                    channel: Some(_),
                    ..
                })
            ),
            "{event:?} from {text}"
        );
    }
}

/// The strict build fails these messages on purpose.
#[cfg(not(feature = "deny-unknown-fields"))]
#[test]
fn any_other_wrong_value_costs_neither_its_element_nor_its_push() {
    let batches = [
        (TICKERS, r#""mark_price":"1.6""#, r#""mark_price":{}"#),
        (TICKERS, r#""price_type":"last""#, r#""price_type":[1]"#),
        (TRADES, r#""create_time":9"#, r#""create_time":"soon""#),
        (CANDLESTICKS, r#""v":"5""#, r#""v":"x""#),
        (CANDLESTICKS, r#""w":true"#, r#""w":"yes""#),
        (LIQUIDATES, r#""time":9"#, r#""time":-9"#),
        (STATS, r#""lsr_taker":0.5"#, r#""lsr_taker":[]"#),
    ];
    for (message, part, replacement) in batches {
        let text = with(message, part, replacement);
        let failures = element_failures(data(&text));
        assert!(
            failures.iter().all(Option::is_none),
            "{failures:?} from {text}"
        );
    }
    let objects = [
        (
            INFO,
            r#""quanto_multiplier":"0.1""#,
            r#""quanto_multiplier":[]"#,
        ),
        (INFO, r#""risk_limit":"5""#, r#""risk_limit":"high""#),
        (WARNING, r#""settle":"usdt""#, r#""settle":1"#),
        (WARNING, r#""update_time":9"#, r#""update_time":"now""#),
    ];
    for (message, part, replacement) in objects {
        data(&with(message, part, replacement));
    }
}
