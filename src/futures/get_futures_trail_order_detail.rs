//! One trail order of the futures account:
//! `GET /api/v4/futures/{settle}/autoorder/v1/trail/detail`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::TrailOrderDetailResponse;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesTrailOrderDetail),
    Method::GET,
    "/api/v4/futures/{settle}/autoorder/v1/trail/detail",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_futures_trail_order_detail`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetFuturesTrailOrderDetail {
    id: u64,
}

impl GetFuturesTrailOrderDetail {
    /// Asks for the trail order `id`, the id that [`Futures::create_futures_trail_order`]
    /// returned. Gate's table marks `id` as required and types it as an integer.
    #[must_use]
    pub fn new(id: u64) -> Self {
        Self { id }
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("id", self.id);
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns one trail order of the futures account of the settlement currency of this view.
    ///
    /// - request: `GET /api/v4/futures/{settle}/autoorder/v1/trail/detail`, with the id of
    ///   [`GetFuturesTrailOrderDetail`] in the query.
    /// - answer: Gate's envelope, whose `code` states the outcome.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   trail orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that gets the details of a trail order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code): Gate
    ///   answered a `code` other than `0`.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_futures_trail_order_detail(
        &self,
        request: GetFuturesTrailOrderDetail,
    ) -> Result<Response<TrailOrderDetailResponse>, Error> {
        self.call_enveloped(
            &ENDPOINT,
            &self.settle_path(&ENDPOINT),
            request.query(),
            Bytes::new(),
        )
        .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
