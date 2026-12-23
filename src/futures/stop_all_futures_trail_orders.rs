//! Stops the futures trail orders in one call:
//! `POST /api/v4/futures/{settle}/autoorder/v1/trail/stop_all`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, SignError, Transport};
use serde::Serialize;

use crate::futures::enums::TrailOrderPosition;
use crate::futures::types::TrailOrderListAnswer;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::StopAllFuturesTrailOrders),
    Method::POST,
    "/api/v4/futures/{settle}/autoorder/v1/trail/stop_all",
    AuthKind::Signed,
);

/// The trail orders that [`Futures::stop_all_futures_trail_orders`] stops.
///
/// Gate's table marks both parameters as optional. A request with neither stops every trail order
/// of the settlement currency of the view.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StopAllFuturesTrailOrders {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
struct Body {
    #[serde(skip_serializing_if = "Option::is_none")]
    contract: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    related_position: Option<TrailOrderPosition>,
}

impl StopAllFuturesTrailOrders {
    /// Stops every trail order of the settlement currency of the view.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stops the orders of one contract only, written like `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.body.contract = Some(contract.into());
        self
    }

    /// Stops the orders bound to one position only. Gate's text is "Associated position, if
    /// provided, only cancel orders associated with this position, 1-long, 2-short".
    #[must_use]
    pub fn related_position(mut self, related_position: TrailOrderPosition) -> Self {
        self.body.related_position = Some(related_position);
        self
    }

    fn body_bytes(&self) -> Result<Bytes, Error> {
        serde_json::to_vec(&self.body)
            .map(Bytes::from)
            .map_err(|error| Error::Sign(SignError::new(error)))
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Stops the trail orders of the settlement currency of this view that the request names, and
    /// returns them as Gate recorded them.
    ///
    /// - request: `POST /api/v4/futures/{settle}/autoorder/v1/trail/stop_all`, with the
    ///   parameters of [`StopAllFuturesTrailOrders`] as a JSON body, `{}` when none is set.
    /// - answer: the envelope is inferred, not recorded. Gate's document shows the answer as a
    ///   bare `{"orders": [...]}`. The list and the stop routes, which Gate's document also shows
    ///   bare, answered with the envelope (sourced 2026-10-30), so the answer type is
    ///   [`TrailOrderListAnswer`]. A bare answer is [`Error::Decode`](hfat_core::Error::Decode)
    ///   with `acceptance_stated` `false`, because nothing in it states the outcome.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   trail orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that terminates trail orders in batch.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code): Gate
    ///   answered a `code` other than `0`. Gate states no meaning for any such code, so the
    ///   outcome is unknown. Read the orders with [`Futures::list_futures_trail_orders`] to learn
    ///   which are still open.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn stop_all_futures_trail_orders(
        &self,
        request: StopAllFuturesTrailOrders,
    ) -> Result<Response<TrailOrderListAnswer>, Error> {
        let body = request.body_bytes()?;
        self.call_enveloped(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
