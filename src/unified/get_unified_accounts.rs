//! The balances and the margin figures of the unified account: `GET /api/v4/unified/accounts`.

use std::collections::BTreeMap;

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::query::Query;
use crate::unified::enums::UnifiedMode;
use crate::unified::{self, Unified};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::{option_whole_number_from_str_or_number, whole_number_from_str_or_number};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Unified(unified::EndpointId::GetUnifiedAccounts),
    Method::GET,
    "/api/v4/unified/accounts",
    AuthKind::Signed,
);

/// The parameters of [`Unified::get_unified_accounts`].
///
/// A parameter that is not set is not sent, and Gate returns every currency of the account of
/// the key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetUnifiedAccounts {
    currency: Option<String>,
    sub_uid: Option<String>,
}

impl GetUnifiedAccounts {
    /// Asks for the unified account of the key, with every currency.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the balance of one currency only, for example `USDT`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Asks for the unified account of a sub-account, by its user id.
    #[must_use]
    pub fn sub_uid(mut self, sub_uid: impl Into<String>) -> Self {
        self.sub_uid = Some(sub_uid.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency", self.currency.as_ref());
        query.push_option("sub_uid", self.sub_uid.as_ref());
        query
    }
}

/// The unified account, the answer of [`Unified::get_unified_accounts`].
///
/// Gate publishes the margin figures at two levels and selects the level by the mode. Gate states
/// that the account-level `total_*` margin figures are effective in the multi-currency and
/// portfolio margin modes and `0` in the single-currency margin mode, and that the per-currency
/// margin figures of [`UnifiedBalance`] are effective only for `USDT` in the single-currency margin
/// mode.
///
/// verify: the field names are those of the vendor's model `UnifiedAccount`, the response table of
/// the operation that returns the unified account on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#unified-account>. Gate marks `user_id`,
/// `refresh_time` and `balances` as required. [`UnifiedAccount::refresh_time`] is an `Option`
/// all the same, and its doc says why.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct UnifiedAccount {
    /// The user id of the account.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub user_id: u64,
    /// Gate's "Last refresh time".
    ///
    /// unit: milliseconds since 1970-01-01 UTC. Gate does not state the unit, and a recorded
    /// answer carried a 13-digit value (sourced 2026-09-05).
    ///
    /// none: the answer has no `refresh_time`. Gate's model marks the field required, and Gate's
    /// own response example of the route has none (sourced 2026-04-07).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub refresh_time: Option<u64>,
    /// The balance of each currency, keyed by the currency, for example `USDT`.
    pub balances: BTreeMap<String, UnifiedBalance>,
    /// Gate's "Total USD-denominated equity". Gate gives it for the classic mode only.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total: Option<Decimal>,
    /// The borrowed amount of the account. Gate's table gives the field without a description.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub borrowed: Option<Decimal>,
    /// The mode of the unified account.
    ///
    /// none: Gate marks the field optional, and a recorded answer lacked it.
    pub mode: Option<UnifiedMode>,
    /// Gate's "Whether the account is locked, valid in cross-currency margin/combined margin
    /// mode, false in other modes such as single-currency margin mode".
    pub locked: Option<bool>,
    /// Gate's "Total initial margin (cross)", effective in the multi-currency and portfolio margin
    /// modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_initial_margin: Option<Decimal>,
    /// Gate's "Total margin balance (cross)", effective in the multi-currency and portfolio margin
    /// modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_margin_balance: Option<Decimal>,
    /// Gate's "Total maintenance margin (cross)", effective in the multi-currency and portfolio
    /// margin modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_maintenance_margin: Option<Decimal>,
    /// Gate's "Total initial margin rate (cross)", effective in the multi-currency and portfolio
    /// margin modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_initial_margin_rate: Option<Decimal>,
    /// Gate's "Total maintenance margin rate (cross)", effective in the multi-currency and
    /// portfolio margin modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_maintenance_margin_rate: Option<Decimal>,
    /// Gate's "Available margin amount, valid in cross-currency margin/combined margin mode, 0 in
    /// other modes such as single-currency margin mode".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_available_margin: Option<Decimal>,
    /// Gate's "Total unified account assets". Gate states that it includes the cross and the
    /// isolated assets in the single-currency and multi-currency modes, and only the cross assets
    /// in the portfolio margin mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub unified_account_total: Option<Decimal>,
    /// Gate's "Total unified account borrowed, i.e. total cross borrowed", effective in the
    /// multi-currency and portfolio margin modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub unified_account_total_liab: Option<Decimal>,
    /// Gate's "Total unified account equity". Gate states that it includes the cross and the
    /// isolated equity in the single-currency and multi-currency modes, and only the cross equity
    /// in the portfolio margin mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub unified_account_total_equity: Option<Decimal>,
    /// Gate's "Account leverage multiplier", effective in the multi-currency and portfolio margin
    /// modes. Gate marks the field deprecated and reads the leverage of each currency through
    /// `GET /api/v4/unified/leverage/user_currency_setting`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub leverage: Option<Decimal>,
    /// Gate's "Spot Pending Order Loss, in USDT, effective only in Cross-Currency Margin Mode and
    /// Portfolio Margin Mode".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub spot_order_loss: Option<Decimal>,
    /// Gate's "Option Pending Order Loss, in USDT", effective only in the portfolio margin mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub options_order_loss: Option<Decimal>,
    /// Gate's "Spot hedging status".
    pub spot_hedge: Option<bool>,
    /// Gate's "Whether to use Earn funds as margin".
    pub use_funding: Option<bool>,
    /// Gate's "Whether all currencies are used as margin".
    pub is_all_collateral: Option<bool>,
}

