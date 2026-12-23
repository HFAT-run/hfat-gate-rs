//! Sets the leverage of one contract in a named margin mode:
//! `POST /api/v4/futures/{settle}/positions/{contract}/set_leverage`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;

use crate::futures::enums::{DualSide, PositionMarginMode};
use crate::futures::{self, ContractPosition, Futures};
use crate::query::{Query, path_segment};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::SetLeverageForMode),
    Method::POST,
    "/api/v4/futures/{settle}/positions/{contract}/set_leverage",
    AuthKind::Signed,
);

/// The parameters of [`Futures::set_leverage_for_mode`].
///
/// Gate takes them in the query and the request has no body. A parameter that is not set is not
/// sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetLeverageForMode {
    contract: String,
    leverage: Decimal,
    margin_mode: PositionMarginMode,
    dual_side: Option<DualSide>,
}

impl SetLeverageForMode {
    /// Sets the leverage of the contract `contract`, for example `BTC_USDT`, to `leverage` in the
    /// margin mode `margin_mode`.
    ///
    /// Gate requires both. `leverage` is the leverage multiple, sent as written, so `20` sends
    /// `leverage=20`. The client sends the contract percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(
        contract: impl Into<String>,
        leverage: Decimal,
        margin_mode: PositionMarginMode,
    ) -> Self {
        Self {
            contract: contract.into(),
            leverage,
            margin_mode,
            dual_side: None,
        }
    }

    /// Names the position of an account in hedge mode, long or short, whose leverage the request
    /// sets.
    #[must_use]
    pub fn dual_side(mut self, dual_side: DualSide) -> Self {
        self.dual_side = Some(dual_side);
        self
    }

    fn path<T: Transport<EndpointId>>(&self, view: &Futures<'_, T>) -> String {
        view.settle_path(&ENDPOINT)
            .replace("{contract}", &path_segment(&self.contract))
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("leverage", self.leverage);
        query.push("margin_mode", &self.margin_mode);
        query.push_option("dual_side", self.dual_side.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Sets the leverage of one contract of the settlement currency of this view in the margin
    /// mode that the request names, and returns the position as Gate recorded it.
    ///
    /// Gate states that the route names the margin mode explicitly, while its older leverage route
    /// infers the mode from the field that the caller fills.
    ///
    /// The answer is a [`ContractPosition`]: one [`Position`](crate::futures::types::Position)
    /// for an account in one-way mode, or the array of the long and the short position for an
    /// account in hedge mode. Gate's schema names one `Position` for this route and states no
    /// other shape, and a write on an account in hedge mode was answered with an array of two
    /// positions (sourced 2026-09-01). The answer decodes both shapes.
    ///
    /// - request: `POST /api/v4/futures/{settle}/positions/{contract}/set_leverage`, with the
    ///   contract of [`SetLeverageForMode`] in the path and its other parameters in the query.
    ///   The request has no body, so the signature hashes the empty body.
    /// - rate limit: Gate publishes no weight, and [`RateLimits`](crate::RateLimits) carries the
    ///   limit that the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that updates the leverage for a specified mode.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. Gate's label list has
    ///   [`Label::LeverageTooHigh`](crate::Label::LeverageTooHigh), "leverage too high", and
    ///   [`Label::LeverageTooLow`](crate::Label::LeverageTooLow), "leverage too low".
    pub async fn set_leverage_for_mode(
        &self,
        request: SetLeverageForMode,
    ) -> Result<Response<ContractPosition>, Error> {
        self.call(&ENDPOINT, &request.path(self), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
