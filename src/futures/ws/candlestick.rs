//! [`Candlestick`], an element of the data of `futures.candlesticks`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The state of one candlestick, on [`Channel::Candlesticks`](super::Channel::Candlesticks). It
/// replaces an earlier one with the same `n` and `t`.
///
/// One push can carry the end of a candlestick and the start of the next one.
///
/// - unit: a price is in the quote currency.
///
/// `S` is the type of the name. A program with a decoder of its own can choose `&str`.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#candlesticks-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Candlestick<S = String> {
    /// The interval and the contract of the subscription, for example `1m_BTC_USDT` or
    /// `1m_mark_BTC_USDT`.
    pub n: S,
    /// The start of the candlestick.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub t: u64,
    /// The opening price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub o: Decimal,
    /// The closing price, or the latest one while the candlestick is open.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub c: Decimal,
    /// The highest price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub h: Decimal,
    /// The lowest price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub l: Decimal,
    /// The volume.
    ///
    /// - unit: contracts.
    /// - zero: also on every candlestick of a mark price or an index price in the recorded messages
    ///   (sourced 2026-12-23).
    pub v: Field<Decimal>,
    /// The amount. Gate states no unit. In the recorded messages it is the volume in the quote
    /// currency (sourced 2026-12-23).
    ///
    /// - zero: as for `v`.
    pub a: Field<Decimal>,
    /// Whether the candlestick is closed.
    ///
    /// - none: Gate states that the `true` of a closed candlestick can be missing.
    pub w: Field<bool>,
    /// The start of the candlestick, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}
