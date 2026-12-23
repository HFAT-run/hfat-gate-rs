//! The leverage of one contract in a named margin mode:
//! `GET /api/v4/futures/{settle}/get_leverage/{contract}`.

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{DualSide, PositionMarginMode};
use crate::futures::{self, Futures};
use crate::query::{Query, path_segment};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetLeverageForMode),
    Method::GET,
    "/api/v4/futures/{settle}/get_leverage/{contract}",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_leverage_for_mode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetLeverageForMode {
    contract: String,
    pos_margin_mode: PositionMarginMode,
    dual_side: DualSide,
}

impl GetLeverageForMode {
    /// Asks for the leverage of the contract `contract`, for example `BTC_USDT`, in the margin
    /// mode `pos_margin_mode`, for the position `dual_side`.
    ///
    /// Gate marks both parameters as required. Its table also describes `pos_margin_mode` as
    /// "required for split position mode", and it does not say what the route does with either
    /// parameter in another position mode. The client sends the contract percent-encoded as one
    /// segment of the path.
    #[must_use]
    pub fn new(
        contract: impl Into<String>,
        pos_margin_mode: PositionMarginMode,
        dual_side: DualSide,
    ) -> Self {
        Self {
            contract: contract.into(),
            pos_margin_mode,
            dual_side,
        }
    }

    fn path<T: Transport<EndpointId>>(&self, view: &Futures<'_, T>) -> String {
        view.settle_path(&ENDPOINT)
            .replace("{contract}", &path_segment(&self.contract))
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("pos_margin_mode", &self.pos_margin_mode);
        query.push("dual_side", &self.dual_side);
        query
    }
}

/// The leverage of one contract in one margin mode, the answer of
/// [`Futures::get_leverage_for_mode`].
///
/// verify: the field is the one of the vendor's model `FuturesLeverage`, the response table of
/// the operation that gets the leverage for a specified mode on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>. Gate marks `Lever` as required. It is
/// an `Option` here until a recorded answer carries it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesLeverage {
    /// The leverage multiple, in the key `Lever`.
    ///
    /// Gate's table writes the key with a capital letter, and the client reads the key as Gate's
    /// table writes it.
    #[serde(
        rename = "Lever",
        default,
        deserialize_with = "option_decimal_from_str_or_number"
    )]
    pub lever: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the leverage of one contract of the settlement currency of this view in the margin
    /// mode and for the position that the request names.
    ///
    /// - request: `GET /api/v4/futures/{settle}/get_leverage/{contract}`, with the contract of
    ///   [`GetLeverageForMode`] in the path and its other parameters in the query.
    /// - rate limit: Gate publishes no weight, and [`RateLimits`](crate::RateLimits) carries the
    ///   limit that the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that gets the leverage information for a specified mode.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_leverage_for_mode(
        &self,
        request: GetLeverageForMode,
    ) -> Result<Response<FuturesLeverage>, Error> {
        self.call(&ENDPOINT, &request.path(self), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
