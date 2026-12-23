//! The orders of one currency pair of the spot account: `GET /api/v4/spot/orders`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::{Query, WholeSeconds};
use crate::spot::types::Order;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListSpotOrders),
    Method::GET,
    "/api/v4/spot/orders",
    AuthKind::Signed,
);

/// The parameters of [`Spot::list_spot_orders`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListSpotOrders {
    currency_pair: String,
    status: String,
    page: Option<u32>,
    limit: Option<u32>,
    account: Option<String>,
    from: Option<Duration>,
    to: Option<Duration>,
    side: Option<String>,
}

impl ListSpotOrders {
    /// Asks for the orders of `currency_pair`, written `BASE_QUOTE`, in the state `status`.
    ///
    /// values: `status` is `open` for the orders that wait to be filled, or `finished` for the
    /// orders that are filled or cancelled.
    ///
    /// Gate marks `currency_pair` as required, and its text says that it is optional for the
    /// finished orders. The client always sends it.
    #[must_use]
    pub fn new(currency_pair: impl Into<String>, status: impl Into<String>) -> Self {
        Self {
            currency_pair: currency_pair.into(),
            status: status.into(),
            page: None,
            limit: None,
            account: None,
            from: None,
            to: None,
            side: None,
        }
    }

    /// Sets the page number, from 1. Gate's default is 1.
    #[must_use]
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    /// Sets the number of orders to return. Gate's default is 100, and with the status `open` the
    /// maximum is 100.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Names the account to query. Gate's text names no value set for the parameter.
    #[must_use]
    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = Some(account.into());
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in whole seconds and drops a smaller remainder. Gate's text names no unit, and its example is in seconds.
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as it does for [`from`](Self::from), and drops a smaller remainder. Gate's default is the current time.
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    /// Asks for the orders of one side only, `buy` or `sell`. Gate returns both sides when it is
    /// not set.
    #[must_use]
    pub fn side(mut self, side: impl Into<String>) -> Self {
        self.side = Some(side.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("currency_pair", &self.currency_pair);
        query.push("status", &self.status);
        query.push_option("page", self.page.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("account", self.account.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query.push_option("side", self.side.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the orders of one currency pair of the spot account, open or finished.
    ///
    /// - request: `GET /api/v4/spot/orders`, with the parameters of [`ListSpotOrders`] in the
    ///   query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private spot endpoint, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that lists orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_spot_orders(
        &self,
        request: ListSpotOrders,
    ) -> Result<Response<Vec<Order>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
