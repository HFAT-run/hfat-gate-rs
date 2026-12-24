//! The data of each channel, from recorded messages and from the examples of Gate.

use std::fmt::{Debug, Display};

use hfat_core::ws::{Field, Message, Undecodable};

use super::{Data, Event, decode};
use crate::spot::PriceLevel;
use crate::spot::ws::{Push, Ticker, Trade};

pub(super) fn event(text: &str) -> Event {
    decode(&Message::text(text))
}

pub(super) fn data(text: &str) -> Data {
    match event(text) {
        Event::Data(data) => data,
        other => panic!("{other:?} is not data: {text}"),
    }
}

/// The value as Gate wrote it, with `-` for a value that Gate did not send.
fn text<T: Display + Debug>(field: &Field<T>) -> String {
    assert!(!field.is_unreadable(), "{field:?}");
    or_dash(field.value())
}

fn or_dash<T: Display>(value: Option<T>) -> String {
    value.map_or_else(|| "-".to_owned(), |value| value.to_string())
}

fn side(levels: Option<&Vec<PriceLevel>>) -> String {
    let texts = |levels: &Vec<PriceLevel>| {
        let texts: Vec<String> = levels
            .iter()
            .map(|level| format!("{}x{}", level.price, level.amount))
            .collect();
        format!("[{}]", texts.join(" "))
    };
    or_dash(levels.map(texts))
}

fn head<T>(push: &Push<T>) -> String {
    format!(
        "{} {} {} {} {}",
        push.channel,
        text(&push.event),
        text(&push.time),
        text(&push.time_ms),
        text(&push.time_us)
    )
}

fn ticker_line(push: &Push<Ticker>) -> String {
    let ticker = &push.result;
    format!(
        "{} currency_pair={} last={} lowest_ask={} highest_bid={} change_percentage={} \
         base_volume={} quote_volume={} high_24h={} low_24h={}",
        head(push),
        ticker.currency_pair,
        ticker.last,
        text(&ticker.lowest_ask),
        text(&ticker.highest_bid),
        text(&ticker.change_percentage),
        text(&ticker.base_volume),
        text(&ticker.quote_volume),
        text(&ticker.high_24h),
        text(&ticker.low_24h)
    )
}

fn trade_line(push: &Push<Trade>) -> String {
    let trade = &push.result;
    format!(
        "{} id={} id_market={} currency_pair={} side={} amount={} price={} range={} \
         stock={} money={} trade_mode={} create_time={} create_time_ms={} \
         create_time_us={}",
        head(push),
        trade.id,
        text(&trade.id_market),
        trade.currency_pair,
        trade.side,
        trade.amount,
        trade.price,
        text(&trade.range),
        text(&trade.stock),
        text(&trade.money),
        or_dash(trade.trade_mode.value().map(|mode| format!("{mode:?}"))),
        text(&trade.create_time),
        text(&trade.create_time_ms),
        text(&trade.create_time_us)
    )
}

/// The line of a push in the files `*.expected.txt`.
fn line(data: &Data) -> String {
    match data {
        Data::OrderBook(push) => {
            let book = &push.result;
            format!(
                "{} s={} lastUpdateId={} bids={} asks={} l={} t={} t_us={}",
                head(push),
                book.s,
                book.last_update_id,
                side(book.bids.as_ref()),
                side(book.asks.as_ref()),
                text(&book.l),
                text(&book.t),
                text(&book.t_us)
            )
        }
        Data::OrderBookUpdate(push) => {
            let change = &push.result;
            format!(
                "{} s={} full={} U={} u={} b={} a={} l={} e={} E={} t={} t_us={}",
                head(push),
                change.s,
                or_dash(change.full),
                or_dash(change.first_update_id),
                change.last_update_id,
                side(change.b.as_ref()),
                side(change.a.as_ref()),
                text(&change.l),
                text(&change.e),
                text(&change.event_time_seconds),
                text(&change.t),
                text(&change.t_us)
            )
        }
        Data::Obu(push) => {
            let book = &push.result;
            format!(
                "{} s={} full={} U={} u={} b={} a={} t={} t_us={}",
                head(push),
                book.s,
                or_dash(book.full),
                or_dash(book.first_update_id),
                book.last_update_id,
                side(book.b.as_ref()),
                side(book.a.as_ref()),
                text(&book.t),
                text(&book.t_us)
            )
        }
        Data::BookTicker(push) => {
            let ticker = &push.result;
            format!(
                "{} s={} u={} b={} B={} a={} A={} t={} t_us={}",
                head(push),
                ticker.s,
                ticker.u,
                or_dash(ticker.best_bid_price),
                or_dash(ticker.best_bid_amount),
                or_dash(ticker.best_ask_price),
                or_dash(ticker.best_ask_amount),
                text(&ticker.t),
                text(&ticker.t_us)
            )
        }
        Data::Tickers(push) => ticker_line(push),
        Data::Trades(push) | Data::TradesV2(push) => trade_line(push),
        Data::Candlesticks(push) => {
            let candlestick = &push.result;
            format!(
                "{} n={} t={} o={} c={} h={} l={} v={} a={} w={} t_us={}",
                head(push),
                candlestick.n,
                candlestick.t,
                candlestick.o,
                candlestick.c,
                candlestick.h,
                candlestick.l,
                text(&candlestick.v),
                text(&candlestick.a),
                text(&candlestick.w),
                text(&candlestick.t_us)
            )
        }
        other => panic!("{other:?} is of a private channel"),
    }
}

