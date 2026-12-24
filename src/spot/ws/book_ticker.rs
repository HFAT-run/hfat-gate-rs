//! [`BookTicker`], the data of `spot.book_ticker`.

use hfat_core::lenient::{option_decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The best bid and the best ask of one currency pair, on
/// [`Channel::BookTicker`](super::Channel::BookTicker). It replaces the one before it.
///
/// Gate does not say what it sends for a side without a level. An empty text there reads as `None`.
///
/// `S` is the type of the name of the currency pair. A program with a decoder of its own can choose
/// `&str`.
///
/// verify: the fields are those of the channel `spot.book_ticker` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/ws/en/>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct BookTicker<S = String> {
    /// The currency pair, for example `BTC_USDT`.
    pub s: S,
    /// The id of the last update of the order book. A message does not name the one before it, so
    /// the ids show no missing message.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub u: u64,
    /// The key `b`: the price of the best bid.
    ///
    /// - none: Gate sent an empty text.
    #[serde(rename = "b", deserialize_with = "option_decimal_from_str_or_number")]
    pub best_bid_price: Option<Decimal>,
    /// The key `B`: the amount of the best bid, in the base currency.
    ///
    /// - none: Gate sent an empty text.
    #[serde(rename = "B", deserialize_with = "option_decimal_from_str_or_number")]
    pub best_bid_amount: Option<Decimal>,
    /// The key `a`: the price of the best ask.
    ///
    /// - none: Gate sent an empty text.
    #[serde(rename = "a", deserialize_with = "option_decimal_from_str_or_number")]
    pub best_ask_price: Option<Decimal>,
    /// The key `A`: the amount of the best ask, in the base currency.
    ///
    /// - none: Gate sent an empty text.
    #[serde(rename = "A", deserialize_with = "option_decimal_from_str_or_number")]
    pub best_ask_amount: Option<Decimal>,
    /// The time of the update of the order book.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::SpotWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}
