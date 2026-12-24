//! [`PositionAdlRank`], an element of the data of `futures.position_adl_rank`.

use hfat_core::lenient::whole_number_from_str_or_number;
use hfat_core::ws::Field;
use serde::Deserialize;

use crate::futures::enums::PositionSide;

/// The place of one position of the account in the queue of the auto-deleveraging, on
/// [`Channel::PositionAdlRank`](super::Channel::PositionAdlRank).
///
/// [`AdlWarning`](super::AdlWarning) is the risk of a whole contract market.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#positions-adl-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PositionAdlRank {
    /// The user id.
    pub user_id: Field<u64>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// Whether the position is the only one of its contract, or the long or the short one.
    pub mode: Field<PositionSide>,
    /// The rank, from `1`, which is deleveraged first, to `5`, which is deleveraged last.
    ///
    /// - none: `6` is no rank. Gate states that such a position is in liquidation.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub rank_division: u64,
    /// The time of the push.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
}