/// Messages of live connections (sourced 2026-08-11, and with microsecond time 2026-12-23), with the
/// levels of a side after the third left out, and Gate's examples of `spot.obu`, which name no event.
/// A Python script read the same messages and wrote the expected lines.
#[test]
fn every_recorded_push_and_every_example_decodes_to_what_a_separate_reader_found() {
    macro_rules! capture {
        ($name:literal) => {
            (
                include_str!(concat!(
                    "../../../../tests/fixtures/spot/ws/",
                    $name,
                    ".jsonl"
                )),
                include_str!(concat!(
                    "../../../../tests/fixtures/spot/ws/",
                    $name,
                    ".expected.txt"
                )),
            )
        };
    }
    let captures = [
        capture!("book_pushes__2026-08-11"),
        capture!("book_pushes_microseconds__2026-12-23"),
        capture!("market_pushes__2026-08-11"),
        capture!("market_pushes_microseconds__2026-12-23"),
        capture!("book_pushes_vendor_examples__2026-12-22"),
    ];
    for (messages, expected) in captures {
        let found: Vec<String> = messages.lines().map(|text| line(&data(text))).collect();
        assert_eq!(found, expected.lines().collect::<Vec<_>>());
    }
}

/// Constructed.
const BOOK: &str = r#"{"channel":"spot.order_book","event":"update","result":{"t":1,"lastUpdateId":5,"s":"X","l":"20","bids":[["1.5","2"]],"asks":[]}}"#;
const UPDATE: &str = r#"{"channel":"spot.order_book_update","event":"update","result":{"t":1,"e":"depthUpdate","E":7,"s":"X","U":4,"u":5,"l":"100","b":[["1.5","2"]],"a":[]}}"#;
const OBU: &str = r#"{"channel":"spot.obu","event":"update","result":{"t":1,"full":true,"s":"ob.X.50","U":4,"u":5,"b":[["1.5","2"]],"a":[]}}"#;
const BOOK_TICKER: &str = r#"{"channel":"spot.book_ticker","event":"update","result":{"t":1,"s":"X","u":5,"b":"1.5","B":"2","a":"1.6","A":"3"}}"#;
const TICKER: &str = r#"{"channel":"spot.tickers","event":"update","result":{"currency_pair":"X","last":"1.5","lowest_ask":"1.6"}}"#;
const TRADE: &str = r#"{"channel":"spot.trades","event":"update","result":{"id":7,"currency_pair":"X","side":"sell","amount":"3","price":"1.5","create_time_ms":"9.5","trade_mode":0}}"#;
const CANDLESTICK: &str = r#"{"channel":"spot.candlesticks","event":"update","result":{"n":"1m_X","t":"60","o":"1.1","c":"1.2","h":"1.3","l":"1.0","v":"5","w":true}}"#;

/// Replaces one part of a message that decodes, so that only the new part can make it fail.
pub(super) fn with(message: &str, part: &str, replacement: &str) -> String {
    data(message);
    assert_eq!(message.matches(part).count(), 1, "{part} in {message}");
    message.replace(part, replacement)
}

