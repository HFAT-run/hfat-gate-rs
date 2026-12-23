//! Sets the position holding mode of the futures account:
//! `POST /api/v4/futures/{settle}/set_position_mode`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::enums::PositionMode;
use crate::futures::{self, Futures, FuturesAccount};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::SetPositionHoldingMode),
    Method::POST,
    "/api/v4/futures/{settle}/set_position_mode",
    AuthKind::Signed,
);

/// The parameter of [`Futures::set_position_holding_mode`].
///
/// Gate takes it in the query and the request has no body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetPositionHoldingMode {
    position_mode: PositionMode,
}

impl SetPositionHoldingMode {
    /// Sets the position holding mode to `position_mode`: `single` for one position per contract,
    /// `dual` for a long and a short position per contract, or `dual_plus`, Gate's "Split
    /// Position" mode.
    #[must_use]
    pub fn new(position_mode: PositionMode) -> Self {
        Self { position_mode }
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("position_mode", &self.position_mode);
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Sets the position holding mode of the futures account of the settlement currency of this
    /// view, and returns the futures account as Gate recorded it.
    ///
    /// Gate titles the route as the replacement of its `dual_mode` route, and it is the only route
    /// that reaches `dual_plus`. Read the mode from
    /// [`FuturesAccount::position_mode`] of the answer, because
    /// [`FuturesAccount::in_dual_mode`] does not tell `dual` from `dual_plus`.
    ///
    /// - precondition: Gate states that every position of the settlement currency must have no
    ///   holdings and no pending orders.
    /// - request: `POST /api/v4/futures/{settle}/set_position_mode`, with the mode of
    ///   [`SetPositionHoldingMode`] in the query. The request has no body, so the signature
    ///   hashes the empty body.
    /// - rate limit: Gate publishes no weight, and [`RateLimits`](crate::RateLimits) carries the
    ///   limit that the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that sets the position holding mode.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. Gate's label list has
    ///   [`Label::PositionHolding`](crate::Label::PositionHolding), "Operation forbidden with
    ///   holding position", and [`Label::OrderPending`](crate::Label::OrderPending), "Operation
    ///   forbidden with pending orders".
    pub async fn set_position_holding_mode(
        &self,
        request: SetPositionHoldingMode,
    ) -> Result<Response<FuturesAccount>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
