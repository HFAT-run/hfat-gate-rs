//! [`Liquidate`], an element of the data of `futures.liquidates`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// One liquidation of a position of the account, on
/// [`Channel::Liquidates`](super::Channel::Liquidates).
///
/// [`PublicLiquidate`](super::PublicLiquidate) is a liquidation order of any account.
///
/// - unit: a price is in the quote currency, and `size`, `order_size` and `left` are numbers of
///   contracts.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#liquidates-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Liquidate {
    /// The user id.
    pub user: Field<String>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The id of the liquidation order.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub order_id: u64,
    /// The size of the liquidation. Gate's example prints a negative one, and Gate does not state
    /// what the sign means.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// The original size of the order.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub order_size: Decimal,
    /// The unfilled size of the order.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub left: Decimal,
    /// The average price of the execution.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub fill_price: Decimal,
    /// The price of the order. Gate glosses it as "Commission price".
    pub order_price: Field<Decimal>,
    /// The average entry price of the position.
    pub entry_price: Field<Decimal>,
    /// The liquidation price.
    pub liq_price: Field<Decimal>,
    /// The mark price.
    pub mark_price: Field<Decimal>,
    /// The leverage.
    pub leverage: Field<Decimal>,
    /// The margin.
    pub margin: Field<Decimal>,
    /// The time of the liquidation.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the liquidation.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the liquidation, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
}
