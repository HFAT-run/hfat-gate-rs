//! The changes of the futures account balance: `GET /api/v4/futures/{settle}/account_book`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::lenient::{option_decimal_from_str_or_number, option_text_from_str_or_number};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::AccountBookType;
use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::ListFuturesAccountBook),
    Method::GET,
    "/api/v4/futures/{settle}/account_book",
    AuthKind::Signed,
);

/// The parameters of [`Futures::list_futures_account_book`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListFuturesAccountBook {
    contract: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
    from: Option<Duration>,
    to: Option<Duration>,
    r#type: Option<String>,
}

impl ListFuturesAccountBook {
    /// Asks for the changes of the futures account of the settlement currency.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the changes of one contract, for example `BTC_USDT`.
    ///
    /// Gate states that only the records after 2023-10-30 can be filtered by the contract.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    /// Sets the largest number of records in one answer, from 1 to 1000. Gate's default is 100.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the offset of the list, from 0. Gate's default is 0.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as Gate's table requires, and drops a smaller remainder.
    ///
    /// Gate states that without it the start is the one that [`to`](Self::to) and
    /// [`limit`](Self::limit) give. Gate's text states no history depth. Gate refused a start
    /// older than 180 days with the label
    /// [`Label::InvalidParamValue`](crate::Label::InvalidParamValue), `INVALID_PARAM_VALUE`, and
    /// the message "from time exceeds 180-day limit" (sourced 2026-10-07).
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as Gate's table requires, and drops a smaller remainder. Gate's default is
    /// the current time.
    ///
    /// Gate's text states no largest range. Gate refused a range wider than 30 days with the
    /// label [`Label::InvalidParamValue`](crate::Label::InvalidParamValue),
    /// `INVALID_PARAM_VALUE`, and the message "time range can not exceed 30 days", and it
    /// accepted a range of exactly 30 days (sourced 2026-10-07).
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    /// Asks for the changes of one kind only.
    ///
    /// values: the tokens of [`AccountBookType`]. Gate types the parameter as free text.
    #[must_use]
    pub fn r#type(mut self, change_type: impl Into<String>) -> Self {
        self.r#type = Some(change_type.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query.push_option("type", self.r#type.as_ref());
        query
    }
}

/// One change of the futures account balance, an element of the answer of
/// [`Futures::list_futures_account_book`].
///
/// - unit: `time` is seconds since 1970-01-01 UTC with a fraction.
///
/// verify: the field names are those of the vendor's model `FuturesAccountBook`, the response
/// table of the operation that queries the futures account change history on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, which marks none of them as
/// required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesAccountBook {
    /// Gate's "Account change record ID". Gate writes it as text.
    pub id: Option<String>,
    /// Gate's "Change time". Gate writes it as a bare number with a fraction.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub time: Option<Decimal>,
    /// Gate's "Change amount".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub change: Option<Decimal>,
    /// Gate's "Balance after change".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub balance: Option<Decimal>,
    /// The kind of the change.
    pub r#type: Option<AccountBookType>,
    /// The contract of the change. Gate states that the field is only available for data after
    /// 2023-10-30.
    pub contract: Option<String>,
    /// Gate's "trade id", written as text. Gate does not state which kinds of change carry it.
    pub trade_id: Option<String>,
    /// Gate's "Comment".
    pub text: Option<String>,
    /// A key that Gate's table does not list. Live answers carried it as a JSON string or as a
    /// JSON integer, and the record of them does not say on which rows (sourced 2026-10-30). Gate
    /// states no meaning for it. It stays text, like [`id`](Self::id) and
    /// [`trade_id`](Self::trade_id), and both forms read as the same digits.
    #[serde(default, deserialize_with = "option_text_from_str_or_number")]
    pub update_id: Option<String>,
    /// A key that Gate's table does not list. A live answer carried a JSON string in it
    /// (sourced 2026-10-30), and Gate states no meaning for it.
    pub biz_info: Option<String>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the changes of the futures account balance of the settlement currency of this
    /// view: deposits and withdrawals, profit and loss, fees, rebates and funding.
    ///
    /// A time range that Gate refuses is an error and not an empty page. The limits that Gate's
    /// answers showed are at [`ListFuturesAccountBook::from`] and [`ListFuturesAccountBook::to`].
    ///
    /// - request: `GET /api/v4/futures/{settle}/account_book`, with the parameters of
    ///   [`ListFuturesAccountBook`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that queries the futures account change history.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. A time range outside the one that Gate accepts draws the label
    ///   [`Label::InvalidParamValue`](crate::Label::InvalidParamValue), `INVALID_PARAM_VALUE`.
    pub async fn list_futures_account_book(
        &self,
        request: ListFuturesAccountBook,
    ) -> Result<Response<Vec<FuturesAccountBook>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
