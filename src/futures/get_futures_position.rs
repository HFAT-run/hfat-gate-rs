//! The position of one contract: `GET /api/v4/futures/{settle}/positions/{contract}`.

use std::fmt;

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};
use serde::de::value::{MapAccessDeserializer, SeqAccessDeserializer};
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::futures::types::Position;
use crate::futures::{self, Futures};
use crate::query::{Query, path_segment};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesPosition),
    Method::GET,
    "/api/v4/futures/{settle}/positions/{contract}",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_futures_position`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetFuturesPosition {
    contract: String,
}

impl GetFuturesPosition {
    /// Asks for the position of the contract `contract`, for example `BTC_USDT`.
    ///
    /// The client sends the name percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(contract: impl Into<String>) -> Self {
        Self {
            contract: contract.into(),
        }
    }

    fn path<T: Transport<EndpointId>>(&self, view: &Futures<'_, T>) -> String {
        view.settle_path(&ENDPOINT)
            .replace("{contract}", &path_segment(&self.contract))
    }
}

/// The answer of [`Futures::get_futures_position`]: one position object, or an array of
/// positions.
///
/// Gate answers the route with an object for an account in one-way mode and with an array for
/// an account in hedge mode. The variant follows the JSON shape of the answer and not a field, so
/// each answer decodes whatever its fields hold.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[allow(
    clippy::large_enum_variant,
    reason = "the answer is decoded once and read in place, and a box would add an allocation to every one-way answer"
)]
pub enum ContractPosition {
    /// The object that Gate sends for an account in one-way mode, with `mode` `single`.
    Single(Position),
    /// The array that Gate sends for an account in hedge mode, with the long and the short
    /// position, `mode` `dual_long` and `dual_short` (sourced 2026-10-28). The crate keeps the
    /// array as Gate sent it and checks neither its length nor its order.
    Dual(Vec<Position>),
}

impl ContractPosition {
    /// The positions of the answer: the one position of [`Single`](Self::Single), or every
    /// position of [`Dual`](Self::Dual).
    #[must_use]
    pub fn positions(&self) -> &[Position] {
        match self {
            Self::Single(position) => std::slice::from_ref(position),
            Self::Dual(positions) => positions,
        }
    }
}

impl<'de> Deserialize<'de> for ContractPosition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ContractPositionVisitor)
    }
}

struct ContractPositionVisitor;

impl<'de> Visitor<'de> for ContractPositionVisitor {
    type Value = ContractPosition;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a position object or an array of positions")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<ContractPosition, A::Error> {
        Position::deserialize(MapAccessDeserializer::new(map)).map(ContractPosition::Single)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, sequence: A) -> Result<ContractPosition, A::Error> {
        Vec::<Position>::deserialize(SeqAccessDeserializer::new(sequence))
            .map(ContractPosition::Dual)
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the position of one contract of the settlement currency of this view.
    ///
    /// - request: `GET /api/v4/futures/{settle}/positions/{contract}`, with the contract of
    ///   [`GetFuturesPosition`] in the path.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that gets a single position.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. A contract that the account has never traded draws the label
    ///   [`Label::PositionNotFound`](crate::Label::PositionNotFound), `POSITION_NOT_FOUND`, with
    ///   HTTP 400 (sourced 2026-10-28). An account without a futures account in this settlement
    ///   currency draws [`Label::UserNotFound`](crate::Label::UserNotFound), `USER_NOT_FOUND`.
    ///   The call returns each as an error and not as an empty position.
    pub async fn get_futures_position(
        &self,
        request: GetFuturesPosition,
    ) -> Result<Response<ContractPosition>, Error> {
        self.call(&ENDPOINT, &request.path(self), Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
