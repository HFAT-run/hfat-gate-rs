//! The order book of one currency pair: `GET /api/v4/spot/order_book`.

use std::fmt;

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, SeqAccess, Visitor};

use crate::query::Query;
use crate::spot::{self, Spot};
use crate::wire::Amount;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::GetOrderBook),
    Method::GET,
    "/api/v4/spot/order_book",
    AuthKind::Public,
);

/// The parameters of [`Spot::get_order_book`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetOrderBook {
    currency_pair: String,
    interval: Option<String>,
    limit: Option<u32>,
    with_id: Option<bool>,
}

impl GetOrderBook {
    /// Asks for the order book of `currency_pair`, written `BASE_QUOTE`, for example `BTC_USDT`.
    #[must_use]
    pub fn new(currency_pair: impl Into<String>) -> Self {
        Self {
            currency_pair: currency_pair.into(),
            interval: None,
            limit: None,
            with_id: None,
        }
    }

    /// Sets the price precision by which Gate merges the levels, for example `0.1`. Gate's
    /// default is `0`, which merges nothing.
    #[must_use]
    pub fn interval(mut self, interval: impl Into<String>) -> Self {
        self.interval = Some(interval.into());
        self
    }

    /// Sets the number of levels per side. Gate's default is 10, and Gate documents 100 as the
    /// most.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Asks Gate to return the id of the order book update in [`OrderBook::id`]. Gate's default
    /// is `false`.
    #[must_use]
    pub fn with_id(mut self, with_id: bool) -> Self {
        self.with_id = Some(with_id);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("currency_pair", &self.currency_pair);
        query.push_option("interval", self.interval.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("with_id", self.with_id.as_ref());
        query
    }
}

/// The answer of [`Spot::get_order_book`]: the book of one currency pair.
///
/// - unit: `current` and `update` are milliseconds since 1970-01-01 UTC.
///
/// verify: the vendor's page prints `id`, `current`, `update`, `asks` and `bids`, and each level
/// as the price and then the amount, both as text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderBook {
    /// The id of the order book update. It anchors the incremental order book stream of Gate's
    /// WebSocket.
    ///
    /// none: Gate sends the key only when the request set [`GetOrderBook::with_id`] to `true`.
    pub id: Option<u64>,
    /// The time of the answer.
    pub current: u64,
    /// The time of the last update of the book.
    pub update: u64,
    /// The levels that sellers ask. Gate sends the best ask first.
    pub asks: Vec<PriceLevel>,
    /// The levels that buyers bid, in the order of Gate's answer.
    pub bids: Vec<PriceLevel>,
}

/// One level of the order book, an element of `asks` or of `bids`.
///
/// Gate sends a level as an array of two text values, the price and then the amount.
///
/// verify: the vendor's page prints each level as `[price, amount]`, both as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PriceLevel {
    /// The price of the level.
    pub price: Decimal,
    /// The amount of the base currency at the price.
    pub amount: Decimal,
}

impl<'de> Deserialize<'de> for PriceLevel {
    /// Reads `[price, amount]`. A value after the amount never fails a release build. The strict
    /// mode of the tests and of the canary (the feature `deny-unknown-fields`) fails it, which is
    /// how a new value is noticed.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(PriceLevelVisitor)
    }
}

struct PriceLevelVisitor;

impl<'de> Visitor<'de> for PriceLevelVisitor {
    type Value = PriceLevel;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an array of a price and an amount")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<PriceLevel, A::Error> {
        let price = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(0, &self))?;
        let amount = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(1, &self))?;
        while sequence.next_element::<IgnoredAny>()?.is_some() {
            if cfg!(any(test, feature = "deny-unknown-fields")) {
                return Err(de::Error::invalid_length(3, &self));
            }
        }
        Ok(PriceLevel {
            price: price.0,
            amount: amount.0,
        })
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the order book of one currency pair.
    ///
    /// - request: `GET /api/v4/spot/order_book`, with the parameters of [`GetOrderBook`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that returns the order book.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn get_order_book(
        &self,
        request: GetOrderBook,
    ) -> Result<Response<OrderBook>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::GetOrderBook;
    use crate::GateClient;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` with `limit=5` and `with_id=true`,
    /// sourced 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_levels() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/spot/order_book_btc_usdt_limit5_with_id__2026-10-28.json"
            ),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793187303"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .spot()
            .get_order_book(GetOrderBook::new("BTC_USDT").limit(5).with_id(true))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/order_book?currency_pair=BTC_USDT&limit=5&with_id=true"
        );
        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_187_303));
        let book = answer.data;
        assert_eq!(book.id, Some(40_672_214_158));
        assert_eq!(book.current, 1_793_187_301_370);
        assert_eq!(book.update, 1_793_187_301_349);
        assert_eq!(book.asks.len(), 5);
        assert_eq!(book.asks[0].price, Decimal::new(814_533, 1));
        assert_eq!(book.asks[0].amount, Decimal::new(373_491, 6));
        assert_eq!(book.bids[1].price, Decimal::new(81_451, 0));
        assert_eq!(book.bids[1].amount, Decimal::new(2, 4));
    }
}
