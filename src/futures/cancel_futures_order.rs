//! Cancels one order of the futures account: `DELETE /api/v4/futures/{settle}/orders/{order_id}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::enums::ActionMode;
use crate::futures::types::FuturesOrder;
use crate::futures::{self, Futures};
use crate::query::{Query, path_segment};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::CancelFuturesOrder),
    Method::DELETE,
    "/api/v4/futures/{settle}/orders/{order_id}",
    AuthKind::Signed,
);

/// The parameters of [`Futures::cancel_futures_order`].
///
/// A parameter that is not set is not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelFuturesOrder {
    order_id: String,
    action_mode: Option<ActionMode>,
}

impl CancelFuturesOrder {
    /// Cancels the order `order_id`.
    ///
    /// `order_id` is the id that Gate returned when it created the order, or the `text` that the
    /// user set on it. Gate states that an order that was cancelled without a fill cannot be found
    /// by its `text` 60 seconds after the cancel, and that an order that was filled in full or in
    /// part can be found by its `text` without a time limit. The client sends `order_id`
    /// percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(order_id: impl Into<String>) -> Self {
        Self {
            order_id: order_id.into(),
            action_mode: None,
        }
    }

    /// Sets how much of the order the answer carries. Gate's default is `FULL`, `RESULT` leaves
    /// out the clearing information, and `ACK` returns only the key fields of the order.
    #[must_use]
    pub fn action_mode(mut self, action_mode: ActionMode) -> Self {
        self.action_mode = Some(action_mode);
        self
    }

    fn path<T: Transport<EndpointId>>(&self, view: &Futures<'_, T>) -> String {
        view.settle_path(&ENDPOINT)
            .replace("{order_id}", &path_segment(&self.order_id))
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("action_mode", self.action_mode.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Cancels one open order of the futures account of the settlement currency of this view, and
    /// returns the order as Gate recorded it.
    ///
    /// - request: `DELETE /api/v4/futures/{settle}/orders/{order_id}`, with the order of
    ///   [`CancelFuturesOrder`] in the path and its other parameter in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   second per account for the cancellation of futures orders, one by one and in bulk
    ///   together, and [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that cancels a single order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. Gate states that a `text` used after those 60 seconds draws the label
    ///   [`Label::OrderNotFound`](crate::Label::OrderNotFound), `ORDER_NOT_FOUND`. The call
    ///   returns it as an error.
    pub async fn cancel_futures_order(
        &self,
        request: CancelFuturesOrder,
    ) -> Result<Response<FuturesOrder>, Error> {
        self.call(&ENDPOINT, &request.path(self), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
