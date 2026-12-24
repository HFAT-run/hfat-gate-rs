//! [`MarginBalance`], an element of the data of `spot.margin_balances`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// One change of the balance of a currency in the margin account of a currency pair, on
/// [`Channel::MarginBalances`](super::Channel::MarginBalances).
///
/// - unit: every amount is in `currency`.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#margin-balance-channel>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct MarginBalance {
    /// The user id.
    pub user: Field<u64>,
    /// The currency pair of the margin account, for example `BTC_USDT`.
    pub currency_pair: String,
    /// The currency, for example `BTC`.
    pub currency: String,
    /// The balance available to use.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub available: Decimal,
    /// The locked amount. Gate's text gives the use in the funding book as an example.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub freeze: Decimal,
    /// The amount borrowed.
    pub borrowed: Field<Decimal>,
    /// The unpaid interest on what was borrowed.
    pub interest: Field<Decimal>,
    /// The amount of the change.
    pub change: Field<Decimal>,
    /// The time of the change.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub timestamp: Field<u64>,
    /// The time of the change.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub timestamp_ms: Field<u64>,
    /// The time of the change, as for [`Order::create_time_us`](super::Order::create_time_us).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub timestamp_us: Field<u64>,
}
