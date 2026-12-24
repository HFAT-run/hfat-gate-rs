//! [`Trade`], an element of the data of `futures.trades`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// One public trade, on [`Channel::Trades`](super::Channel::Trades).
///
/// `S` is the type of the contract name. A program with a decoder of its own can choose `&str`.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#trades-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Trade<S = String> {
    /// The contract, for example `BTC_USDT`.
    pub contract: S,
    /// The id of the trade.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The size of the trade. It is positive when the taker bought and negative when the taker sold.
    ///
    /// - unit: contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// The price of the trade, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub price: Decimal,
    /// Whether the insurance fund or an auto-deleveraged account took over a liquidation order.
    /// Gate states that the price of such a trade can deviate and that no candlestick counts it.
    ///
    /// - none: the trade is an ordinary one.
    pub is_internal: Field<bool>,
    /// The time of the trade.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub create_time: Field<u64>,
    /// The time of the trade.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub create_time_ms: Field<u64>,
    /// The time of the trade, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub create_time_us: Field<u64>,
}
