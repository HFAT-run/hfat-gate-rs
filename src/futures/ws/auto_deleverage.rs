//! [`AutoDeleverage`], an element of the data of `futures.auto_deleverages`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::PositionMarginMode;

/// One auto-deleveraging of a position of the account, on
/// [`Channel::AutoDeleverages`](super::Channel::AutoDeleverages).
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#auto-deleverages-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AutoDeleverage {
    /// The user id.
    pub user: Field<String>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The size of the position. Gate does not state whether it is the size before or after the
    /// trade.
    ///
    /// - unit: contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub position_size: Decimal,
    /// The size of the trade.
    ///
    /// - unit: contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub trade_size: Decimal,
    /// The price of the execution, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub fill_price: Decimal,
    /// The entry price, in the quote currency.
    pub entry_price: Field<Decimal>,
    /// The margin mode of the position.
    pub pos_margin_mode: Field<PositionMarginMode>,
    /// The leverage.
    pub leverage: Field<Decimal>,
    /// The time of the auto-deleveraging.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the auto-deleveraging.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the auto-deleveraging, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
}
