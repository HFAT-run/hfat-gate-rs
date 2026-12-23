//! The fills of the futures account: `GET /api/v4/futures/{settle}/my_trades`.

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport, WithRaw};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::TradeRole;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesMyTrades),
    Method::GET,
    "/api/v4/futures/{settle}/my_trades",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_futures_my_trades`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetFuturesMyTrades {
    contract: Option<String>,
    order: Option<u64>,
    limit: Option<u32>,
    offset: Option<u32>,
    last_id: Option<String>,
}

impl GetFuturesMyTrades {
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

    /// Asks for the fills of one order, by its id.
    #[must_use]
    pub fn order(mut self, order: u64) -> Self {
        self.order = Some(order);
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

    /// Sets the id of a fill of a previous list, as the start of this list.
    ///
    /// Gate marks the parameter deprecated and points to
    /// [`Futures::get_my_trades_with_time_range`] to page through more fills.
    #[must_use]
    pub fn last_id(mut self, last_id: impl Into<String>) -> Self {
        self.last_id = Some(last_id.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push_option("order", self.order.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query.push_option("last_id", self.last_id.as_ref());
        query
    }
}

/// One fill of the futures account, an element of the answer of
/// [`Futures::get_futures_my_trades`].
///
/// - unit: `create_time` is seconds since 1970-01-01 UTC with a fraction, a price is in the quote
///   currency, and a size is a number of contracts.
///
/// verify: the field names are those of the vendor's model `MyFuturesTrade`, the response table
/// of the operation that lists the personal trading history on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>. Gate marks every field but
/// `close_size`, `text`, `point_fee` and `trade_value` as required. None is required here,
/// because the crate's tests hold no recorded answer of the route, and a required field that one
/// fill leaves out would fail every fill of a list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct MyFuturesTrade {
    /// The id of the fill.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The id of the order of the fill, the [`FuturesOrder::id`](crate::futures::types::FuturesOrder::id)
    /// of the order. Gate types it as text here, and the client reads the text and a bare number.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub order_id: Option<u64>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The size of the fill, positive on a buy and negative on a sell.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub size: Option<Decimal>,
    /// The fill price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// The fee of the fill.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fee: Option<Decimal>,
    /// Whether the account was the maker or the taker of the fill.
    pub role: Option<TradeRole>,
    /// The time of the fill.
    ///
    /// Gate types it as a number with a fraction, and its example writes `1514764800.123`. The
    /// client reads a number and text alike, and the fraction stays in the `Decimal`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The part of the fill that closed a position.
    ///
    /// Gate's gloss: `close_size` `0` with `size` above `0` opens a long position, and with `size`
    /// below `0` opens a short one. `close_size` above `0` with `size` above `0` closes a short
    /// position, and opens a long one with the rest when `size` is larger than `close_size`.
    /// `close_size` below `0` with `size` below `0` closes a long position, and opens a short one
    /// with the rest when `size` is below `close_size`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub close_size: Option<Decimal>,
    /// The custom information of the order of the fill.
    pub text: Option<String>,
    /// The points used to deduct the fee.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point_fee: Option<Decimal>,
    /// A key that Gate's table of the model does not list. A live answer carried a JSON string in
    /// it (sourced 2026-10-30), and Gate states no meaning for it.
    pub biz_info: Option<String>,
    /// A key that Gate's table of the model does not list. A live answer carried a JSON string in
    /// it (sourced 2026-10-30), and Gate states no meaning for it in this table.
    pub amend_text: Option<String>,
    /// The value of the fill.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub trade_value: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the fills of the futures account of the settlement currency of this view.
    ///
    /// Gate states that by default the route serves the fills of the past 6 months, and it
    /// points to [`Futures::get_my_trades_with_time_range`] for older ones.
    ///
    /// - request: `GET /api/v4/futures/{settle}/my_trades`, with the parameters of
    ///   [`GetFuturesMyTrades`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists the personal trading history.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_futures_my_trades(
        &self,
        request: GetFuturesMyTrades,
    ) -> Result<Response<Vec<MyFuturesTrade>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }

    /// Returns the fills of [`Futures::get_futures_my_trades`], each with the JSON text that Gate
    /// sent for it, for a program that keeps Gate's own record of each fill.
    ///
    /// The request, the rate limit and the errors are those of
    /// [`Futures::get_futures_my_trades`]. The decoding rules of the text are at [`WithRaw`].
    ///
    /// # Errors
    ///
    /// - [`Error`]: as for [`Futures::get_futures_my_trades`].
    pub async fn get_futures_my_trades_with_raw(
        &self,
        request: GetFuturesMyTrades,
    ) -> Result<Response<Vec<WithRaw<MyFuturesTrade>>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
