//! The data of the order book channels, from recorded messages and from the vendor's examples.

use hfat_core::ws::{Field, Message};
use rust_decimal::Decimal;

use super::{Data, Event, decode};
use crate::futures::ws::{ObuLevelChange, OrderBookLevel, Push, PushEvent};

pub(super) fn event(text: &str) -> Event {
    decode(&Message::text(text))
}

pub(super) fn data(text: &str) -> Data {
    match event(text) {
        Event::Data(data) => data,
        other => panic!("{other:?} is not data: {text}"),
    }
}

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

/// `-` for a side that Gate left out, `0` for an empty one, and else the number of levels, the
/// first one and the sums of the prices and of the sizes.
fn side(levels: Option<Vec<(Decimal, Decimal)>>) -> String {
    let Some(levels) = levels else {
        return "-".to_owned();
    };
    let Some((price, size)) = levels.first() else {
        return "0".to_owned();
    };
    let prices: Decimal = levels.iter().map(|level| level.0).sum();
    let sizes: Decimal = levels.iter().map(|level| level.1).sum();
    format!(
        "{} {}x{} {}x{}",
        levels.len(),
        price.normalize(),
        size.normalize(),
        prices.normalize(),
        sizes.normalize()
    )
}

fn or_dash<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "-".to_owned(), |value| value.to_string())
}

fn head<T>(push: &Push<T>, generated: &Field<u64>) -> String {
    format!(
        "{} {} {} t={}",
        push.time.value().unwrap(),
        push.time_ms.value().unwrap(),
        push.event.value().unwrap(),
        generated.value().unwrap()
    )
}

/// The line of a push in the files `*.expected.txt`.
fn line(data: Data) -> String {
    match data {
        Data::Obu(push) => {
            let head = head(&push, &push.result.t);
            let book = push.result;
            let levels = |side: Vec<_>| {
                side.into_iter()
                    .map(|level: ObuLevelChange| (level.price, level.amount))
                    .collect()
            };
            format!(
                "Obu {head} {} full={} {}..{} b={} a={}",
                book.s,
                or_dash(book.full),
                or_dash(book.first_update_id),
                book.last_update_id,
                side(book.b.map(levels)),
                side(book.a.map(levels))
            )
        }
        Data::OrderBookUpdate(push) => {
            let head = head(&push, &push.result.t);
            let book = push.result;
            format!(
                "OrderBookUpdate {head} {} l={} full={} {}..{} b={} a={}",
                book.s,
                book.l.value().unwrap(),
                or_dash(book.full),
                or_dash(book.first_update_id),
                book.last_update_id,
                side(book.b.map(object_levels)),
                side(book.a.map(object_levels))
            )
        }
        Data::OrderBook(push) => {
            let head = head(&push, &push.result.t);
            let book = push.result;
            format!(
                "OrderBook {head} {} l={} id={} b={} a={}",
                book.contract,
                book.l.value().unwrap(),
                book.id,
                side(book.bids.map(object_levels)),
                side(book.asks.map(object_levels))
            )
        }
        Data::BookTicker(push) => {
            let head = head(&push, &push.result.t);
            let ticker = push.result;
            format!(
                "BookTicker {head} {} u={} b={}x{} a={}x{}",
                ticker.s,
                ticker.u,
                or_dash(ticker.best_bid_price),
                ticker.best_bid_size,
                or_dash(ticker.best_ask_price),
                ticker.best_ask_size
            )
        }
        other => panic!("no recorded message is {other:?}"),
    }
}

fn object_levels(side: Vec<OrderBookLevel>) -> Vec<(Decimal, Decimal)> {
    side.into_iter().map(|level| (level.p, level.s)).collect()
}

