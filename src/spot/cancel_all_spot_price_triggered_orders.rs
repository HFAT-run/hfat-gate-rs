//! Cancels the price-triggered orders of the spot account that match the parameters:
//! `DELETE /api/v4/spot/price_orders`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::Query;
use crate::spot::enums::PriceOrderAccount;
use crate::spot::types::SpotPriceTriggeredOrder;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::CancelAllSpotPriceTriggeredOrders),
    Method::DELETE,
    "/api/v4/spot/price_orders",
    AuthKind::Signed,
);

/// The parameters of [`Spot::cancel_all_spot_price_triggered_orders`].
///
/// A parameter that is not set is not sent. Gate's text does not say which orders a request
/// without `market` or without `account` cancels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancelAllSpotPriceTriggeredOrders {
    market: Option<String>,
    account: Option<PriceOrderAccount>,
}

impl CancelAllSpotPriceTriggeredOrders {
    /// A cancellation with no parameter.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Cancels only the orders of `market`, the currency pair written `BASE_QUOTE`.
    #[must_use]
    pub fn market(mut self, market: impl Into<String>) -> Self {
        self.market = Some(market.into());
        self
    }

    /// Names the account. Gate states that a unified account must send `unified`.
    #[must_use]
    pub fn account(mut self, account: PriceOrderAccount) -> Self {
        self.account = Some(account);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("market", self.market.as_ref());
        query.push_option("account", self.account.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Cancels the price-triggered orders that match the parameters and returns them.
    ///
    /// Gate states that the request is received and processed, and that the success of each
    /// cancellation is read from the returned list.
    ///
    /// - request: `DELETE /api/v4/spot/price_orders`, with the parameters of
    ///   [`CancelAllSpotPriceTriggeredOrders`] in the query.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that cancels all price-triggered orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn cancel_all_spot_price_triggered_orders(
        &self,
        request: CancelAllSpotPriceTriggeredOrders,
    ) -> Result<Response<Vec<SpotPriceTriggeredOrder>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
