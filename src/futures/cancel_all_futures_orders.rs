//! Cancels every open order of the futures account that matches the parameters:
//! `DELETE /api/v4/futures/{settle}/orders`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::enums::{ActionMode, CancelSide};
use crate::futures::types::FuturesOrder;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::CancelAllFuturesOrders),
    Method::DELETE,
    "/api/v4/futures/{settle}/orders",
    AuthKind::Signed,
);

/// The parameters of [`Futures::cancel_all_futures_orders`].
///
/// A parameter that is not set is not sent. Gate states that a request without `contract` and
/// without `side` cancels the open orders of every contract on both sides, so
/// [`new`](Self::new) alone cancels every open order of the settlement currency of the view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancelAllFuturesOrders {
    contract: Option<String>,
    action_mode: Option<ActionMode>,
    side: Option<CancelSide>,
    exclude_reduce_only: Option<bool>,
    text: Option<String>,
}

impl CancelAllFuturesOrders {
    /// Cancels every open order of every contract, on both sides.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Cancels only the open orders of `contract`, written like `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    /// Sets how much of each order the answer carries. Gate's default is `FULL`, `RESULT` leaves
    /// out the clearing information, and `ACK` returns only the key fields of each order.
    #[must_use]
    pub fn action_mode(mut self, action_mode: ActionMode) -> Self {
        self.action_mode = Some(action_mode);
        self
    }

    /// Cancels only the buy orders, [`CancelSide::Bid`], or only the sell orders,
    /// [`CancelSide::Ask`]. Both sides are cancelled when the parameter is not set.
    #[must_use]
    pub fn side(mut self, side: CancelSide) -> Self {
        self.side = Some(side);
        self
    }

    /// Leaves the reduce-only orders open when `true`. Gate's default is `false`.
    #[must_use]
    pub fn exclude_reduce_only(mut self, exclude_reduce_only: bool) -> Self {
        self.exclude_reduce_only = Some(exclude_reduce_only);
        self
    }

    /// Sets the remark of the cancellation. Gate's text is "remark for order cancellation", and it
    /// states no rule for the value.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push_option("action_mode", self.action_mode.as_ref());
        query.push_option("side", self.side.as_ref());
        query.push_option("exclude_reduce_only", self.exclude_reduce_only.as_ref());
        query.push_option("text", self.text.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Cancels every open order of the futures account of the settlement currency of this view
    /// that matches [`CancelAllFuturesOrders`], and returns the cancelled orders.
    ///
    /// Gate states that an order cancelled without a fill cannot be read 10 minutes after the
    /// cancel, so the answer can be the only record of it.
    ///
    /// - request: `DELETE /api/v4/futures/{settle}/orders`, with the parameters of
    ///   [`CancelAllFuturesOrders`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   second per account for the cancellation of futures orders, one by one and in bulk
    ///   together, and does not name this route. [`RateLimits`](crate::RateLimits) carries what
    ///   the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that cancels all orders with the status `open`.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn cancel_all_futures_orders(
        &self,
        request: CancelAllFuturesOrders,
    ) -> Result<Response<Vec<FuturesOrder>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
