//! [`PositionClose`], an element of the data of `futures.position_closes`.

use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::PositionCloseSide;

/// One close of a position of the account, on
/// [`Channel::PositionCloses`](super::Channel::PositionCloses).
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#position-closes-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PositionClose {
    /// The user id.
    pub user: Field<String>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The side of the closed position.
    pub side: Field<PositionCloseSide>,
    /// The profit and loss.
    pub pnl: Field<Decimal>,
    /// Gate's "Messages". Its example prints `web`.
    pub text: Field<String>,
    /// The time of the close.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the close.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
}