/// Every push of the four channels in two captures of live connections for each settlement currency,
/// made without the header `X-Gate-Size-Decimal` (sourced 2026-08-11 and 2026-09-23). A Python
/// script read the same messages and wrote the expected lines.
#[test]
fn every_recorded_push_decodes_to_the_values_that_a_separate_reader_found() {
    let captures = [
        (
            include_str!(
                "../../../../tests/fixtures/futures/ws/book_pushes_usdt__2026-08-11.jsonl"
            ),
            include_str!(
                "../../../../tests/fixtures/futures/ws/book_pushes_usdt__2026-08-11.expected.txt"
            ),
        ),
        (
            include_str!(
                "../../../../tests/fixtures/futures/ws/book_pushes_usdt__2026-09-23.jsonl"
            ),
            include_str!(
                "../../../../tests/fixtures/futures/ws/book_pushes_usdt__2026-09-23.expected.txt"
            ),
        ),
        (
            include_str!("../../../../tests/fixtures/futures/ws/book_pushes_btc__2026-08-11.jsonl"),
            include_str!(
                "../../../../tests/fixtures/futures/ws/book_pushes_btc__2026-08-11.expected.txt"
            ),
        ),
        (
            include_str!("../../../../tests/fixtures/futures/ws/book_pushes_btc__2026-09-23.jsonl"),
            include_str!(
                "../../../../tests/fixtures/futures/ws/book_pushes_btc__2026-09-23.expected.txt"
            ),
        ),
    ];
    for (messages, expected) in captures {
        let lines: Vec<String> = messages.lines().map(|text| line(data(text))).collect();
        assert_eq!(lines, expected.lines().collect::<Vec<_>>());
    }
}

/// The vendor's example with microsecond time, which names no event and leaves the asks out.
#[test]
fn an_rpi_change_without_asks_and_without_an_event_keeps_both_facts() {
    let data = data(
        r#"{"channel":"futures.rpi_obu","result":{"t":1743673027017,"t_us":1743673027017000,"s":"rpi_ob.BTC_USDT.400","U":79072179674,"u":79072179694,"b":[["83702.2","62"],["83702.1","0"]]},"time_ms":1743673027020,"time_us":1743673027020456}"#,
    );

    let Data::RpiObu(push) = data else {
        panic!("{data:?} is not of the RPI channel");
    };
    assert_eq!(push.event, Field::Absent);
    assert_eq!(push.time_us, Field::Value(1_743_673_027_020_456));
    let change = push.result;
    assert_eq!(change.t_us, Field::Value(1_743_673_027_017_000));
    assert_eq!(change.a, None);
    let bids = change.b.unwrap();
    assert_eq!(bids[0].amount, decimal("62"));
    assert_eq!(bids[1].price, decimal("83702.1"));
    assert_eq!(bids[1].amount, Decimal::ZERO);
}

/// The vendor's example, whose sizes are the decimal text of a connection with
/// `X-Gate-Size-Decimal: 1`.
#[test]
fn an_rpi_book_reads_sizes_with_a_fraction() {
    let data = data(
        r#"{"channel":"futures.rpi_order_book","event":"all","time":1541500161,"time_ms":1541500161123,"result":{"t":1541500161123,"contract":"BTC_USDT","id":93973511,"asks":[{"p":"97.1","s":"2245.5"}],"bids":[{"p":"96.9","s":"3100.2"}],"l":"20"}}"#,
    );

    let Data::RpiOrderBook(push) = data else {
        panic!("{data:?} is not of the RPI channel");
    };
    assert_eq!(push.event, Field::Value(PushEvent::All));
    assert_eq!(push.result.asks.unwrap()[0].s, decimal("2245.5"));
    assert_eq!(push.result.bids.unwrap()[0].s, decimal("3100.2"));
}

