//! The trades of the spot account: `GET /api/v4/spot/my_trades`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport, WithRaw};

use crate::query::{Query, WholeSeconds};
use crate::spot::types::Trade;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListSpotMyTrades),
    Method::GET,
    "/api/v4/spot/my_trades",
    AuthKind::Signed,
);

/// The parameters of [`Spot::list_spot_my_trades`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListSpotMyTrades {
    currency_pair: Option<String>,
    limit: Option<u32>,
    page: Option<u32>,
    order_id: Option<String>,
    account: Option<String>,
    from: Option<Duration>,
    to: Option<Duration>,
}

impl ListSpotMyTrades {
    /// Asks for the trades of every currency pair of the account.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the trades of one currency pair, written `BASE_QUOTE`, for example `BTC_USDT`.
    /// Gate requires it when [`order_id`](Self::order_id) is set.
    #[must_use]
    pub fn currency_pair(mut self, currency_pair: impl Into<String>) -> Self {
        self.currency_pair = Some(currency_pair.into());
        self
    }

    /// Sets the number of trades to return. Gate's default is 100, the minimum 1 and the maximum
    /// 1000.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the page number, from 1. Gate allows `limit * (page - 1)` up to 100,000.
    #[must_use]
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    /// Asks for the trades of one order. Gate requires
    /// [`currency_pair`](Self::currency_pair) with it.
    #[must_use]
    pub fn order_id(mut self, order_id: impl Into<String>) -> Self {
        self.order_id = Some(order_id.into());
        self
    }

    /// Names the account to query. Gate marks the parameter deprecated and states that the route
    /// returns the trades of every account.
    #[must_use]
    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = Some(account.into());
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in whole seconds and drops a smaller remainder. Gate's text names no unit, and its example is in seconds.
    ///
    /// Gate states that the range is applied to the end time of the order, that it may span at
    /// most 30 days, and that with neither [`from`](Self::from) nor [`to`](Self::to) it returns
    /// the last 7 days.
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as it does for [`from`](Self::from), and drops a smaller remainder. Gate's default is the current time.
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency_pair", self.currency_pair.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("page", self.page.as_ref());
        query.push_option("order_id", self.order_id.as_ref());
        query.push_option("account", self.account.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the trades of the spot account, of one currency pair or of all of them.
    ///
    /// - request: `GET /api/v4/spot/my_trades`, with the parameters of [`ListSpotMyTrades`] in
    ///   the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private spot endpoint, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that lists the personal trading history.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_spot_my_trades(
        &self,
        request: ListSpotMyTrades,
    ) -> Result<Response<Vec<Trade>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }

    /// Returns the trades of [`Spot::list_spot_my_trades`], each with the JSON text that Gate
    /// sent for it, for a program that keeps Gate's own record of each trade.
    ///
    /// The request, the rate limit and the errors are those of [`Spot::list_spot_my_trades`].
    /// The decoding rules of the text are at [`WithRaw`].
    ///
    /// # Errors
    ///
    /// - [`Error`]: as for [`Spot::list_spot_my_trades`].
    pub async fn list_spot_my_trades_with_raw(
        &self,
        request: ListSpotMyTrades,
    ) -> Result<Response<Vec<WithRaw<Trade>>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
