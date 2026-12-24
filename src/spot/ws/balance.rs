//! [`Balance`], an element of the data of `spot.balances` and `spot.cross_balances`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::unknown_token_enum;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// One change of the balance of a currency: in the spot account on
/// [`Channel::Balances`](super::Channel::Balances), and in the cross margin account on
/// [`Channel::CrossBalances`](super::Channel::CrossBalances).
///
/// - unit: every amount is in `currency`.
///
/// verify: the fields are those of the two tables of the vendor's page, which are equal,
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#spot-balance-channel> and
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#cross-margin-balance-channel>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Balance {
    /// The user id.
    pub user: Field<u64>,
    /// The currency, for example `USDT`.
    pub currency: String,
    /// The total balance.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub total: Decimal,
    /// The balance available to use.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub available: Decimal,
    /// The locked balance.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub freeze: Decimal,
    /// Gate's "Changed amount". Its example of a new order prints `0` here and `5.000000` in
    /// `freeze_change`.
    pub change: Field<Decimal>,
    /// The change of the locked balance.
    pub freeze_change: Field<Decimal>,
    /// The kind of the change.
    pub change_type: Field<BalanceChangeType>,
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

unknown_token_enum! {
    /// The `change_type` of a [`Balance`].
    ///
    /// verify: the row `change_type` of the tables that [`Balance`] names.
    pub enum BalanceChangeType {
        /// A withdrawal.
        Withdraw = "withdraw",
        /// A deposit.
        Deposit = "deposit",
        /// "Deduct the fee from the account".
        TradeFeeDeduct = "trade-fee-deduct",
        /// "Create Order".
        OrderCreate = "order-create",
        /// "Order Fill Update".
        OrderMatch = "order-match",
        /// "Cancel or Amend Order".
        OrderUpdate = "order-update",
        /// "Transfer between Spot and Isolated Margin".
        MarginTransfer = "margin-transfer",
        /// "Transfer between Spot and Perpetual Futures".
        FutureTransfer = "future-transfer",
        /// "Transfer between Spot and Cross Margin".
        CrossMarginTransfer = "cross-margin-transfer",
        /// "Referral Commission".
        ReferralFee = "referral-fee",
        /// "Transfer between Sub-accounts".
        SubTransfer = "sub-transfer",
        /// "Transfer between Spot Accounts".
        SpotTransfer = "spot-transfer",
        /// Gate's token `other`.
        Other = "other",
    }
}
