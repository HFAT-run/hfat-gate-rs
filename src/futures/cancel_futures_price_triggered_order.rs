//! Cancels one price-triggered order of the futures account:
//! `DELETE /api/v4/futures/{settle}/price_orders/{order_id}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::FuturesPriceTriggeredOrder;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::CancelFuturesPriceTriggeredOrder),
    Method::DELETE,
    "/api/v4/futures/{settle}/price_orders/{order_id}",
    AuthKind::Signed,
);

/// The parameters of [`Futures::cancel_futures_price_triggered_order`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelFuturesPriceTriggeredOrder {
    order_id: u64,
}

impl CancelFuturesPriceTriggeredOrder {
    /// Cancels the price-triggered order `order_id`, the id that
    /// [`Futures::create_futures_price_triggered_order`] returned.
    ///
    /// The id is a `u64`, because Gate types it as an integer and documents no lookup by `text`
    /// on this route.
    #[must_use]
    pub fn new(order_id: u64) -> Self {
        Self { order_id }
    }

    fn path<T: Transport<EndpointId>>(&self, view: &Futures<'_, T>) -> String {
        view.settle_path(&ENDPOINT)
            .replace("{order_id}", &self.order_id.to_string())
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Cancels one price-triggered order of the futures account of the settlement currency of
    /// this view and returns it.
    ///
    /// - request: `DELETE /api/v4/futures/{settle}/price_orders/{order_id}`, with the id of
    ///   [`CancelFuturesPriceTriggeredOrder`] in the path.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that cancels a single auto order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn cancel_futures_price_triggered_order(
        &self,
        request: CancelFuturesPriceTriggeredOrder,
    ) -> Result<Response<FuturesPriceTriggeredOrder>, Error> {
        self.call(&ENDPOINT, &request.path(self), Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
