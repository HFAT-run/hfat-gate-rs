//! [`Position`], an element of the data of `futures.positions`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{PositionMarginMode, PositionSide};

/// The state of one position of the account after a change, on
/// [`Channel::Positions`](super::Channel::Positions).
///
/// An account in hedge mode has a long and a short position in one contract, and `mode` tells them
/// apart.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#positions-notification>. That table lacks
/// `mode`, which every example of the section prints.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Position {
    /// The user id.
    pub user: Field<String>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The size of the position.
    ///
    /// - unit: contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// Whether the position is the only one of its contract, or the long or the short one. Gate's
    /// table does not list the key.
    pub mode: Field<PositionSide>,
    /// The margin mode of the position.
    pub pos_margin_mode: Field<PositionMarginMode>,
    /// The leverage. Gate states that it replaces the older fields.
    pub lever: Field<Decimal>,
    /// The leverage of an isolated position. Gate states that `0` means cross margin.
    pub leverage: Field<Decimal>,
    /// The leverage of a position in cross margin.
    pub cross_leverage_limit: Field<Decimal>,
    /// The highest leverage under the current risk limit.
    pub leverage_max: Field<Decimal>,
    /// The risk limit of the position.
    pub risk_limit: Field<Decimal>,
    /// The maintenance margin rate under the current risk limit.
    ///
    /// - unit: a fraction, so `0.005` is 0.5 %.
    pub maintenance_rate: Field<Decimal>,
    /// The margin of the position.
    pub margin: Field<Decimal>,
    /// The entry price.
    pub entry_price: Field<Decimal>,
    /// The liquidation price. Gate marks the field deprecated and names no other one.
    pub liq_price: Field<Decimal>,
    /// The realised profit and loss.
    pub realised_pnl: Field<Decimal>,
    /// The realised profit and loss in points.
    pub realised_point: Field<Decimal>,
    /// The history of the realised profit and loss.
    pub history_pnl: Field<Decimal>,
    /// The history of the realised profit and loss in points.
    pub history_point: Field<Decimal>,
    /// The profit and loss of the last close of the position.
    pub last_close_pnl: Field<Decimal>,
    /// Gate's "Message sequence number". Gate does not state whether the numbers follow each other
    /// without a gap.
    pub update_id: Field<u64>,
    /// The time of the update.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the update.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the update, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
}
