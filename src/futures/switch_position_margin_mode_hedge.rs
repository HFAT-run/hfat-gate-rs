//! Switches the margin mode of one contract of an account in hedge mode:
//! `POST /api/v4/futures/{settle}/dual_comp/positions/cross_mode`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, SignError, Transport};
use serde::Serialize;

use crate::futures::enums::CrossMode;
use crate::futures::types::Position;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::SwitchPositionMarginModeHedge),
    Method::POST,
    "/api/v4/futures/{settle}/dual_comp/positions/cross_mode",
    AuthKind::Signed,
);

/// The parameters of [`Futures::switch_position_margin_mode_hedge`], sent as a JSON body.
///
/// The contract travels in the body and not in the path. An account in one-way mode switches
/// with [`SwitchPositionMarginMode`](super::SwitchPositionMarginMode). Gate documents the two
/// bodies as two request models with the same fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchPositionMarginModeHedge {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    mode: CrossMode,
    contract: String,
}

impl SwitchPositionMarginModeHedge {
    /// Switches the contract `contract`, for example `BTC_USDT`, to the margin mode `mode`.
    ///
    /// Gate requires both.
    #[must_use]
    pub fn new(contract: impl Into<String>, mode: CrossMode) -> Self {
        Self {
            body: Body {
                mode,
                contract: contract.into(),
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
    /// Switches the margin mode of one contract of the settlement currency of this view between
    /// isolated and cross, for an account in hedge mode, and returns the positions of the
    /// contract as Gate recorded them.
    ///
    /// Gate answers this route with an array of positions, and the route of an account in
    /// one-way mode with one position. The crate keeps the array as Gate sent it and checks
    /// neither its length nor its order.
    ///
    /// - request: `POST /api/v4/futures/{settle}/dual_comp/positions/cross_mode`, with the
    ///   parameters of [`SwitchPositionMarginModeHedge`] as a JSON body.
    /// - rate limit: Gate publishes no weight, and [`RateLimits`](crate::RateLimits) carries the
    ///   limit that the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that switches between cross and isolated margin modes under hedge
    ///   mode.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn switch_position_margin_mode_hedge(
        &self,
        request: SwitchPositionMarginModeHedge,
    ) -> Result<Response<Vec<Position>>, Error> {
        let body = request.body_bytes()?;
        self.call_with_body(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
