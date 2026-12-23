//! The price-triggered orders of the futures account:
//! `GET /api/v4/futures/{settle}/price_orders`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::enums::OrderStatus;
use crate::futures::types::FuturesPriceTriggeredOrder;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::ListFuturesPriceTriggeredOrders),
    Method::GET,
    "/api/v4/futures/{settle}/price_orders",
    AuthKind::Signed,
);

/// The parameters of [`Futures::list_futures_price_triggered_orders`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListFuturesPriceTriggeredOrders {
    status: OrderStatus,
    contract: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl ListFuturesPriceTriggeredOrders {
    /// Asks for the price-triggered orders in the state `status`, `open` or `finished`, which
    /// Gate requires.
    #[must_use]
    pub fn new(status: OrderStatus) -> Self {
        Self {
            status,
            contract: None,
            limit: None,
            offset: None,
        }
    }

    /// Asks for the orders of one contract only, written like `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    /// Sets the number of orders to return, from 1. Gate's default is 100.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the offset in the list, from 0. Gate's default is 0.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("status", &self.status);
        query.push_option("contract", self.contract.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the price-triggered orders of the futures account of the settlement currency of
    /// this view, running or finished.
    ///
    /// - request: `GET /api/v4/futures/{settle}/price_orders`, with the parameters of
    ///   [`ListFuturesPriceTriggeredOrders`] in the query.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that queries the list of auto orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_futures_price_triggered_orders(
        &self,
        request: ListFuturesPriceTriggeredOrders,
    ) -> Result<Response<Vec<FuturesPriceTriggeredOrder>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
