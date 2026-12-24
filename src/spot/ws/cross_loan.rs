//! [`CrossLoan`], the data of `spot.cross_loan`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The cross margin balance of a currency after a loan or a repayment, on
/// [`Channel::CrossLoan`](super::Channel::CrossLoan).
///
/// - unit: every amount is in `currency`.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#cross-margin-loan-channel-deprecated>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct CrossLoan {
    /// The user id.
    pub user: Field<u64>,
    /// The currency, for example `BTC`.
    pub currency: String,
    /// The total balance.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub total: Decimal,
    /// The balance available to use.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub available: Decimal,
    /// The amount borrowed.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub borrowed: Decimal,
    /// The unpaid interest on what was borrowed.
    pub interest: Field<Decimal>,
    /// The amount of the change.
    pub change: Field<Decimal>,
    /// The time of the change.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC, while `timestamp` of a [`Balance`](super::Balance)
    ///   is in seconds.
    pub timestamp: Field<u64>,
    /// The time of the change, as for [`Order::create_time_us`](super::Order::create_time_us).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub timestamp_us: Field<u64>,
}
