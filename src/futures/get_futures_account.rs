//! The futures account of one settlement currency: `GET /api/v4/futures/{settle}/accounts`.

use hfat_core::http::Method;
use hfat_core::lenient::{decimal_from_str_or_number, option_decimal_from_str_or_number};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{AccountMarginMode, MarginModeName, PositionMode};
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesAccount),
    Method::GET,
    "/api/v4/futures/{settle}/accounts",
    AuthKind::Signed,
);

/// The futures account of one settlement currency, the answer of
/// [`Futures::get_futures_account`].
///
/// - unit: an amount is in the settlement currency, and a rate is a fraction.
///
/// On a unified account, [`available`](Self::available) is the pool of the unified account and
/// [`total`](Self::total) is the balance of the classic futures account, so the two report
/// different pools (sourced 2026-10-28).
///
/// verify: the field names are those of the vendor's model `FuturesAccount`, the response table of
/// the operation that queries the futures account on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>. Gate also marks `user`, `currency`,
/// `position_margin`, `order_margin`, `unrealised_pnl`, `in_dual_mode` and `position_mode` as
/// required. Only `total` and `available` are required here, because they are the fields that a
/// recorded answer carried, and Gate's answers can leave out `in_dual_mode` and `position_mode`
/// (sourced 2026-10-28).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesAccount {
    /// The user id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user: Option<u64>,
    /// The settlement currency, for example `USDT`.
    pub currency: Option<String>,
    /// The balance of the classic futures account. Gate states that it is the sum of all
    /// historical fund flows, without the unrealised profit and loss of the positions:
    /// `total = SUM(history_dnw, history_pnl, history_fee, history_refr, history_fund)`.
    ///
    /// On a unified account the flows also hold [`cross_settle`](FuturesAccountHistory::cross_settle)
    /// of [`history`](Self::history), which Gate's formula leaves out. The field then reads near
    /// zero while [`available`](Self::available) holds the pool (sourced 2026-08-25).
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub total: Decimal,
    /// The amount available. On a unified account it is the pool of the unified account.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub available: Decimal,
    /// The margin of the positions. Gate marks the field "Deprecated 2026-Q1".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub position_margin: Option<Decimal>,
    /// The initial margin of all open orders.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub order_margin: Option<Decimal>,
    /// The unrealised profit and loss.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub unrealised_pnl: Option<Decimal>,
    /// Whether the account is in dual mode.
    ///
    /// none: Gate's answers can leave out both this field and
    /// [`position_mode`](Self::position_mode), and the position mode is then unknown (sourced
    /// 2026-10-28).
    pub in_dual_mode: Option<bool>,
    /// The position mode of the account.
    ///
    /// none: as for [`in_dual_mode`](Self::in_dual_mode).
    pub position_mode: Option<PositionMode>,
    /// Gate marks the field "Deprecated 2026-Q1".
    pub enable_evolved_classic: Option<bool>,
    /// The margin mode of the account, as a number.
    pub margin_mode: Option<AccountMarginMode>,
    /// The margin mode of the account, as text. Gate's table of the account does not list the
    /// field, and its answers carried it (sourced 2026-08-25).
    pub margin_mode_name: Option<MarginModeName>,
    /// Whether the account computes the maintenance margin in tiers.
    pub enable_tiered_mm: Option<bool>,
    /// Whether the account supports the Split Position mode, [`PositionMode::DualPlus`].
    pub enable_dual_plus: Option<bool>,
    /// Whether the portfolio margin mode of the account is enabled.
    pub enable_credit: Option<bool>,
    /// The amount of the point card.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point: Option<Decimal>,
    /// The bonus.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub bonus: Option<Decimal>,
    /// A field that Gate's table of the account does not list and that Gate's text does not
    /// gloss. A live answer carried it as decimal text (sourced 2026-10-30).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_dividend: Option<Decimal>,
    /// The initial margin of the positions, in the unified account mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub position_initial_margin: Option<Decimal>,
    /// The maintenance margin of the positions, in the new classic margin mode and in the unified
    /// account mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub maintenance_margin: Option<Decimal>,
    /// The margin of the isolated positions, in the new classic margin mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub isolated_position_margin: Option<Decimal>,
    /// The margin of the cross margin orders, in the new classic margin mode.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_order_margin: Option<Decimal>,
    /// The initial margin of cross margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_initial_margin: Option<Decimal>,
    /// The maintenance margin of cross margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_maintenance_margin: Option<Decimal>,
    /// The unrealised profit and loss of cross margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_unrealised_pnl: Option<Decimal>,
    /// The amount available to cross margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_available: Option<Decimal>,
    /// The margin balance of cross margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_margin_balance: Option<Decimal>,
    /// The maintenance margin rate of cross margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_mmr: Option<Decimal>,
    /// The initial margin rate of cross margin.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_imr: Option<Decimal>,
    /// Gate marks the field deprecated.
    pub enable_new_dual_mode: Option<bool>,
    /// The lifetime statistics of the account.
    pub history: Option<FuturesAccountHistory>,
    /// A field that Gate's table of the account does not list and that Gate's text does not
    /// gloss. Gate's answers carried it as the text `"0"` (sourced 2026-08-25).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub position_voucher_total: Option<Decimal>,
    /// A field that Gate's table of the account does not list and that Gate's text does not
    /// gloss for the account. Gate's answers carried it as a bare whole number (sourced
    /// 2026-08-25), and Gate states no unit, so it is a `Decimal`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub update_time: Option<Decimal>,
    /// As for [`update_time`](Self::update_time).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub update_id: Option<Decimal>,
}

/// The lifetime statistics of a [`FuturesAccount`], in `history`.
///
/// verify: the field names are those of `history` in the response table of the futures account
/// on the vendor's page <https://www.gate.com/docs/developers/apiv4/en/#futures>, which marks none
/// of them as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesAccountHistory {
    /// The total of the deposits and the withdrawals.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub dnw: Option<Decimal>,
    /// The total trading profit and loss.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl: Option<Decimal>,
    /// The total of the fees.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fee: Option<Decimal>,
    /// The total of the referrer rebates.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub refr: Option<Decimal>,
    /// The total of the funding costs.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fund: Option<Decimal>,
    /// The total of the point deposits and withdrawals.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point_dnw: Option<Decimal>,
    /// The total of the point fees.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point_fee: Option<Decimal>,
    /// The total of the point referrer rebates.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point_refr: Option<Decimal>,
    /// The total of the perpetual bonus transfers.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub bonus_dnw: Option<Decimal>,
    /// The total of the perpetual bonus deductions.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub bonus_offset: Option<Decimal>,
    /// Gate's "the value of profit settlement from the futures account to the spot account under
    /// Unified Account Mode". Gate states that a negative value settles from futures to spot, a
    /// positive one from spot to futures, and that the value is cumulative.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_settle: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the futures account of the settlement currency of this view: its balance, its
    /// margin, its position mode and its margin mode.
    ///
    /// - request: `GET /api/v4/futures/{settle}/accounts`, no parameters.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that queries the futures account.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. An account without a futures account in this settlement currency
    ///   draws the label [`Label::UserNotFound`](crate::Label::UserNotFound), `USER_NOT_FOUND`,
    ///   for example `btc` on an account that trades only `usdt`, or a settlement currency that a
    ///   unified account never funded (sourced 2026-10-28). The call returns it as an error and
    ///   not as an empty account.
    pub async fn get_futures_account(&self) -> Result<Response<FuturesAccount>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