/// The balance of one currency of the unified account, a value of [`UnifiedAccount::balances`].
///
/// A field that Gate states is valid in some modes only reads `0` in the others, so a `0` there
/// does not mean that the account holds nothing.
///
/// verify: the field names are those of the vendor's model `UnifiedBalance`, the value of
/// `balances` in the response table of the same operation, which marks none of them as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct UnifiedBalance {
    /// Gate's "Cross available balance", after the isolated futures margin and the frozen
    /// amount, effective in the single-currency, multi-currency and portfolio margin modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub available: Option<Decimal>,
    /// Gate's "Frozen amount", effective in the single-currency, multi-currency and portfolio
    /// margin modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub freeze: Option<Decimal>,
    /// Gate's "Borrowed amount, valid in cross-currency margin/combined margin mode, 0 in other
    /// modes such as single-currency margin mode".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub borrowed: Option<Decimal>,
    /// Gate's "Negative balance borrowing, valid in cross-currency margin/combined margin mode, 0
    /// in other modes such as single-currency margin mode".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub negative_liab: Option<Decimal>,
    /// Gate's "Contract opening position borrowing currency". Gate marks the field abandoned and
    /// to be removed.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub futures_pos_liab: Option<Decimal>,
    /// Gate's "Currency equity amount (cross)", effective in the single-currency, multi-currency
    /// and portfolio margin modes.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub equity: Option<Decimal>,
    /// Gate's "Total frozen". Gate marks the field deprecated and to be removed.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_freeze: Option<Decimal>,
    /// Gate's "Total borrowed amount, valid in cross-currency margin/combined margin mode, 0 in
    /// other modes such as single-currency margin mode".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub total_liab: Option<Decimal>,
    /// The amount of spot hedging. Gate's text: "valid in the combined margin mode, and is 0 in
    /// other margin modes such as single currency and cross-currency margin modes".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub spot_in_use: Option<Decimal>,
    /// Gate's "Uniloan financial management amount", effective when the unified account uses
    /// Earn funds as margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub funding: Option<Decimal>,
    /// Gate's "Funding version". Gate writes it as text, for example `"0"`.
    pub funding_version: Option<String>,
    /// Gate's "Full margin balance". Gate states that it is available in the single-currency and
    /// multi-currency margin modes and `0` in the portfolio margin mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_balance: Option<Decimal>,
    /// Gate's "Futures isolated balance", effective in the single-currency and multi-currency
    /// margin modes and `0` in the portfolio margin mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub iso_balance: Option<Decimal>,
    /// Gate's "Cross initial margin", effective only for `USDT` in the single-currency margin
    /// mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub im: Option<Decimal>,
    /// Gate's "Cross maintenance margin", effective only for `USDT` in the single-currency margin
    /// mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub mm: Option<Decimal>,
    /// Gate's "Cross initial margin rate", effective only for `USDT` in the single-currency margin
    /// mode. A recorded answer without a position carried `9999.99` (sourced 2026-09-05).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub imr: Option<Decimal>,
    /// Gate's "Cross maintenance margin rate", effective only for `USDT` in the single-currency
    /// margin mode. A recorded answer without a position carried `9999.99` (sourced 2026-09-05).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub mmr: Option<Decimal>,
    /// Gate's "Cross margin balance", effective only for `USDT` in the single-currency margin
    /// mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub margin_balance: Option<Decimal>,
    /// Gate's "Cross available margin", effective only for `USDT` in the single-currency margin
    /// mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub available_margin: Option<Decimal>,
    /// Gate's "Currency enabled as margin".
    pub enabled_collateral: Option<bool>,
    /// Gate's "Balance version number". Gate types it as a number.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub balance_version: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Unified<'_, T> {
    /// Returns the unified account: the balance and the margin figures of each currency, and the
    /// totals and the margin figures of the account.
    ///
    /// - request: `GET /api/v4/unified/accounts`, with the parameters of [`GetUnifiedAccounts`]
    ///   in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 150 requests per
    ///   10 seconds per account on each private endpoint that no other row names, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#unified-account>, the
    ///   operation that returns the unified account information.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_unified_accounts(
        &self,
        request: GetUnifiedAccounts,
    ) -> Result<Response<UnifiedAccount>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
