//! Cancels one price-triggered order of the spot account:
//! `DELETE /api/v4/spot/price_orders/{order_id}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::Query;
use crate::spot::types::SpotPriceTriggeredOrder;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::CancelSpotPriceTriggeredOrder),
    Method::DELETE,
    "/api/v4/spot/price_orders/{order_id}",
    AuthKind::Signed,
);

/// The parameters of [`Spot::cancel_spot_price_triggered_order`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelSpotPriceTriggeredOrder {
    order_id: u64,
}

impl CancelSpotPriceTriggeredOrder {
    /// Cancels the price-triggered order `order_id`, the id that
    /// [`Spot::create_spot_price_triggered_order`] returned.
    ///
    /// The id is a `u64`, as the answer carries it, because a price-triggered order and a spot
    /// order have ids of their own and the id of a spot order is text.
    #[must_use]
    pub fn new(order_id: u64) -> Self {
        Self { order_id }
    }

    fn path(&self) -> String {
        ENDPOINT
            .path_template
            .replace("{order_id}", &self.order_id.to_string())
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Cancels one price-triggered order of the spot account and returns it.
    ///
    /// - request: `DELETE /api/v4/spot/price_orders/{order_id}`, with the id of
    ///   [`CancelSpotPriceTriggeredOrder`] in the path.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that cancels a single price-triggered order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn cancel_spot_price_triggered_order(
        &self,
        request: CancelSpotPriceTriggeredOrder,
    ) -> Result<Response<SpotPriceTriggeredOrder>, Error> {
        self.call(&ENDPOINT, &request.path(), Query::new()).await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
