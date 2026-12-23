//! The positions of one settlement currency: `GET /api/v4/futures/{settle}/positions`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::Position;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::ListFuturesPositions),
    Method::GET,
    "/api/v4/futures/{settle}/positions",
    AuthKind::Signed,
);

/// The parameters of [`Futures::list_futures_positions`].
///
/// A parameter that is not set is not sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListFuturesPositions {
    holding: Option<bool>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl ListFuturesPositions {
    /// Asks for every position of the settlement currency, the flat rows included.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// With `true`, asks only for the contracts with a position that is not zero.
    #[must_use]
    pub fn holding(mut self, holding: bool) -> Self {
        self.holding = Some(holding);
        self
    }

    /// Sets the largest number of positions in one answer, from 1 to 100. Gate states no default,
    /// and without the parameter it returns the whole list.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the offset of the list, from 0.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("holding", self.holding.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the positions of the settlement currency of this view.
    ///
    /// Without [`ListFuturesPositions::holding`], the list holds a row for every contract that
    /// the account has ever traded, and a flat row carries `size` `0` (sourced 2026-10-28). An
    /// account in hedge mode has two rows per contract, `dual_long` and `dual_short` in
    /// [`Position::mode`].
    ///
    /// - request: `GET /api/v4/futures/{settle}/positions`, with the parameters of
    ///   [`ListFuturesPositions`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists all positions of a user.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate. An account without a futures account in this settlement currency
    ///   draws the label [`Label::UserNotFound`](crate::Label::UserNotFound), `USER_NOT_FOUND`,
    ///   for example `btc` on an account that trades only `usdt`, or a settlement currency that a
    ///   unified account never funded (sourced 2026-10-28). The call returns it as an error and
    ///   not as an empty list.
    pub async fn list_futures_positions(
        &self,
        request: ListFuturesPositions,
    ) -> Result<Response<Vec<Position>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
