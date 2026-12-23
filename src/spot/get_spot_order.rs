//! One order of the spot account: `GET /api/v4/spot/orders/{order_id}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::{Query, path_segment};
use crate::spot::types::Order;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::GetSpotOrder),
    Method::GET,
    "/api/v4/spot/orders/{order_id}",
    AuthKind::Signed,
);

/// The parameters of [`Spot::get_spot_order`].
///
/// A parameter that is not set is not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetSpotOrder {
    order_id: String,
    currency_pair: String,
    account: Option<String>,
}

impl GetSpotOrder {
    /// Asks for the order `order_id` of the pair `currency_pair`, written `BASE_QUOTE`, for
    /// example `BTC_USDT`.
    ///
    /// `order_id` is the id that Gate returned when it created the order, or the `text` that the
    /// user set on it. Gate states that a custom id finds only an open order, and that only the
    /// order id finds an order that is filled or cancelled. The client sends `order_id`
    /// percent-encoded as one segment of the path.
    ///
    /// Gate marks `currency_pair` as required, and its text says that a filled order can be
    /// queried without it. The client always sends it.
    #[must_use]
    pub fn new(order_id: impl Into<String>, currency_pair: impl Into<String>) -> Self {
        Self {
            order_id: order_id.into(),
            currency_pair: currency_pair.into(),
            account: None,
        }
    }

    /// Names the account to query. Gate's text names no value set for the parameter, and by
    /// default Gate queries the spot, unified and isolated margin accounts.
    #[must_use]
    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = Some(account.into());
        self
    }

    fn path(&self) -> String {
        ENDPOINT
            .path_template
            .replace("{order_id}", &path_segment(&self.order_id))
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("currency_pair", &self.currency_pair);
        query.push_option("account", self.account.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns one order of the spot account.
    ///
    /// - request: `GET /api/v4/spot/orders/{order_id}`, with the order of [`GetSpotOrder`] in the
    ///   path and its other parameters in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private spot endpoint, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that queries the details of a single order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. Gate's label list names `ORDER_NOT_FOUND` for an order that it does
    ///   not find, and states no HTTP status for it.
    pub async fn get_spot_order(&self, request: GetSpotOrder) -> Result<Response<Order>, Error> {
        self.call(&ENDPOINT, &request.path(), request.query()).await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
