//! The recent trades of one currency pair: `GET /api/v4/spot/trades`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::{Query, WholeSeconds};
use crate::spot::types::Trade;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListSpotTrades),
    Method::GET,
    "/api/v4/spot/trades",
    AuthKind::Public,
);

/// The parameters of [`Spot::list_spot_trades`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListSpotTrades {
    currency_pair: String,
    limit: Option<u32>,
    last_id: Option<String>,
    reverse: Option<bool>,
    from: Option<Duration>,
    to: Option<Duration>,
    page: Option<u32>,
}

impl ListSpotTrades {
    /// Asks for the trades of `currency_pair`, written `BASE_QUOTE`, for example `BTC_USDT`.
    #[must_use]
    pub fn new(currency_pair: impl Into<String>) -> Self {
        Self {
            currency_pair: currency_pair.into(),
            limit: None,
            last_id: None,
            reverse: None,
            from: None,
            to: None,
            page: None,
        }
    }

    /// Sets the number of trades to return. Gate's default is 100, the minimum 1 and the maximum
    /// 1000.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the id of the last trade of the previous list, as the start of the next list.
    ///
    /// Gate does not recommend this pagination. When it is set, Gate ignores
    /// [`from`](Self::from) and [`to`](Self::to). It has no effect on
    /// [`reverse`](Self::reverse) until it is set.
    #[must_use]
    pub fn last_id(mut self, last_id: impl Into<String>) -> Self {
        self.last_id = Some(last_id.into());
        self
    }

    /// Sets whether to return the trades with an id less than [`last_id`](Self::last_id). Gate's
    /// default is `false`, which returns the trades with a greater id. `true` traces back the
    /// market trades. It has no effect when `last_id` is not set.
    #[must_use]
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = Some(reverse);
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds and drops a smaller remainder.
    ///
    /// Gate's text states no unit. A window written in seconds returned its trades, and the same
    /// window written in milliseconds returned an empty list (sourced 2026-10-28).
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as it does for [`from`](Self::from), and drops a smaller remainder. Gate's
    /// default is the current time.
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    /// Sets the page number, from 1. Gate allows `limit * (page - 1)` up to 100,000.
    #[must_use]
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("currency_pair", &self.currency_pair);
        query.push_option("limit", self.limit.as_ref());
        query.push_option("last_id", self.last_id.as_ref());
        query.push_option("reverse", self.reverse.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query.push_option("page", self.page.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the recent trades of one currency pair, newest first.
    ///
    /// Gate queries the last 30 days by default. The public route sends the trade without the
    /// fields that belong to an account, which stay `None` in [`Trade`].
    ///
    /// - request: `GET /api/v4/spot/trades`, with the parameters of [`ListSpotTrades`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that queries the market trade records.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn list_spot_trades(
        &self,
        request: ListSpotTrades,
    ) -> Result<Response<Vec<Trade>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rust_decimal::Decimal;

    use super::ListSpotTrades;
    use crate::GateClient;
    use crate::spot::enums::TradeSide;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` with `limit=1000`, sourced 2026-10-28,
    /// trimmed to four of its 1000 trades, two buys and two sells.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_trades() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/spot/trades_btc_usdt_limit1000__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793190111"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .spot()
            .list_spot_trades(ListSpotTrades::new("BTC_USDT").limit(1000))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/trades?currency_pair=BTC_USDT&limit=1000"
        );
        assert_eq!(answer.rate_limits.limit, Some(200));
        let trades = answer.data;
        assert_eq!(trades.len(), 4);

        let buy = &trades[0];
        assert_eq!(buy.id.as_deref(), Some("225357642"));
        assert_eq!(buy.create_time, Some(Decimal::from(1_793_190_129)));
        assert_eq!(
            buy.create_time_ms,
            Some(Decimal::new(1_793_190_129_552_001_000, 6))
        );
        assert_eq!(buy.currency_pair.as_deref(), Some("BTC_USDT"));
        assert_eq!(buy.side, Some(TradeSide::Buy));
        assert_eq!(buy.amount, Some(Decimal::new(3999, 6)));
        assert_eq!(buy.price, Some(Decimal::new(809_796, 1)));
        assert_eq!(buy.sequence_id.as_deref(), Some("225357642"));
        assert_eq!(buy.role, None);
        assert_eq!(buy.order_id, None);
        assert_eq!(buy.fee, None);
        assert_eq!(buy.text, None);

        assert_eq!(trades[1].side, Some(TradeSide::Sell));
        assert_eq!(trades[2].amount, Some(Decimal::new(38, 6)));
    }

    /// Each setter sets its own parameter, and the parameters go in the order of Gate's table.
    /// The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
    #[tokio::test]
    async fn every_parameter_is_sent_under_its_own_name() {
        let transport = MockTransport::replying(Answer::json("[]", &[]));
        let client = GateClient::new(transport.clone());

        let answer = client
            .spot()
            .list_spot_trades(
                ListSpotTrades::new("BTC_USDT")
                    .limit(3)
                    .last_id("225357589")
                    .reverse(true)
                    .from(Duration::from_secs(1_793_190_000))
                    .to(Duration::from_millis(1_793_190_100_999))
                    .page(2),
            )
            .await
            .unwrap();

        assert_eq!(answer.data, []);
        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/trades?currency_pair=BTC_USDT&limit=3&last_id=225357589&reverse=true&from=1793190000&to=1793190100&page=2"
        );
    }
}
