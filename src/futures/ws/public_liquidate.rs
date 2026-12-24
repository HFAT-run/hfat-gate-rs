//! [`PublicLiquidate`], an element of the data of `futures.public_liquidates`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// One liquidation order of any account, on
/// [`Channel::PublicLiquidates`](super::Channel::PublicLiquidates).
///
/// Gate collects the orders of one contract for a short period and sends them in one push.
///
/// `S` is the type of the contract name. A program with a decoder of its own can choose `&str`.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#public-liquidate-order-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PublicLiquidate<S = String> {
    /// The contract, for example `BTC_USDT`.
    pub contract: S,
    /// The price of the order, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub price: Decimal,
    /// The size of the order. It can be negative, and Gate does not state what the sign means.
    ///
    /// - unit: contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// The time of the liquidation.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
}
