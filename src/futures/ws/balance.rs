//! [`Balance`], an element of the data of `futures.balances`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::unknown_token_enum;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// One change of the balance of the futures account, on
/// [`Channel::Balances`](super::Channel::Balances).
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#balances-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Balance {
    /// The user id.
    pub user: Field<String>,
    /// The balance after the change.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub balance: Decimal,
    /// The amount of the change.
    pub change: Field<Decimal>,
    /// Gate's "Transfer unit". Its example prints `btc`.
    pub currency: Field<String>,
    /// The kind of the change.
    pub r#type: Field<BalanceType>,
    /// Gate's "Messages". Its example prints `BTC_USDT:3914424` for a fee.
    pub text: Field<String>,
    /// The contract of the change.
    ///
    /// - none: Gate states that it leaves the key out for a change without a contract.
    pub contract: Field<String>,
    /// The time of the change.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the change.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the change, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
}

unknown_token_enum! {
    /// The `type` of a [`Balance`].
    ///
    /// The set differs from [`AccountBookType`](crate::futures::enums::AccountBookType), the kinds
    /// of the account book over REST.
    ///
    /// verify: the row `type` of the table that [`Balance`] names.
    pub enum BalanceType {
        /// "deposit and withdrawal".
        Dnw = "dnw",
        /// "profit and loss".
        Pnl = "pnl",
        /// "referrer fee".
        Refr = "refr",
        /// "funding costs".
        Fund = "fund",
        /// "unified account settlement".
        CrossSettle = "cross_settle",
        /// "point card deposits and withdrawals".
        PointDnw = "point_dnw",
        /// "point fee".
        PointFee = "point_fee",
        /// "point referral fee".
        PointRefr = "point_refr",
        /// "deposit and withdrawal of experience money".
        BonusDnw = "bonus_dnw",
        /// "deposit and withdraw position experience vouchers".
        PvDnw = "pv_dnw",
        /// "trade fee".
        Fee = "fee",
    }
}
