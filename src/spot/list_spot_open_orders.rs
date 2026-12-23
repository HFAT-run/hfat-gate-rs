//! The open orders of the spot account, grouped by currency pair:
//! `GET /api/v4/spot/open_orders`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};
use serde::Deserialize;

use crate::query::Query;
use crate::spot::types::Order;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListSpotOpenOrders),
    Method::GET,
    "/api/v4/spot/open_orders",
    AuthKind::Signed,
);

/// The parameters of [`Spot::list_spot_open_orders`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListSpotOpenOrders {
    page: Option<u32>,
    limit: Option<u32>,
    account: Option<String>,
}

impl ListSpotOpenOrders {
    /// Asks for the open orders of every currency pair that has one.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the page number, from 1. Gate's default is 1.
    ///
    /// Gate pages the orders inside each currency pair. It returns every pair that has an open
    /// order, whatever the page.
    #[must_use]
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    /// Sets the number of orders to return for each currency pair. Gate's default is 100, the
    /// minimum 1 and the maximum 100.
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

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("page", self.page.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("account", self.account.as_ref());
        query
    }
}

/// The open orders of one currency pair, an element of the answer of
/// [`Spot::list_spot_open_orders`].
///
/// verify: the field names are those of the response table of the operation that lists the open
/// orders on the vendor's page <https://www.gate.com/docs/developers/apiv4/en/>, the spot section,
/// whose `orders` are the spot order of the single-order operation. Gate marks all three fields as
/// required. `total` is an `Option`, because no recorded answer that the crate holds carries it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OpenOrders {
    /// The currency pair of the orders, written `BASE_QUOTE`.
    pub currency_pair: String,
    /// The number of open orders of the pair on this page, not across every page.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub total: Option<u64>,
    /// The open orders of the pair on this page.
    pub orders: Vec<Order>,
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the open orders of the spot account, one element for each currency pair that has
    /// an open order.
    ///
    /// - request: `GET /api/v4/spot/open_orders`, with the parameters of [`ListSpotOpenOrders`] in
    ///   the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private spot endpoint, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that lists all open orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_spot_open_orders(
        &self,
        request: ListSpotOpenOrders,
    ) -> Result<Response<Vec<OpenOrders>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
