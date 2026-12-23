//! The fills of the futures account in a time range:
//! `GET /api/v4/futures/{settle}/my_trades_timerange`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport, WithRaw};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::TradeRole;
use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetMyTradesWithTimeRange),
    Method::GET,
    "/api/v4/futures/{settle}/my_trades_timerange",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_my_trades_with_time_range`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetMyTradesWithTimeRange {
    contract: Option<String>,
    from: Option<Duration>,
    to: Option<Duration>,
    limit: Option<u32>,
    offset: Option<u32>,
    role: Option<String>,
}

impl GetMyTradesWithTimeRange {
    /// Asks for the fills of every contract of the settlement currency.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the fills of one contract, for example `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds and drops a smaller remainder. Gate's text names no unit, and its example is
    /// in seconds.
    ///
    /// Gate states that without it the start is the one that [`to`](Self::to) and
    /// [`limit`](Self::limit) give. Gate refused a start older than 180 days with the label
    /// [`Label::InvalidParamValue`](crate::Label::InvalidParamValue), `INVALID_PARAM_VALUE`, and
    /// the message "from time exceeds 180-day limit" (sourced 2026-10-20).
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as it does for [`from`](Self::from), and drops a smaller remainder. Gate's
    /// default is the current time.
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    /// Sets the largest number of fills in one answer, from 1 to 1000. Gate's default is 100.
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

    /// Asks for the fills of one role of the account only.
    ///
    /// values: `maker`, `taker`.
    #[must_use]
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query.push_option("role", self.role.as_ref());
        query
    }
}

/// One fill of the futures account, an element of the answer of
/// [`Futures::get_my_trades_with_time_range`].
///
/// It is Gate's model `MyFuturesTradeTimeRange`, a different model from the
/// [`MyFuturesTrade`](super::MyFuturesTrade) of [`Futures::get_futures_my_trades`]. The id of the
/// fill is `trade_id` here.
///
/// - unit: `create_time` is seconds since 1970-01-01 UTC with a fraction, a price is in the quote
///   currency, and a size is a number of contracts.
///
/// verify: the field names are those of the vendor's model `MyFuturesTradeTimeRange`, the
/// response table of the operation that lists the personal trading records by time range on the
/// vendor's page <https://www.gate.com/docs/developers/apiv4/en/#futures>, which marks none of
/// them as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct MyFuturesTradeTimeRange {
    /// The id of the fill. Gate writes it as text, for example `"121234231"`, and the client
    /// reads the text and a bare number.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub trade_id: Option<u64>,
    /// The time of the fill.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The id of the order of the fill, the [`FuturesOrder::id`](crate::futures::types::FuturesOrder::id)
    /// of the order. Gate writes it as text, and the client reads the text and a bare number.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub order_id: Option<u64>,
    /// The size of the fill, positive on a buy and negative on a sell.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub size: Option<Decimal>,
    /// The part of the fill that closed a position. Gate's gloss is the one of
    /// [`MyFuturesTrade::close_size`](super::MyFuturesTrade::close_size).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub close_size: Option<Decimal>,
    /// The fill price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// Whether the account was the maker or the taker of the fill.
    pub role: Option<TradeRole>,
    /// The custom information of the order of the fill.
    pub text: Option<String>,
    /// The fee of the fill.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fee: Option<Decimal>,
    /// The points used to deduct the fee.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point_fee: Option<Decimal>,
    /// As for [`MyFuturesTrade::biz_info`](super::MyFuturesTrade::biz_info).
    pub biz_info: Option<String>,
    /// As for [`MyFuturesTrade::amend_text`](super::MyFuturesTrade::amend_text).
    pub amend_text: Option<String>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the fills of the futures account of the settlement currency of this view, in a
    /// time range.
    ///
    /// Gate points to this route for the fills older than the 6 months of
    /// [`Futures::get_futures_my_trades`], and its text states no limit of its own. The time limit
    /// that Gate's answers showed is at [`GetMyTradesWithTimeRange::from`].
    ///
    /// - request: `GET /api/v4/futures/{settle}/my_trades_timerange`, with the parameters of
    ///   [`GetMyTradesWithTimeRange`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists the personal trading records by time range.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. A start outside the range that Gate accepts draws the label
    ///   [`Label::InvalidParamValue`](crate::Label::InvalidParamValue), `INVALID_PARAM_VALUE`.
    pub async fn get_my_trades_with_time_range(
        &self,
        request: GetMyTradesWithTimeRange,
    ) -> Result<Response<Vec<MyFuturesTradeTimeRange>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }

    /// Returns the fills of [`Futures::get_my_trades_with_time_range`], each with the JSON text
    /// that Gate sent for it, for a program that keeps Gate's own record of each fill.
    ///
    /// The request, the rate limit and the errors are those of
    /// [`Futures::get_my_trades_with_time_range`]. The decoding rules of the text are at
    /// [`WithRaw`].
    ///
    /// # Errors
    ///
    /// - [`Error`]: as for [`Futures::get_my_trades_with_time_range`].
    pub async fn get_my_trades_with_time_range_with_raw(
        &self,
        request: GetMyTradesWithTimeRange,
    ) -> Result<Response<Vec<WithRaw<MyFuturesTradeTimeRange>>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
