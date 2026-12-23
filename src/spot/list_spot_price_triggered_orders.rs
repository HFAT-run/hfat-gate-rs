//! The price-triggered orders of the spot account: `GET /api/v4/spot/price_orders`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::Query;
use crate::spot::enums::{PriceOrderAccount, PriceOrderListStatus};
use crate::spot::types::SpotPriceTriggeredOrder;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListSpotPriceTriggeredOrders),
    Method::GET,
    "/api/v4/spot/price_orders",
    AuthKind::Signed,
);

/// The parameters of [`Spot::list_spot_price_triggered_orders`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListSpotPriceTriggeredOrders {
    status: PriceOrderListStatus,
    market: Option<String>,
    account: Option<PriceOrderAccount>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl ListSpotPriceTriggeredOrders {
    /// Asks for the price-triggered orders in the state `status`, which Gate requires.
    #[must_use]
    pub fn new(status: PriceOrderListStatus) -> Self {
        Self {
            status,
            market: None,
            account: None,
            limit: None,
            offset: None,
        }
    }

    /// Asks for the orders of one currency pair only, written `BASE_QUOTE`.
    #[must_use]
    pub fn market(mut self, market: impl Into<String>) -> Self {
        self.market = Some(market.into());
        self
    }

    /// Names the account to query. Gate states that a unified account must send `unified`.
    #[must_use]
    pub fn account(mut self, account: PriceOrderAccount) -> Self {
        self.account = Some(account);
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
        query.push_option("market", self.market.as_ref());
        query.push_option("account", self.account.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the price-triggered orders of the spot account, running or finished.
    ///
    /// - request: `GET /api/v4/spot/price_orders`, with the parameters of
    ///   [`ListSpotPriceTriggeredOrders`] in the query.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that lists the running price-triggered orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_spot_price_triggered_orders(
        &self,
        request: ListSpotPriceTriggeredOrders,
    ) -> Result<Response<Vec<SpotPriceTriggeredOrder>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
