//! The isolated margin accounts of the user: `GET /api/v4/margin/user/account`.

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::margin::enums::MarginAccountType;
use crate::margin::{self, Margin};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Margin(margin::EndpointId::GetMarginUserAccount),
    Method::GET,
    "/api/v4/margin/user/account",
    AuthKind::Signed,
);

/// The parameters of [`Margin::get_margin_user_account`].
///
/// A parameter that is not set is not sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetMarginUserAccount {
    currency_pair: Option<String>,
}

impl GetMarginUserAccount {
    /// Asks for every isolated margin account of the user.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the account of one currency pair, for example `BTC_USDT`.
    #[must_use]
    pub fn currency_pair(mut self, currency_pair: impl Into<String>) -> Self {
        self.currency_pair = Some(currency_pair.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency_pair", self.currency_pair.as_ref());
        query
    }
}

/// The isolated margin account of one currency pair, an element of the answer of
/// [`Margin::get_margin_user_account`].
///
/// verify: the field names are those of the response table of the operation
/// `listMarginUserAccount` in the vendor's `OpenAPI` document
/// <https://github.com/gate/gateapi-go/blob/master/openapi.yaml>. Gate marks no field as
/// required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct MarginAccount {
    /// The currency pair of the account, for example `BTC_USDT`.
    pub currency_pair: Option<String>,
    /// The type of the account.
    pub account_type: Option<MarginAccountType>,
    /// Gate's "User's current market leverage multiplier".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub leverage: Option<Decimal>,
    /// Gate's "Whether the account is locked".
    pub locked: Option<bool>,
    /// Gate marks this field as deprecated and still lists it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub risk: Option<Decimal>,
    /// Gate's "Current Maintenance Margin Rate of the account".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub mmr: Option<Decimal>,
    /// The side of the account in the base currency of the pair. Gate's `OpenAPI` document
    /// describes it in Chinese as the account information of the trading currency.
    pub base: Option<MarginAccountCurrency>,
    /// The side of the account in the quote currency of the pair. Gate's `OpenAPI` document
    /// describes it in Chinese as the account information of the quote currency.
    pub quote: Option<MarginAccountCurrency>,
}

/// One currency side of a [`MarginAccount`], in `base` and `quote`.
///
/// verify: the field names are those of the objects `base` and `quote` of the operation
/// `listMarginUserAccount` in the vendor's `OpenAPI` document, which gives both the same shape.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct MarginAccountCurrency {
    /// Gate's "Currency name".
    pub currency: Option<String>,
    /// Gate's "Amount available for margin trading, available = margin + borrowed". The amount
    /// includes the borrowed funds.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub available: Option<Decimal>,
    /// Gate's "Frozen funds, such as amounts already placed in margin market for order trading".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub locked: Option<Decimal>,
    /// Gate's "Borrowed funds".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub borrowed: Option<Decimal>,
    /// Gate's "Unpaid interest".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub interest: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Margin<'_, T> {
    /// Returns the isolated margin accounts of the user, one element per currency pair.
    ///
    /// Gate states that the route serves both the accounts with a risk ratio and the accounts
    /// with a maintenance margin rate.
    ///
    /// - request: `GET /api/v4/margin/user/account`, with the parameters of
    ///   [`GetMarginUserAccount`] in the query.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule has no row that names
    ///   this route. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the margin section, the
    ///   operation that queries the isolated margin account list of the user.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_margin_user_account(
        &self,
        request: GetMarginUserAccount,
    ) -> Result<Response<Vec<MarginAccount>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
