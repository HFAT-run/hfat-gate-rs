//! [`BookTicker`], the data of `futures.book_ticker`.

use hfat_core::lenient::{
    decimal_from_str_or_number, option_decimal_from_str_or_number, whole_number_from_str_or_number,
};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The best bid and the best ask of one contract, on
/// [`Channel::BookTicker`](super::Channel::BookTicker). It replaces the one before it.
///
/// `S` is the type of the contract name. A program with a decoder of its own can choose `&str`.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#best-ask-bid-notification>. The table types
/// `u` as text, and the vendor's example and every recorded message carry a number (sourced
/// 2026-09-23), so both are read.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct BookTicker<S = String> {
    /// The contract, for example `BTC_USDT`.
    pub s: S,
    /// The id of the last update of the order book. A message does not name the one before it, so
    /// the ids show no missing message.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub u: u64,
    /// The key `b`: the price of the best bid.
    ///
    /// - none: the book has no bids, which Gate writes as an empty string.
    #[serde(rename = "b", deserialize_with = "option_decimal_from_str_or_number")]
    pub best_bid_price: Option<Decimal>,
    /// The key `B`: the size of the best bid.
    ///
    /// - unit: contracts.
    /// - zero: the book has no bids.
    #[serde(rename = "B", deserialize_with = "decimal_from_str_or_number")]
    pub best_bid_size: Decimal,
    /// The key `a`: the price of the best ask.
    ///
    /// - none: the book has no asks, which Gate writes as an empty string.
    #[serde(rename = "a", deserialize_with = "option_decimal_from_str_or_number")]
    pub best_ask_price: Option<Decimal>,
    /// The key `A`: the size of the best ask.
    ///
    /// - unit: contracts.
    /// - zero: the book has no asks.
    #[serde(rename = "A", deserialize_with = "decimal_from_str_or_number")]
    pub best_ask_size: Decimal,
    /// The time at which Gate generated the ticker.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}
