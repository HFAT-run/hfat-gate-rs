//! Cancels one order of the spot account: `DELETE /api/v4/spot/orders/{order_id}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::{Query, path_segment};
use crate::spot::enums::ActionMode;
use crate::spot::types::Order;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::CancelSpotOrder),
    Method::DELETE,
    "/api/v4/spot/orders/{order_id}",
    AuthKind::Signed,
);

/// The parameters of [`Spot::cancel_spot_order`].
///
/// A parameter that is not set is not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelSpotOrder {
    order_id: String,
    currency_pair: String,
    account: Option<String>,
    action_mode: Option<ActionMode>,
}

impl CancelSpotOrder {
    /// Cancels the order `order_id` of the pair `currency_pair`, written `BASE_QUOTE`, for example
    /// `BTC_USDT`.
    ///
    /// `order_id` is the id that Gate returned when it created the order, or the `text` that the
    /// user set on it. Gate states that a custom id finds only an open order, and that only the
    /// order id finds an order that is filled or cancelled. The client sends `order_id`
    /// percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(order_id: impl Into<String>, currency_pair: impl Into<String>) -> Self {
        Self {
            order_id: order_id.into(),
            currency_pair: currency_pair.into(),
            account: None,
            action_mode: None,
        }
    }

    /// Names the account of the order. Gate's text names no value set for the parameter.
    #[must_use]
    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = Some(account.into());
        self
    }

    /// Sets how much of the order the answer carries. Gate's default is `FULL`, and `ACK` returns
    /// only the key fields of the order.
    #[must_use]
    pub fn action_mode(mut self, action_mode: ActionMode) -> Self {
        self.action_mode = Some(action_mode);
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
        query.push_option("action_mode", self.action_mode.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Cancels one open order of the spot account and returns the order as Gate recorded it.
    ///
    /// - request: `DELETE /api/v4/spot/orders/{order_id}`, with the order of
    ///   [`CancelSpotOrder`] in the path and its other parameters in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   second per account for the cancellation of one order and of a batch together, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that cancels a single order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. Gate's label list names `ORDER_NOT_FOUND` for an order that it does
    ///   not find, and states no HTTP status for it.
    pub async fn cancel_spot_order(
        &self,
        request: CancelSpotOrder,
    ) -> Result<Response<Order>, Error> {
        self.call(&ENDPOINT, &request.path(), request.query()).await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
