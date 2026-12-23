//! The estimated value of every account of the user: `GET /api/v4/wallet/total_balance`.

use std::collections::BTreeMap;

use hfat_core::http::Method;
use hfat_core::lenient::{
    ExactAmount, option_decimal_from_str_or_number, option_exact_amount_from_str_or_number,
};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::query::Query;
use crate::wallet::{self, Wallet};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Wallet(wallet::EndpointId::GetWalletTotalBalance),
    Method::GET,
    "/api/v4/wallet/total_balance",
    AuthKind::Signed,
);

/// The parameters of [`Wallet::get_wallet_total_balance`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetWalletTotalBalance {
    currency: Option<String>,
}

impl GetWalletTotalBalance {
    /// Asks for the estimated value of every account, in Gate's default currency `USDT`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the currency into which Gate converts the values.
    ///
    /// - values: Gate lists `BTC`, `CNY`, `USD` and `USDT`, and `USDT` is its default.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency", self.currency.as_ref());
        query
    }
}

/// The estimated value of the accounts of the user, the answer of
/// [`Wallet::get_wallet_total_balance`].
///
/// Gate states that the values are estimates, that the exchange rates and the balances can be
/// cached for up to one minute, and that a real-time figure comes from the balance route of each
/// account, such as `GET /api/v4/spot/accounts`.
///
/// Every amount in the answer is an [`AccountBalance`] amount. See [`AccountBalance::amount`] for
/// the amounts that no `Decimal` holds.
///
/// verify: the field names are those of the response table of the operation `getTotalBalance` in
/// the vendor's `OpenAPI` document <https://github.com/gate/gateapi-go/blob/master/openapi.yaml>.
/// Gate marks no field as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TotalBalance {
    /// The value of every account together, converted to the requested currency.
    pub total: Option<AccountBalance>,
    /// The value of each account, keyed by the name of the account, for example `spot`,
    /// `futures` or `margin`.
    ///
    /// - values: Gate lists `cross_margin`, `spot`, `finance`, `margin`, `quant`, `futures`,
    ///   `delivery`, `warrant`, `cbbc`, `meme_box`, `options` and `payment`. A recorded answer
    ///   also carried `cfd`, `event_contract`, `pre_ipos` and `tradfi_spot`, and lacked
    ///   `cross_margin`, `warrant` and `cbbc` (sourced 2026-09-28).
    /// - none: an account that is not a key is an account that Gate did not report, never an
    ///   account with a value of zero.
    pub details: Option<BTreeMap<String, AccountBalance>>,
}

/// The value of one account, or of all of them, in [`TotalBalance`].
///
/// verify: the field names other than `total` are those of the objects `total` and `details` of
/// the operation `getTotalBalance` in the vendor's `OpenAPI` document, which gives both the same
/// shape.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AccountBalance {
    /// Gate's "Account total balance amount", in `currency`.
    ///
    /// Gate's own example prints amounts with up to 40 significant digits, for example
    /// `42264489969935775.5160259954878034182418`, which no [`Decimal`] holds without rounding.
    /// Such an amount is [`ExactAmount::BeyondDecimal`] with Gate's text unchanged, and every
    /// other amount is [`ExactAmount::Decimal`].
    #[serde(default, deserialize_with = "option_exact_amount_from_str_or_number")]
    pub amount: Option<ExactAmount>,
    /// The currency of the values.
    ///
    /// - values: Gate lists `BTC`, `CNY`, `USD` and `USDT`.
    pub currency: Option<String>,
    /// The unrealised profit and loss.
    ///
    /// none: Gate states that the field appears only in the futures, options and delivery
    /// accounts and in the total.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub unrealised_pnl: Option<Decimal>,
    /// The borrowed amount.
    ///
    /// none: Gate states that the field appears only in the margin and cross margin accounts.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub borrowed: Option<Decimal>,
    /// A key that neither the response table of Gate's documentation nor the vendor's `OpenAPI`
    /// document lists. An answer carried it inside `details.quant`, on an account in the unified
    /// account mode `single_currency` (sourced 2026-09-28). The type of its value was not recorded,
    /// so the field holds the JSON value as Gate sent it.
    ///
    /// - none: Gate did not send the key, or sent `null`.
    pub total: Option<serde_json::Value>,
}

impl<T: Transport<EndpointId>> Wallet<'_, T> {
    /// Returns the estimated value of every account of the user, converted to one currency, and
    /// the value of each account.
    ///
    /// - request: `GET /api/v4/wallet/total_balance`, with the parameters of
    ///   [`GetWalletTotalBalance`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 80 requests per
    ///   10 seconds per account on this endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the wallet section, the
    ///   operation that queries the personal account totals.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_wallet_total_balance(
        &self,
        request: GetWalletTotalBalance,
    ) -> Result<Response<TotalBalance>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