/// Constructed. No recorded message lacks a side.
#[test]
fn a_whole_book_without_a_side_keeps_the_other_one() {
    let sides = [
        (r#","asks":[]"#, Some(1), None),
        (r#""bids":[{"p":"1.5","s":"2"}],"#, None, Some(0)),
    ];
    for (side, bids, asks) in sides {
        let Data::OrderBook(push) = data(&with(BOOK, side, "")) else {
            panic!("a book without {side} is no book");
        };
        let book = push.result;
        assert_eq!(book.bids.map(|levels| levels.len()), bids);
        assert_eq!(book.asks.map(|levels| levels.len()), asks);
    }
}

/// Constructed from the vendor's text: "If a is empty string, it means empty asks", and the size is
/// 0 then.
#[test]
fn a_ticker_of_a_book_without_asks_has_no_ask_price() {
    let data = data(
        r#"{"channel":"futures.book_ticker","event":"update","result":{"t":1615366379123,"u":"2517661076","s":"BTC_USDT","b":"54696.6","B":"37000.5","a":"","A":"0"}}"#,
    );

    let Data::BookTicker(push) = data else {
        panic!("{data:?} is not a ticker");
    };
    assert_eq!(push.result.u, 2_517_661_076);
    assert_eq!(push.result.best_bid_price, Some(decimal("54696.6")));
    assert_eq!(push.result.best_bid_size, decimal("37000.5"));
    assert_eq!(push.result.best_ask_price, None);
    assert_eq!(push.result.best_ask_size, Decimal::ZERO);
}

const OBU: &str = r#"{"time":1,"channel":"futures.obu","event":"update","result":{"t":1,"full":true,"s":"ob.X.50","U":4,"u":5,"b":[["1.5","2"]],"a":[]}}"#;
const UPDATE: &str = r#"{"time":1,"channel":"futures.order_book_update","event":"update","result":{"t":1,"s":"X","U":4,"u":5,"b":[{"p":"1.5","s":"2"}],"a":[],"l":"20"}}"#;
const BOOK: &str = r#"{"time":1,"channel":"futures.order_book","event":"all","result":{"t":1,"contract":"X","id":5,"bids":[{"p":"1.5","s":"2"}],"asks":[],"l":"20"}}"#;
const TICKER: &str = r#"{"time":1,"channel":"futures.book_ticker","event":"update","result":{"t":1,"s":"X","u":5,"b":"1.5","B":"2","a":"1.6","A":"3"}}"#;

/// Replaces one part of a message that decodes, so that only the new part can make it fail.
pub(super) fn with(message: &str, part: &str, replacement: &str) -> String {
    data(message);
    assert_eq!(message.matches(part).count(), 1, "{part} in {message}");
    message.replace(part, replacement)
}

#[test]
fn a_wrong_identity_sequence_price_or_size_fails_the_message() {
    let cases = [
        (OBU, r#""s":"ob.X.50""#, r#""s":7"#),
        (OBU, r#""s":"ob.X.50","#, ""),
        (OBU, r#""full":true"#, r#""full":"true""#),
        (OBU, r#""U":4"#, r#""U":"x""#),
        (OBU, r#""u":5"#, r#""u":5.5"#),
        (OBU, r#""u":5,"#, ""),
        (OBU, r#"["1.5","2"]"#, r#"["","2"]"#),
        (OBU, r#"["1.5","2"]"#, r#"["1.5","x"]"#),
        (OBU, r#"["1.5","2"]"#, r#"["1.5"]"#),
        (UPDATE, r#""s":"X""#, r#""s":7"#),
        (UPDATE, r#""U":4"#, r#""U":4,"full":1"#),
        (UPDATE, r#""U":4"#, r#""U":-4"#),
        (UPDATE, r#""u":5"#, r#""u":null"#),
        (UPDATE, r#""p":"1.5""#, r#""p":null"#),
        (UPDATE, r#","s":"2""#, ""),
        (BOOK, r#""contract":"X","#, ""),
        (BOOK, r#""id":5"#, r#""id":"x""#),
        (TICKER, r#""s":"X","#, ""),
        (TICKER, r#""u":5"#, r#""u":"""#),
        (TICKER, r#""b":"1.5""#, r#""b":"x""#),
        (TICKER, r#""b":"1.5","#, ""),
        (TICKER, r#""A":"3""#, r#""A":"""#),
        (TICKER, r#""a":"1.6","#, ""),
    ];
    for (message, part, replacement) in cases {
        let text = with(message, part, replacement);
        let event = event(&text);
        assert!(
            matches!(event, Event::Undecodable(_)),
            "{event:?} from {text}"
        );
    }
}

/// The strict build fails these messages on purpose.
#[cfg(not(feature = "deny-unknown-fields"))]
#[test]
fn any_other_wrong_value_costs_only_itself() {
    let cases = [
        (OBU, r#""result":{"t":1"#, r#""result":{"t":[1]"#),
        (OBU, r#""time":1"#, r#""time":"soon""#),
        (OBU, r#""event":"update""#, r#""event":{"kind":1}"#),
        (OBU, r#""u":5"#, r#""u":5,"t_us":true"#),
        (UPDATE, r#""result":{"t":1"#, r#""result":{"t":"x""#),
        (UPDATE, r#""l":"20""#, r#""l":"all""#),
        (BOOK, r#""result":{"t":1"#, r#""result":{"t":{}"#),
        (BOOK, r#""l":"20""#, r#""l":[20]"#),
        (TICKER, r#""result":{"t":1"#, r#""result":{"t":-1"#),
        (TICKER, r#""u":5"#, r#""u":5,"t_us":"x""#),
    ];
    for (message, part, replacement) in cases {
        data(&with(message, part, replacement));
    }
}
