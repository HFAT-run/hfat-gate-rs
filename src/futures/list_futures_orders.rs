//! The orders of the futures account: `GET /api/v4/futures/{settle}/orders`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::FuturesOrder;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::ListFuturesOrders),
    Method::GET,
    "/api/v4/futures/{settle}/orders",
    AuthKind::Signed,
);

/// The parameters of [`Futures::list_futures_orders`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListFuturesOrders {
    contract: Option<String>,
    status: String,
    limit: Option<u32>,
    offset: Option<u32>,
    last_id: Option<String>,
}

impl ListFuturesOrders {
    /// Asks for the orders in the state `status`, of every contract of the settlement currency.
    ///
    /// values: `status` is `open` for the orders that wait to be filled, or `finished` for the
    /// orders that are filled or cancelled.
    #[must_use]
    pub fn new(status: impl Into<String>) -> Self {
        Self {
            contract: None,
            status: status.into(),
            limit: None,
            offset: None,
            last_id: None,
        }
    }

    /// Asks for the orders of one contract, for example `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    /// Sets the largest number of orders in one answer. Gate's default is 100.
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

    /// Sets the id of the last order of the previous list, as the start of the next list.
    ///
    /// Gate states that a custom id works only while the order is open and within one hour after
    /// it is filled or cancelled, and that after that only the order id works.
    #[must_use]
    pub fn last_id(mut self, last_id: impl Into<String>) -> Self {
        self.last_id = Some(last_id.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push("status", &self.status);
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query.push_option("last_id", self.last_id.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the open or the finished orders of the futures account of the settlement currency
    /// of this view.
    ///
    /// Gate states that by default the route returns only the orders of the past 6 months, and it
    /// points to [`Futures::get_orders_with_time_range`] for a longer period.
    ///
    /// - request: `GET /api/v4/futures/{settle}/orders`, with the parameters of
    ///   [`ListFuturesOrders`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists futures orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_futures_orders(
        &self,
        request: ListFuturesOrders,
    ) -> Result<Response<Vec<FuturesOrder>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
