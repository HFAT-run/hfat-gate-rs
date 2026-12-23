//! Cancels the price-triggered orders of the futures account that match the parameters:
//! `DELETE /api/v4/futures/{settle}/price_orders`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::FuturesPriceTriggeredOrder;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::CancelAllFuturesPriceTriggeredOrders),
    Method::DELETE,
    "/api/v4/futures/{settle}/price_orders",
    AuthKind::Signed,
);

/// The parameters of [`Futures::cancel_all_futures_price_triggered_orders`].
///
/// A parameter that is not set is not sent. Gate's text does not say which orders a request
/// without `contract` cancels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancelAllFuturesPriceTriggeredOrders {
    contract: Option<String>,
}

impl CancelAllFuturesPriceTriggeredOrders {
    /// A cancellation with no parameter.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Cancels only the orders of `contract`, written like `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Cancels the price-triggered orders of the futures account of the settlement currency of
    /// this view that match the parameters, and returns them.
    ///
    /// Gate states that the request is received and processed, and that the success of each
    /// cancellation is read from the returned list.
    ///
    /// - request: `DELETE /api/v4/futures/{settle}/price_orders`, with the parameters of
    ///   [`CancelAllFuturesPriceTriggeredOrders`] in the query.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that cancels all auto orders.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn cancel_all_futures_price_triggered_orders(
        &self,
        request: CancelAllFuturesPriceTriggeredOrders,
    ) -> Result<Response<Vec<FuturesPriceTriggeredOrder>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
