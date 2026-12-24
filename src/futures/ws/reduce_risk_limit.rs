//! [`ReduceRiskLimit`], an element of the data of `futures.reduce_risk_limits`.

use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// One reduction of the risk limit of a contract for the account, on
/// [`Channel::ReduceRiskLimits`](super::Channel::ReduceRiskLimits).
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#reduce-risk-limits-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct ReduceRiskLimit {
    /// The user id.
    pub user: Field<String>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The risk limit.
    pub risk_limit: Field<Decimal>,
    /// The highest leverage.
    pub leverage_max: Field<Decimal>,
    /// The maintenance margin rate.
    ///
    /// - unit: a fraction, so `0.09` is 9 %.
    pub maintenance_rate: Field<Decimal>,
    /// The liquidation price, in the quote currency.
    pub liq_price: Field<Decimal>,
    /// Gate's "Cancel orders". Its example prints `0`.
    pub cancel_orders: Field<u64>,
    /// The time of the reduction.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the reduction.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the reduction, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
}
