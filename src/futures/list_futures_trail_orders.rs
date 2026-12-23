//! The trail orders of the futures account:
//! `GET /api/v4/futures/{settle}/autoorder/v1/trail/list`.

use std::time::Duration;

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::enums::{TrailOrderPosition, TrailOrderReduceOnlyFilter, TrailOrderSortBy};
use crate::futures::types::TrailOrderListAnswer;
use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::ListFuturesTrailOrders),
    Method::GET,
    "/api/v4/futures/{settle}/autoorder/v1/trail/list",
    AuthKind::Signed,
);

/// The parameters of [`Futures::list_futures_trail_orders`].
///
/// Gate's table marks every parameter as optional. A parameter that is not set is not sent, and
/// Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListFuturesTrailOrders {
    contract: Option<String>,
    is_finished: Option<bool>,
    start_at: Option<Duration>,
    end_at: Option<Duration>,
    page_num: Option<u32>,
    page_size: Option<u32>,
    sort_by: Option<TrailOrderSortBy>,
    hide_cancel: Option<bool>,
    related_position: Option<TrailOrderPosition>,
    sort_by_trigger: Option<bool>,
    reduce_only: Option<TrailOrderReduceOnlyFilter>,
    side: Option<TrailOrderPosition>,
}

impl ListFuturesTrailOrders {
    /// Asks for the trail orders with Gate's defaults for every parameter.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the orders of one contract only, written like `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    /// Asks for the finished orders with `true`. Gate's text is "Whether historical order".
    ///
    /// The client sends the query parameter as `is_finished=true` or `is_finished=false`. Gate
    /// answered `is_finished=true` with HTTP 200 and the envelope `{"code": -1, "message":
    /// "Invalid request"}`, with the contract set and without it. That call returns
    /// [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code)
    /// (sourced 2026-10-30). The same list with the contract alone answered `code` `0`. The form
    /// that Gate accepts for the finished orders is not known.
    #[must_use]
    pub fn is_finished(mut self, is_finished: bool) -> Self {
        self.is_finished = Some(is_finished);
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds and drops a smaller remainder.
    ///
    /// Gate's table types it as an integer and states no unit, and it prints no example. Seconds
    /// is the unit of the other times of Gate's futures routes, and of the `_precise` times of a
    /// [`TrailOrder`](crate::futures::types::TrailOrder).
    #[must_use]
    pub fn start_at(mut self, since_epoch: Duration) -> Self {
        self.start_at = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as [`start_at`](Self::start_at) says.
    #[must_use]
    pub fn end_at(mut self, since_epoch: Duration) -> Self {
        self.end_at = Some(since_epoch);
        self
    }

    /// Sets the page, from 1. Gate's default is 1.
    #[must_use]
    pub fn page_num(mut self, page_num: u32) -> Self {
        self.page_num = Some(page_num);
        self
    }

    /// Sets the number of orders per page. Gate's default is 20.
    #[must_use]
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// Sets the sort field. Gate's default is the creation time.
    #[must_use]
    pub fn sort_by(mut self, sort_by: TrailOrderSortBy) -> Self {
        self.sort_by = Some(sort_by);
        self
    }

    /// Leaves out the cancelled orders with `true`. Gate's default is `false`.
    #[must_use]
    pub fn hide_cancel(mut self, hide_cancel: bool) -> Self {
        self.hide_cancel = Some(hide_cancel);
        self
    }

    /// Asks for the orders bound to one position only. Gate's text is "Associated position, if
    /// provided, only return orders associated with this position".
    #[must_use]
    pub fn related_position(mut self, related_position: TrailOrderPosition) -> Self {
        self.related_position = Some(related_position);
        self
    }

    /// Sorts by the trigger price and the activation price with `true`. Gate's text is "easy to
    /// trigger or activate first, only for current orders associated with positions", and Gate's
    /// default is `false`.
    #[must_use]
    pub fn sort_by_trigger(mut self, sort_by_trigger: bool) -> Self {
        self.sort_by_trigger = Some(sort_by_trigger);
        self
    }

    /// Asks for the orders that are reduce only, or for those that are not.
    #[must_use]
    pub fn reduce_only(mut self, reduce_only: TrailOrderReduceOnlyFilter) -> Self {
        self.reduce_only = Some(reduce_only);
        self
    }

    /// Asks for the orders of one direction only. Gate's text is "Direction, 1-long position,
    /// 2-short position".
    #[must_use]
    pub fn side(mut self, side: TrailOrderPosition) -> Self {
        self.side = Some(side);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push_option("is_finished", self.is_finished.as_ref());
        query.push_option("start_at", self.start_at.map(WholeSeconds).as_ref());
        query.push_option("end_at", self.end_at.map(WholeSeconds).as_ref());
        query.push_option("page_num", self.page_num.as_ref());
        query.push_option("page_size", self.page_size.as_ref());
        query.push_option("sort_by", self.sort_by.as_ref());
        query.push_option("hide_cancel", self.hide_cancel.as_ref());
        query.push_option("related_position", self.related_position.as_ref());
        query.push_option("sort_by_trigger", self.sort_by_trigger.as_ref());
        query.push_option("reduce_only", self.reduce_only.as_ref());
        query.push_option("side", self.side.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the trail orders of the futures account of the settlement currency of this view.
    ///
    /// - request: `GET /api/v4/futures/{settle}/autoorder/v1/trail/list`, with the parameters of
    ///   [`ListFuturesTrailOrders`] in the query.
    /// - answer: Gate's envelope, whose `code` states the outcome.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   trail orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists the trail orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code): Gate
    ///   answered a `code` other than `0`.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_futures_trail_orders(
        &self,
        request: ListFuturesTrailOrders,
    ) -> Result<Response<TrailOrderListAnswer>, Error> {
        self.call_enveloped(
            &ENDPOINT,
            &self.settle_path(&ENDPOINT),
            request.query(),
            Bytes::new(),
        )
        .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
