//! One order of the futures account: `GET /api/v4/futures/{settle}/orders/{order_id}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::FuturesOrder;
use crate::futures::{self, Futures};
use crate::query::{Query, path_segment};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesOrder),
    Method::GET,
    "/api/v4/futures/{settle}/orders/{order_id}",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_futures_order`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetFuturesOrder {
    order_id: String,
}

impl GetFuturesOrder {
    /// Asks for the order `order_id`.
    ///
    /// `order_id` is the id that Gate returned when it created the order, or the `text` that the
    /// user set on it. Gate states that an order that was cancelled without a fill cannot be
    /// queried by its `text` 60 seconds after the cancel, and that an order that was filled in
    /// full or in part can be queried by its `text` without a time limit. The client sends
    /// `order_id` percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(order_id: impl Into<String>) -> Self {
        Self {
            order_id: order_id.into(),
        }
    }

    fn path<T: Transport<EndpointId>>(&self, view: &Futures<'_, T>) -> String {
        view.settle_path(&ENDPOINT)
            .replace("{order_id}", &path_segment(&self.order_id))
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns one order of the futures account of the settlement currency of this view.
    ///
    /// - request: `GET /api/v4/futures/{settle}/orders/{order_id}`, with the order of
    ///   [`GetFuturesOrder`] in the path.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that queries a single order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. Gate states that a query by `text` after those 60 seconds draws the
    ///   label [`Label::OrderNotFound`](crate::Label::OrderNotFound), `ORDER_NOT_FOUND`. The call
    ///   returns it as an error.
    pub async fn get_futures_order(
        &self,
        request: GetFuturesOrder,
    ) -> Result<Response<FuturesOrder>, Error> {
        self.call(&ENDPOINT, &request.path(self), Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
