//! Stops one futures trail order: `POST /api/v4/futures/{settle}/autoorder/v1/trail/stop`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, SignError, Transport};
use serde::Serialize;

use crate::futures::types::TrailOrderDetailResponse;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::StopFuturesTrailOrder),
    Method::POST,
    "/api/v4/futures/{settle}/autoorder/v1/trail/stop",
    AuthKind::Signed,
);

/// The order that [`Futures::stop_futures_trail_order`] stops, named by its id or by its custom
/// id.
///
/// Gate's table marks both parameters as optional and states "if ID is specified, text is not
/// needed", so each constructor sends one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopFuturesTrailOrder {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

impl StopFuturesTrailOrder {
    /// Stops the trail order `id`, the id that
    /// [`Futures::create_futures_trail_order`] returned.
    #[must_use]
    pub fn by_id(id: u64) -> Self {
        Self {
            body: Body {
                id: Some(id),
                text: None,
            },
        }
    }

    /// Stops the trail order whose custom id is `text`. Gate's text is "if ID is not specified,
    /// terminate based on `user_id` and text".
    #[must_use]
    pub fn by_text(text: impl Into<String>) -> Self {
        Self {
            body: Body {
                id: None,
                text: Some(text.into()),
            },
        }
    }

    fn body_bytes(&self) -> Result<Bytes, Error> {
        serde_json::to_vec(&self.body)
            .map(Bytes::from)
            .map_err(|error| Error::Sign(SignError::new(error)))
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Stops one trail order of the settlement currency of this view, and returns it as Gate
    /// recorded it.
    ///
    /// - request: `POST /api/v4/futures/{settle}/autoorder/v1/trail/stop`, with the parameter of
    ///   [`StopFuturesTrailOrder`] as a JSON body.
    /// - answer: Gate's envelope, whose `code` states the outcome. Gate answered a second stop of
    ///   one order with HTTP 200, `code` `-1` and the message "Failed to terminate"
    ///   (sourced 2026-10-30).
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   trail orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that terminates a trail order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code): Gate
    ///   answered a `code` other than `0`. Gate states no meaning for any such code, so the
    ///   outcome is unknown. Read the order with [`Futures::get_futures_trail_order_detail`] to
    ///   learn whether it is still open.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn stop_futures_trail_order(
        &self,
        request: StopFuturesTrailOrder,
    ) -> Result<Response<TrailOrderDetailResponse>, Error> {
        let body = request.body_bytes()?;
        self.call_enveloped(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
