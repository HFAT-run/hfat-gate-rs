//! The orders of the futures account in a time range:
//! `GET /api/v4/futures/{settle}/orders_timerange`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{FinishAs, OrderStatus, PositionMarginMode, StpAct, TimeInForce};
use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetOrdersWithTimeRange),
    Method::GET,
    "/api/v4/futures/{settle}/orders_timerange",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_orders_with_time_range`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetOrdersWithTimeRange {
    contract: Option<String>,
    from: Option<Duration>,
    to: Option<Duration>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl GetOrdersWithTimeRange {
    /// Asks for the orders of every contract of the settlement currency.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the orders of one contract, for example `BTC_USDT`.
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

    /// Sets the largest number of orders in one answer, from 1 to 1000. Gate's default is 100.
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

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query
    }
}

/// One futures order, an element of the answer of [`Futures::get_orders_with_time_range`].
///
/// It is Gate's model `FuturesOrderTimerange`, a different model from the
/// [`FuturesOrder`](crate::futures::types::FuturesOrder) of the other order reads. It has fewer
/// fields, and Gate types `update_time` and `finish_time` as text here.
///
/// - unit: a time is a count of seconds since 1970-01-01 UTC, a price is in the quote currency,
///   and `size`, `left` and `iceberg` are numbers of contracts.
///
/// `size` and `left` are signed: positive on a buy and negative on a sell. The filled size is
/// `|size - left|`. Gate states that a price of `0` with `tif` `ioc` is a market order.
///
/// verify: the field names are those of the vendor's model `FuturesOrderTimerange`, the response
/// table of the operation that lists futures orders by time range on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, and `order_value` and `trade_value`,
/// which the vendor's example prints. Gate marks `contract`, `size` and `price` as required, and
/// none of them is required here, because the crate's tests hold no recorded answer of the route,
/// and a required field that one order leaves out would fail every order of a list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesOrderTimerange {
    /// The id of the order. Gate writes it as a JSON integer, and it can exceed the integers that
    /// a 64-bit float holds exactly. The client also reads it from text.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The user id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user: Option<u64>,
    /// The time the order was created.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The time the order was last changed.
    ///
    /// Gate types it as text on this route. The client reads the text and a bare number.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub update_time: Option<Decimal>,
    /// The time the order finished.
    ///
    /// Gate types it as text on this route, its example prints a bare number, and its answers
    /// carried text (sourced 2026-10-20). The client reads both.
    ///
    /// none: Gate leaves the key out while the order is open.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub finish_time: Option<Decimal>,
    /// How the order finished.
    ///
    /// none: Gate leaves the key out while the order is open, so `None` says nothing about how
    /// the order ends.
    pub finish_as: Option<FinishAs>,
    /// The state of the order.
    pub status: Option<OrderStatus>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The size of the order, positive on a buy and negative on a sell. Gate states that an
    /// order that closes a position carries `0`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub size: Option<Decimal>,
    /// The size that an iceberg order displays. Gate states that a normal order carries `0`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub iceberg: Option<Decimal>,
    /// The price of the order. A market order carries `0`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// Whether the order closes a position.
    pub is_close: Option<bool>,
    /// Whether the order only reduces a position.
    pub is_reduce_only: Option<bool>,
    /// Whether the order comes from a liquidation.
    pub is_liq: Option<bool>,
    /// The time in force of the order.
    pub tif: Option<TimeInForce>,
    /// The size left to fill, with the sign of [`size`](Self::size).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub left: Option<Decimal>,
    /// The fill price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fill_price: Option<Decimal>,
    /// The custom information of the order. A value that the user set starts with `t-`, and
    /// Gate's reserved values are those of [`FuturesOrder::text`](crate::futures::types::FuturesOrder::text).
    pub text: Option<String>,
    /// The taker fee rate.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub tkfr: Option<Decimal>,
    /// The maker fee rate.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub mkfr: Option<Decimal>,
    /// The user id of the referrer.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub refu: Option<u64>,
    /// The self-trade prevention group of the order.
    ///
    /// none: Gate states that an order outside every group carries `0`.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub stp_id: Option<u64>,
    /// The self-trade prevention action of the order.
    pub stp_act: Option<StpAct>,
    /// The custom data that the user remarked when amending the order.
    pub amend_text: Option<String>,
    /// A key that Gate's table of the model does not list. A live answer carried a JSON string in
    /// it (sourced 2026-10-30), and Gate states no meaning for it.
    ///
    /// Observed, and not documented by Gate: for an order sent with a Channel ID, the create answer
    /// carried `ch:<Channel ID>,` followed by more text in the same key of
    /// [`FuturesOrder::biz_info`](crate::futures::types::FuturesOrder::biz_info)
    /// (sourced 2026-11-09).
    pub biz_info: Option<String>,
    /// A key that Gate's table of the model does not list. A live answer carried a whole number
    /// in it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_id: Option<u64>,
    /// A key that Gate's table of the model does not list. A live answer carried decimal text in
    /// it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl: Option<Decimal>,
    /// As for [`pnl`](Self::pnl).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_margin: Option<Decimal>,
    /// A key that Gate's table of the model does not list. A live answer carried a JSON string in
    /// it (sourced 2026-10-30). Gate lists no value set for it in this table, so the crate keeps
    /// the text.
    pub bbo: Option<String>,
    /// A key that Gate's table of the model does not list. A live answer carried a whole number
    /// in it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub dual_type: Option<u64>,
    /// A key that Gate's table of the model does not list. A live answer carried decimal text in
    /// it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub leverage: Option<Decimal>,
    /// The largest slippage of a market order. Gate states that without it the setting of the
    /// contract applies.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub market_order_slip_ratio: Option<Decimal>,
    /// The margin mode of the position. Gate states that the field is passed only in the simple
    /// split position mode.
    pub pos_margin_mode: Option<PositionMarginMode>,
    /// The take-profit trigger price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub tpsl_tp_trigger_price: Option<Decimal>,
    /// The stop-loss trigger price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub tpsl_sl_trigger_price: Option<Decimal>,
    /// A value that Gate's table of the model does not list. Gate's example prints it, for
    /// example `64112.2099000000005`, with no gloss.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub order_value: Option<Decimal>,
    /// As for [`order_value`](Self::order_value).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub trade_value: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the orders of the futures account of the settlement currency of this view, in a
    /// time range.
    ///
    /// Gate points to this route for the orders older than the 6 months of
    /// [`Futures::list_futures_orders`], and its text states no limit of its own. The time limit
    /// that Gate's answers showed is at [`GetOrdersWithTimeRange::from`].
    ///
    /// - request: `GET /api/v4/futures/{settle}/orders_timerange`, with the parameters of
    ///   [`GetOrdersWithTimeRange`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists futures orders by time range.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. A start outside the range that Gate accepts draws the label
    ///   [`Label::InvalidParamValue`](crate::Label::InvalidParamValue), `INVALID_PARAM_VALUE`.
    pub async fn get_orders_with_time_range(
        &self,
        request: GetOrdersWithTimeRange,
    ) -> Result<Response<Vec<FuturesOrderTimerange>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