#[test]
fn a_wrong_identity_sequence_price_or_size_fails_the_message() {
    let cases = [
        (BOOK, r#""s":"X","#, ""),
        (BOOK, r#""lastUpdateId":5"#, r#""lastUpdateId":"x""#),
        (BOOK, r#"["1.5","2"]"#, r#"["1.5",""]"#),
        (UPDATE, r#""s":"X""#, r#""s":7"#),
        (UPDATE, r#""U":4"#, r#""U":-4"#),
        (UPDATE, r#""U":4"#, r#""U":4,"full":1"#),
        (UPDATE, r#""u":5"#, r#""u":null"#),
        (UPDATE, r#"["1.5","2"]"#, r#"["","2"]"#),
        (OBU, r#""s":"ob.X.50","#, ""),
        (OBU, r#""full":true"#, r#""full":"true""#),
        (OBU, r#""U":4"#, r#""U":"x""#),
        (OBU, r#""u":5,"#, ""),
        (OBU, r#"["1.5","2"]"#, r#"["1.5"]"#),
        (BOOK_TICKER, r#""s":"X","#, ""),
        (BOOK_TICKER, r#""u":5"#, r#""u":"""#),
        (BOOK_TICKER, r#""b":"1.5""#, r#""b":"x""#),
        (BOOK_TICKER, r#""B":"2","#, ""),
        (BOOK_TICKER, r#""a":"1.6","#, ""),
        (BOOK_TICKER, r#""A":"3""#, r#""A":"x""#),
        (TICKER, r#""currency_pair":"X","#, ""),
        (TICKER, r#""last":"1.5""#, r#""last":"""#),
        (TRADE, r#""id":7"#, r#""id":"x""#),
        (TRADE, r#""currency_pair":"X""#, r#""currency_pair":7"#),
        (TRADE, r#""side":"sell","#, ""),
        (TRADE, r#""amount":"3""#, r#""amount":"""#),
        (TRADE, r#""price":"1.5","#, ""),
        (CANDLESTICK, r#""n":"1m_X","#, ""),
        (CANDLESTICK, r#""t":"60""#, r#""t":null"#),
        (CANDLESTICK, r#""o":"1.1""#, r#""o":"""#),
        (CANDLESTICK, r#""c":"1.2""#, r#""c":"x""#),
        (CANDLESTICK, r#""h":"1.3","#, ""),
        (CANDLESTICK, r#""l":"1.0","#, ""),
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
fn any_other_wrong_value_costs_only_itself() {
    let cases = [
        (BOOK, r#""result":{"t":1"#, r#""result":{"t":{}"#),
        (BOOK, r#""l":"20""#, r#""l":[20]"#),
        (UPDATE, r#""l":"100""#, r#""l":"all""#),
        (UPDATE, r#""e":"depthUpdate""#, r#""e":[]"#),
        (UPDATE, r#""E":7"#, r#""E":"soon""#),
        (OBU, r#""result":{"t":1"#, r#""result":{"t":"x""#),
        (BOOK_TICKER, r#""u":5"#, r#""u":5,"t_us":true"#),
        (TICKER, r#""lowest_ask":"1.6""#, r#""lowest_ask":{}"#),
        (
            TRADE,
            r#""create_time_ms":"9.5""#,
            r#""create_time_ms":"soon""#,
        ),
        (TRADE, r#""trade_mode":0"#, r#""trade_mode":"x""#),
        (CANDLESTICK, r#""v":"5""#, r#""v":"x""#),
        (CANDLESTICK, r#""w":true"#, r#""w":"yes""#),
    ];
    for (message, part, replacement) in cases {
        data(&with(message, part, replacement));
    }
}

/// Constructed. Gate does not say what it sends for a side without a level.
#[test]
fn an_empty_text_in_a_book_ticker_is_a_side_without_a_level() {
    let text = with(BOOK_TICKER, r#""a":"1.6","A":"3""#, r#""a":"","A":"""#);
    let Data::BookTicker(push) = data(&text) else {
        panic!("{text} is not a ticker");
    };
    assert_eq!(push.result.best_ask_price, None);
    assert_eq!(push.result.best_ask_amount, None);
    assert_eq!(or_dash(push.result.best_bid_price), "1.5");
}
